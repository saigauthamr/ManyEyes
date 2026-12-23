use crate::{
    inventory::excluded,
    repo::{Entry, LIMIT, local_path},
};
use serde_json::Value;
use std::{collections::BTreeMap, fmt::Write};

/// Why a committed path is outside the readable scope, or None when it is eligible.
fn refusal(path: &str) -> Option<&'static str> {
    let lower = path.to_ascii_lowercase();
    if excluded(path) {
        return Some("generated or vendored directory");
    }
    if !local_path(path) || path.len() > 240 {
        return Some("unsupported path characters");
    }
    if path
        .split('/')
        .any(|part| part.starts_with('.') && part != ".github")
    {
        return Some("hidden path");
    }
    if [
        "secret",
        "credential",
        "password",
        "token",
        "private_key",
        "agents.md",
        "claude.md",
    ]
    .iter()
    .any(|word| lower.contains(word))
    {
        return Some("sensitive path name");
    }
    let named = matches!(
        path,
        "CODEOWNERS" | ".github/CODEOWNERS" | "docs/CODEOWNERS"
    );
    (!named && kind(path).is_none()).then_some("file type")
}

pub(crate) fn allowed(path: &str) -> bool {
    refusal(path).is_none()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Code,
    Test,
    Config,
    Docs,
}

fn kind(path: &str) -> Option<Kind> {
    let (_, extension) = path.rsplit_once('.')?;
    Some(match extension {
        "rs" | "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "mts" | "cts" | "py" | "go"
        | "java" | "ex" | "exs" => {
            let name = path.rsplit('/').next().unwrap_or_default();
            let test = path
                .split('/')
                .any(|part| matches!(part, "test" | "tests" | "__tests__" | "spec" | "e2e"))
                || [".test.", ".spec.", "_test.", "_spec."]
                    .iter()
                    .any(|mark| name.contains(mark))
                || name.starts_with("test_");
            if test { Kind::Test } else { Kind::Code }
        }
        "toml" | "json" | "yaml" | "yml" => Kind::Config,
        "md" => Kind::Docs,
        _ => return None,
    })
}

pub(crate) fn kind_of(path: &str) -> Kind {
    kind(path).unwrap_or(Kind::Config)
}

/// Committed files the investigator may read, and why the others are left out.
pub(crate) struct Scope<'a> {
    pub eligible: Vec<&'a Entry>,
    pub excluded: BTreeMap<String, usize>,
    /// Files of an accepted type that exceed the size limit for one file.
    pub large: Vec<&'a str>,
}

pub(crate) fn scope<'a>(tree: &'a [Entry], wanted: impl Fn(&str) -> bool) -> Scope<'a> {
    let mut scope = Scope {
        eligible: Vec::new(),
        excluded: BTreeMap::new(),
        large: Vec::new(),
    };
    for entry in tree.iter().filter(|entry| wanted(&entry.path)) {
        let reason = if entry.regular {
            refusal(&entry.path)
        } else {
            Some("link or submodule")
        };
        match reason {
            Some("file type") => {
                let name = entry.path.rsplit('/').next().unwrap_or_default();
                let kind = name
                    .rsplit_once('.')
                    .filter(|(_, ext)| {
                        ext.len() <= 12 && ext.bytes().all(|b| b.is_ascii_alphanumeric())
                    })
                    .map_or("no extension".into(), |(_, ext)| format!(".{ext}"));
                *scope.excluded.entry(kind).or_default() += 1;
            }
            Some(reason) => *scope.excluded.entry(reason.into()).or_default() += 1,
            None if entry.size > LIMIT => scope.large.push(&entry.path),
            None => scope.eligible.push(entry),
        }
    }
    scope
}

/// Take the largest file of each directory first, so names never decide what a sample holds.
pub(crate) fn spread<'a>(mut entries: Vec<&'a Entry>) -> Vec<&'a Entry> {
    fn folder(entry: &Entry) -> &str {
        entry.path.rsplit_once('/').map_or("", |(folder, _)| folder)
    }
    entries.sort_by(|a, b| {
        folder(a)
            .cmp(folder(b))
            .then(b.size.cmp(&a.size))
            .then(a.path.cmp(&b.path))
    });
    let mut turn = 0;
    let mut last = None;
    let mut ranked: Vec<_> = entries
        .into_iter()
        .map(|entry| {
            turn = if last == Some(folder(entry)) {
                turn + 1
            } else {
                0
            };
            last = Some(folder(entry));
            (turn, entry)
        })
        .collect();
    ranked.sort_by(|(x, a), (y, b)| x.cmp(y).then(b.size.cmp(&a.size)).then(a.path.cmp(&b.path)));
    ranked.into_iter().map(|(_, entry)| entry).collect()
}

/// Show committed text without letting it move the cursor or start a new output line.
pub(crate) fn shown(text: &str) -> String {
    text.replace('\r', "\\r")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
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

/// Print sampled rows as numbered source grouped by path. Saved files keep IDs and metadata.
pub(crate) fn listing(out: &mut String, path: &str, rows: &[&Value]) {
    let _ = writeln!(out, "{}", shown(path));
    for row in rows {
        let _ = write!(
            out,
            "{}|{}",
            row["line"],
            shown(row["untrustedText"].as_str().unwrap_or_default())
        );
        if let Some(lead) = row["lead"].as_str() {
            let _ = write!(out, " [lead: {}]", shown(lead));
        }
        out.push('\n');
    }
}
