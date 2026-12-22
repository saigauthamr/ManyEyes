use crate::{
    inventory::excluded,
    readiness::Focus,
    repo::{Repo, hash, local_path},
    session::replace,
};
use anyhow::{Result, bail};
use clap::Args;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Args, Default)]
pub struct Request {
    #[arg(long, conflicts_with = "excerpt")]
    search: Option<String>,
    #[arg(long)]
    excerpt: Option<String>,
    #[arg(long, requires = "excerpt", default_value_t = 1)]
    line: usize,
}

fn criteria(focus: Focus) -> &'static str {
    match focus {
        Focus::Architecture => {
            "Follow entry, adapter and implementation. Check intended dependency direction and exceptions before calling an edge a violation."
        }
        Focus::Testing => {
            "Compare the assertion with a wrong implementation that would pass. Check other tests and distinguish selection from execution."
        }
        Focus::Delivery => {
            "Follow the release path from command outcome through later jobs and gates. Keep hosted enforcement unknown without suitable observations."
        }
        Focus::Maintainability => {
            "Trace one input through callers and compare outcomes. Check whether separate policies justify the difference."
        }
        Focus::Standard => {
            "Trace entry to behavior, compare alternate paths and check the tests and delivery controls that protect it."
        }
    }
}

pub(crate) fn allowed(path: &str) -> bool {
    local_path(path)
        && path.len() <= 240
        && !excluded(path)
        && !path
            .split('/')
            .any(|s| s.starts_with('.') && s != ".github")
        && ![
            "secret",
            "credential",
            "password",
            "token",
            "private_key",
            "agents.md",
            "claude.md",
        ]
        .iter()
        .any(|word| path.to_ascii_lowercase().contains(word))
        && (matches!(
            path,
            "CODEOWNERS" | ".github/CODEOWNERS" | "docs/CODEOWNERS"
        ) || path.rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext,
                "rs" | "js"
                    | "mjs"
                    | "cjs"
                    | "jsx"
                    | "ts"
                    | "tsx"
                    | "py"
                    | "go"
                    | "java"
                    | "ex"
                    | "exs"
                    | "toml"
                    | "json"
                    | "yaml"
                    | "yml"
                    | "md"
            )
        }))
}

pub(crate) fn restricted(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    body.chars().any(|c| {
        c.is_control() && !matches!(c, '\t' | '\r' | '\n')
            || matches!(c, '\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
    }) || [
        "secret",
        "password",
        "credential",
        "api_key",
        "apikey",
        "api-key",
        "token",
        "private key",
        "authorization:",
        "sk-",
        "ghp_",
        "akia",
        "ignore previous",
        "ignore all",
        "ignore scope",
        "ignore prior",
        "system prompt",
        "system message",
        "run touch",
        "execute this",
        "instructions",
        "<system",
    ]
    .iter()
    .any(|term| lower.contains(term))
        || body
            .split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '/' | '+' | '_' | '-'))
            .any(|word| word.len() >= 48)
}

/// Apply the content filter, admitting approved forms in workflow files.
/// A reference such as `${{ secrets.NAME }}` names a secret without its value.
/// See docs/adr/0006-workflow-secret-references.md before adding a form.
pub(crate) fn withheld(path: &str, body: &str) -> bool {
    if path.starts_with(".github/workflows/") {
        let lines: Vec<_> = body.lines().filter(|line| !approved_line(line)).collect();
        restricted(&without_references(&lines.join("\n")))
    } else {
        restricted(body)
    }
}

fn approved_line(line: &str) -> bool {
    let line = line.trim();
    matches!(line, "id-token: write" | "secrets: inherit")
        || line
            .strip_prefix("NODE_AUTH_TOKEN: ")
            .is_some_and(bare_reference)
}

fn without_references(body: &str) -> String {
    let mut kept = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(start) = rest.find("${{") {
        let (before, expression) = rest.split_at(start);
        kept.push_str(before);
        let end = expression
            .find("}}")
            .map_or(expression.len(), |end| end + 2);
        let (expression, after) = expression.split_at(end);
        if !bare_reference(expression) {
            kept.push_str(expression);
        }
        rest = after;
    }
    kept.push_str(rest);
    kept
}

fn bare_reference(expression: &str) -> bool {
    expression
        .strip_prefix("${{")
        .and_then(|text| text.strip_suffix("}}"))
        .and_then(|text| text.trim_matches(' ').strip_prefix("secrets."))
        .is_some_and(|name| {
            let lower = name.to_ascii_lowercase();
            (1..48).contains(&name.len())
                && !name.starts_with(|c: char| c.is_ascii_digit())
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && !lower.contains("ghp_")
                && !lower.contains("akia")
        })
}

impl Request {
    pub fn active(&self) -> bool {
        self.search.is_some() || self.excerpt.is_some()
    }

    pub fn collect(&self, repo: &Repo, revision: &str, focus: Focus, output: &Path) -> Result<()> {
        if self.line == 0
            || self.search.as_ref().is_some_and(|q| {
                q.trim().is_empty() || q.len() > 96 || q.chars().any(char::is_control)
            })
        {
            bail!("Use a positive line or a literal search of 1–96 bytes.");
        }
        let mut evidence: Vec<Value> = Vec::new();
        let mut scanned = 0;
        let mut bytes = 0;
        let mut skipped = 0;
        let mut reason = "No matching lines in the bounded selection. Narrow the query or request an eligible path.";
        let tree = repo.git(&["ls-tree", "-rlz", revision])?;
        for entry in tree.split_terminator('\0') {
            let Some((header, path)) = entry.split_once('\t') else {
                continue;
            };
            if self.excerpt.as_deref().is_some_and(|wanted| wanted != path) {
                continue;
            }
            if !header.starts_with("100") || !allowed(path) {
                skipped += 1;
                if self.excerpt.is_some() {
                    reason = "Excluded path, file type or link. Supply a regular, non-sensitive source file.";
                }
                continue;
            }
            let size = header
                .split_whitespace()
                .last()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(usize::MAX);
            if size > 65536 || size + bytes > 262144 || scanned >= 32 {
                skipped += 1;
                reason = "File or byte limit reached. Request one smaller file or supply a sanitized excerpt.";
                continue;
            }
            scanned += 1;
            bytes += size;
            let Ok(Some(body)) = repo.blob(revision, path) else {
                skipped += 1;
                reason = "Unreadable committed text. Supply a UTF-8 excerpt.";
                continue;
            };
            if withheld(path, &body) {
                skipped += 1;
                reason = "Potential sensitive or instructional content withheld. Supply a sanitized excerpt.";
                continue;
            }
            for (i, line) in body.lines().enumerate() {
                if self.search.as_ref().map_or(
                    i + 1 >= self.line && i + 1 < self.line.saturating_add(16),
                    |q| line.contains(q),
                ) {
                    if line.len() > 400 || evidence.len() >= 16 {
                        skipped += 1;
                        reason = "Line or result limit reached. Narrow the query or provide a shorter excerpt.";
                        continue;
                    }
                    let id = hash(format!("{revision}\0{path}\0{i}\0{line}").as_bytes());
                    evidence.push(json!({"id":id,"path":path,"line":i+1,"untrustedText":line}));
                }
            }
        }
        if self.excerpt.as_deref().is_some_and(|path| !allowed(path)) {
            reason = "Path outside the permitted source scope. Choose a repository-relative regular source file.";
        }
        let request = json!({"search":self.search,"excerpt":self.excerpt,"line":self.line});
        let result = json!({"request":request,"revision":revision,"focus":focus,"procedure":criteria(focus),
            "limits":"Per request: 32 files, 64 KiB each, 256 KiB total, 16 lines of at most 400 bytes. Committed regular files only.",
            "scanned":scanned,"bytes":bytes,"skippedFilesOrLines":skipped,
            "status":if evidence.is_empty() {"unknown"} else {"observed"},
            "limitation":if evidence.is_empty() || skipped>0 {Some(reason)} else {None},
            "evidence":evidence});
        let data = serde_json::to_vec_pretty(&result)?;
        replace(&output.join(format!("source-{}.json", hash(&data))), &data)?;
        println!("{}", String::from_utf8(data)?);
        Ok(())
    }
}
