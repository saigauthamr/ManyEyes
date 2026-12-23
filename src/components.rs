use crate::{
    checks::{import_candidates, static_imports},
    repo::{LIMIT, Repo, hash},
    source, write_json,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::Path,
};

/// Resolve an import only when exactly one committed file fits.
fn resolve<'a>(files: &BTreeSet<&'a str>, from: &str, import: &str) -> Option<&'a str> {
    let candidates = import_candidates(from, import)?;
    let mut matches = candidates
        .iter()
        .filter_map(|path| files.get(path.as_str()).copied());
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

/// Source parsed for the map, and edges saved from it.
const PARSED: usize = 32 * LIMIT;
const EDGES: usize = 20_000;

pub fn map(repo: &Repo, revision: &str, output: &Path) -> Result<()> {
    let tree = repo.tree(revision)?;
    let scope = source::scope(&tree, |path| {
        path.rsplit_once('.').is_some_and(|(_, ext)| {
            matches!(
                ext,
                "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "cjs" | "mjs"
            )
        })
    });
    let files: BTreeSet<_> = scope.eligible.iter().map(|e| e.path.as_str()).collect();
    let mut readable = scope.eligible.clone();
    readable.sort_by_key(|entry| entry.size);
    let mut bytes = 0;
    readable.retain(|entry| {
        bytes += entry.size;
        bytes <= PARSED
    });
    let mut edges = Vec::new();
    let mut locations = BTreeSet::new();
    let mut unresolved = 0;
    repo.bodies(&readable, |entry, body| {
        let Some(body) = body.filter(|body| !source::blocked(body)) else {
            return Ok(());
        };
        let path = entry.path.as_str();
        locations.insert(path.to_owned());
        for (name, line) in static_imports(&body, path) {
            let Some(to) = resolve(&files, path, name).filter(|_| edges.len() < EDGES) else {
                unresolved += 1;
                continue;
            };
            let id = hash(format!("{revision}\0{path}\0{line}\0{to}").as_bytes());
            edges.push((path.to_owned(), line, to.to_owned(), id));
        }
        Ok(())
    })?;
    edges.sort();
    let omitted = files.len() - locations.len() + scope.large.len();
    let edges: Vec<_> = edges
        .into_iter()
        .map(|(from, line, to, id)| json!({"id":id,"from":from,"line":line,"to":to}))
        .collect();
    let result = json!({"schemaVersion":1,"revision":revision,"modules":locations,"directImports":edges,"omittedFiles":omitted,"unresolvedOrOmittedImports":unresolved});
    write_json(&output.join("components.json"), &result)?;
    println!("{}", render(&result));
    Ok(())
}

pub fn render(data: &Value) -> String {
    let text = |edge: &Value, key: &str| edge[key].as_str().unwrap_or_default().to_owned();
    let edges = data["directImports"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let modules = data["modules"].as_array().map_or(0, Vec::len);
    let mut out = format!(
        "Component map: direct relative JS/TS imports only, {} edges from {modules} files. {} files and {} imports not covered. Runtime paths, aliases and graph completeness unknown. Check callers, documented boundaries and explicitly allowed cycles before inferring intent.\n",
        edges.len(),
        data["omittedFiles"],
        data["unresolvedOrOmittedImports"]
    );
    if modules == 0 {
        out.push_str("Imports of other languages are not parsed. Use --related <path> for inferred mentions.\n");
    }
    let mut exact = String::new();
    for edge in edges {
        let _ = writeln!(
            exact,
            "{}:{} -> {}",
            text(edge, "from"),
            edge["line"],
            text(edge, "to")
        );
        // Above this size a summary explains more than a list.
        if exact.len() > 2500 {
            break;
        }
    }
    if exact.len() <= 2500 {
        return out + &exact;
    }
    let folder = |path: &str| {
        path.rsplit_once('/')
            .map_or(".", |(folder, _)| folder)
            .to_owned()
    };
    let mut crossings: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    for edge in edges {
        let (from, to) = (folder(&text(edge, "from")), folder(&text(edge, "to")));
        if from != to {
            *crossings.entry((from, to)).or_default() += 1;
        }
        *used.entry(text(edge, "to")).or_default() += 1;
    }
    let mut crossings: Vec<_> = crossings.into_iter().collect();
    crossings.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut used: Vec<_> = used.into_iter().collect();
    used.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let _ = writeln!(
        out,
        "Imports between directories, largest {} of {}. Use --related <path> for the exact files and lines.",
        crossings.len().min(24),
        crossings.len()
    );
    for ((from, to), count) in crossings.iter().take(24) {
        let _ = writeln!(out, "{from} -> {to} ({count})");
    }
    let used: Vec<_> = used
        .iter()
        .take(12)
        .map(|(path, count)| format!("{path} ({count})"))
        .collect();
    let _ = writeln!(out, "Most imported: {}", used.join(", "));
    out
}
