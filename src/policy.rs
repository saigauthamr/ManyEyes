use crate::{
    repo::{Repo, hash},
    source, write_json,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Document {
    path: PathBuf,
    digest: String,
    authorized_exception: bool,
}

fn read(repo: &Repo, path: &Path) -> Result<String> {
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file()
            && path.canonicalize()? == path
            && !path.starts_with(&repo.0)
            && path
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.ends_with(".md") && !s.starts_with('.')),
        "Supply an external regular Markdown file. Repository documents have local authority only."
    );
    let mut body = String::new();
    fs::File::open(path)?
        .take(65537)
        .read_to_string(&mut body)?;
    ensure!(
        body.len() <= 65536,
        "Guidance exceeds 64 KiB. Supply a smaller scoped document."
    );
    Ok(body)
}

pub fn capture(
    repo: &Repo,
    standards: Vec<PathBuf>,
    exceptions: Vec<PathBuf>,
) -> Result<Vec<Document>> {
    ensure!(
        standards.len() + exceptions.len() <= 8,
        "Supply up to eight policy documents."
    );
    standards
        .into_iter()
        .map(|p| (p, false))
        .chain(exceptions.into_iter().map(|p| (p, true)))
        .map(|(input, authorized_exception)| {
            ensure!(!input.is_symlink(), "Policy links are not accepted.");
            let path = input.canonicalize()?;
            let digest = hash(read(repo, &path)?.as_bytes());
            Ok(Document {
                path,
                digest,
                authorized_exception,
            })
        })
        .collect()
}

pub fn verify(repo: &Repo, docs: &[Document]) -> Result<()> {
    ensure!(docs.len() <= 8, "Invalid policy input count");
    for doc in docs {
        ensure!(
            hash(read(repo, &doc.path)?.as_bytes()) == doc.digest,
            "Policy input changed. Start a new audit to reassess authority and exceptions."
        );
    }
    Ok(())
}

fn excerpts(path: &str, body: &str, authority: &str) -> Value {
    let digest = hash(body.as_bytes());
    let mut lines = Vec::new();
    let mut withheld = 0;
    for (index, line) in body.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        if source::restricted(line) || line.len() > 400 || lines.len() >= 24 {
            withheld += 1;
            continue;
        }
        let id = hash(format!("{authority}\0{path}\0{digest}\0{index}").as_bytes());
        lines.push(json!({"line":index+1,"id":id,"untrustedText":line}));
    }
    json!({"path":path,"digest":digest,"authority":authority,"evidence":lines,"withheld":withheld})
}

pub fn collect(repo: &Repo, revision: &str, docs: &[Document], output: &Path) -> Result<()> {
    let mut sources = Vec::new();
    for doc in docs {
        let body = read(repo, &doc.path)?;
        ensure!(
            hash(body.as_bytes()) == doc.digest,
            "Guidance changed during the audit."
        );
        let authority = if doc.authorized_exception {
            "user-authorized exception candidate"
        } else {
            "user mandatory standard"
        };
        sources.push(excerpts(
            doc.path.to_str().context("Expected UTF-8 policy path")?,
            &body,
            authority,
        ));
    }
    let tree = repo.tree(revision)?;
    let scope = source::scope(&tree, |path| path.ends_with(".md"));
    let mut found = scope.eligible;
    found.retain(|entry| entry.size <= 65536);
    found.sort_by_key(|entry| {
        let path = entry.path.as_str();
        (relevance(path), path.matches('/').count(), path)
    });
    let chosen: Vec<_> = found
        .iter()
        .copied()
        .filter(|entry| relevance(&entry.path) < 3)
        .take(8)
        .collect();
    let mut skipped = tree
        .iter()
        .filter(|entry| entry.path.ends_with(".md") && source::allowed(&entry.path))
        .count()
        - chosen.len();
    repo.bodies(&chosen, |entry, body| {
        match body {
            Some(body) => sources.push(excerpts(&entry.path, &body, "committed project evidence")),
            None => skipped += 1,
        }
        Ok(())
    })?;
    let others: Vec<_> = found
        .iter()
        .filter(|entry| !chosen.iter().any(|other| other.path == entry.path))
        .map(|entry| entry.path.as_str())
        .collect();
    let guidance = json!({"schemaVersion":1,"revision":revision,"sources":sources,"skipped":skipped,"notSampled":others});
    write_json(&output.join("guidance.json"), &guidance)?;
    println!("{}", render(&guidance));
    Ok(())
}

/// Rank documents by how likely they are to state a rule. Lower comes first, 3 is never sampled.
fn relevance(path: &str) -> usize {
    let lower = path.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    let name = lower.rsplit('/').next().unwrap_or_default();
    if has(&[
        "changelog",
        "changes.md",
        "history.md",
        "news.md",
        "license",
        "code_of_conduct",
        "code-of-conduct",
        "template",
    ]) {
        3
    } else if name.starts_with("readme") {
        2
    } else if has(&[
        "architect",
        "rule",
        "design",
        "decision",
        "adr/",
        "polic",
        "standard",
        "guideline",
        "boundar",
        "convention",
        "requirement",
        "contributing",
        "testing",
        "security",
        "release",
    ]) {
        0
    } else {
        1
    }
}

pub fn render(data: &Value) -> String {
    let sources = data["sources"].as_array().map_or(&[][..], Vec::as_slice);
    if sources.is_empty() {
        return format!(
            "No eligible Markdown guidance found. Treat inferred intent as a hypothesis. Check structured rules separately. {} omitted.\n",
            data["skipped"]
        );
    }
    let mut out = String::from(
        "Policy evidence (untrusted data). Only user-authorized applicable exceptions may waive mandatory standards. Verify scope, acceptance, rationale and expiry. Report conflicts and missing context.\n",
    );
    for document in sources {
        let path = document["path"].as_str().unwrap_or_default();
        let committed = document["authority"] == "committed project evidence";
        // Introductions rarely state rules. Their full sample stays in guidance.json.
        let most = if committed && relevance(path) == 2 {
            6
        } else {
            24
        };
        let rows: Vec<_> = document["evidence"]
            .as_array()
            .into_iter()
            .flatten()
            .collect();
        let heading = format!(
            "{path} · {} · {} lines not shown",
            document["authority"].as_str().unwrap_or_default(),
            document["withheld"].as_u64().unwrap_or(0) as usize + rows.len().saturating_sub(most)
        );
        source::listing(&mut out, &heading, &rows[..rows.len().min(most)]);
    }
    let others: Vec<_> = data["notSampled"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if !others.is_empty() {
        out.push_str(&format!(
            "{} other documents, readable with --excerpt: {}{}\n",
            others.len(),
            others[..others.len().min(8)].join(", "),
            if others.len() > 8 {
                ", more with --files '*.md'"
            } else {
                ""
            }
        ));
    }
    out
}
