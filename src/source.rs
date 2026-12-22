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
                    | "mts"
                    | "cts"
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

fn concealed(body: &str) -> bool {
    body.chars().any(|c| {
        c.is_control() && !matches!(c, '\t' | '\r' | '\n')
            || matches!(c, '\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
    })
}

pub(crate) fn restricted(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    concealed(body)
        || [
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

/// Whole files stay hidden when they hold key material or hidden control characters.
pub(crate) fn blocked(body: &str) -> bool {
    let lower = body.to_ascii_lowercase();
    let key = |prefix: &str, least: usize| {
        lower.match_indices(prefix).any(|(at, _)| {
            !lower[..at].ends_with(|c: char| c.is_ascii_alphanumeric())
                && lower[at + prefix.len()..]
                    .bytes()
                    .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                    .count()
                    >= least
        })
    };
    concealed(body)
        || lower.contains("-----begin") && lower.contains("private key")
        || [
            "ghp_", "gho_", "ghu_", "ghs_", "ghr_", "glpat-", "xoxb-", "xoxp-",
        ]
        .iter()
        .any(|prefix| key(prefix, 8))
        || key("github_pat_", 8)
        || key("akia", 16)
        || key("asia", 16)
        || key("aiza", 30)
        || key("sk-", 24)
}

/// Return each line, or None where it is hidden. The whole result is None for a blocked file.
/// A flagged line hides itself and the next line. A flagged YAML block scalar hides its block.
/// See docs/adr/0007-hide-flagged-lines.md before changing this rule.
pub(crate) fn visible<'a>(path: &str, body: &'a str) -> Option<Vec<Option<&'a str>>> {
    if blocked(body) {
        return None;
    }
    let workflow = path.starts_with(".github/workflows/");
    let indent = |line: &str| line.len() - line.trim_start().len();
    let mut next = false;
    let mut block = None;
    Some(
        body.lines()
            .map(|line| {
                if block.is_some_and(|depth| line.trim().is_empty() || indent(line) > depth) {
                    next = false;
                    return None;
                }
                block = None;
                let flagged = if workflow {
                    !approved_line(line) && restricted(&without_references(line))
                } else {
                    restricted(line)
                };
                let hidden = flagged || next;
                next = flagged;
                if flagged
                    && line
                        .trim_end()
                        .trim_end_matches(['-', '+'])
                        .ends_with(['|', '>'])
                {
                    block = Some(indent(line));
                }
                (!hidden).then_some(line)
            })
            .collect(),
    )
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

/// Shorten evidence IDs for display. Saved files keep them in full.
pub fn brief(value: &Value) -> Value {
    match value {
        Value::Array(items) => items.iter().map(brief).collect(),
        Value::Object(map) => map
            .iter()
            .map(|(key, item)| match item.as_str() {
                Some(id) if key == "id" && id.len() == 64 => (key.clone(), json!(&id[..12])),
                _ => (key.clone(), brief(item)),
            })
            .collect(),
        other => other.clone(),
    }
}

/// Print a preflight sample with each source line as [line, id, text, path, lead], omitting absent parts.
/// Harnesses cut long output, so repeated keys crowd out the steps that follow.
pub fn sample(value: &Value) -> Value {
    match value {
        Value::Array(items) => items.iter().map(sample).collect(),
        Value::Object(map) if map.contains_key("untrustedText") => {
            ["line", "id", "untrustedText", "path", "lead"]
                .into_iter()
                .filter_map(|key| map.get(key).filter(|item| !item.is_null()))
                .cloned()
                .collect()
        }
        Value::Object(map) => map
            .iter()
            .map(|(key, item)| (key.clone(), sample(item)))
            .collect(),
        other => other.clone(),
    }
}

/// Lines returned by one excerpt, and matches returned by one search.
const EXCERPT: usize = 80;
const MATCHES: usize = 16;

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
        let limit = if self.search.is_some() {
            MATCHES
        } else {
            EXCERPT
        };
        let mut scanned = 0;
        let mut bytes = 0;
        let mut skipped = 0;
        let mut hidden = Vec::new();
        let mut hidden_total = 0;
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
            let Some(lines) = visible(path, &body) else {
                skipped += 1;
                reason = "File withheld because it holds key material or hidden control characters. Supply a sanitized excerpt.";
                continue;
            };
            for (i, line) in lines.into_iter().enumerate() {
                let Some(line) = line else {
                    if self.search.is_some() {
                        hidden_total += 1;
                    } else if i + 1 >= self.line && i + 1 < self.line.saturating_add(EXCERPT) {
                        hidden_total += 1;
                        hidden.push(i + 1);
                    }
                    continue;
                };
                if self.search.as_ref().map_or(
                    i + 1 >= self.line && i + 1 < self.line.saturating_add(EXCERPT),
                    |q| line.contains(q),
                ) {
                    if line.len() > 400 || evidence.len() >= limit {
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
        if hidden_total > 0 && skipped == 0 {
            reason = "Potentially sensitive or instructional lines are hidden. Treat their content as unknown.";
        }
        let request = json!({"search":self.search,"excerpt":self.excerpt,"line":self.line});
        let result = json!({"request":request,"revision":revision,"focus":focus,"procedure":criteria(focus),
            "limits":format!("Per request: 32 files, 64 KiB each, 256 KiB total, {limit} lines of at most 400 bytes. Committed regular files only."),
            "hiddenLines":hidden,"hiddenLineCount":hidden_total,"scanned":scanned,"bytes":bytes,"skippedFilesOrLines":skipped,
            "status":if evidence.is_empty() {"unknown"} else {"observed"},
            "limitation":if evidence.is_empty() || skipped>0 || hidden_total>0 {Some(reason)} else {None},
            "evidence":evidence});
        let data = serde_json::to_vec_pretty(&result)?;
        replace(&output.join(format!("source-{}.json", hash(&data))), &data)?;
        println!("{}", serde_json::to_string_pretty(&brief(&result))?);
        Ok(())
    }
}
