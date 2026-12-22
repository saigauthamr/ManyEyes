use crate::{
    checks::static_imports,
    repo::{Repo, hash},
    source, write_json,
};
use anyhow::Result;
use serde_json::json;
use std::{collections::BTreeSet, path::Path};

fn resolve<'a>(files: &BTreeSet<&'a str>, from: &str, import: &str) -> Option<&'a str> {
    if !import.starts_with("./") && !import.starts_with("../") {
        return None;
    }
    let mut parts: Vec<_> = from.split('/').collect();
    parts.pop();
    for part in import.split('/') {
        match part {
            "." => (),
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    let path = parts.join("/");
    let mut matches = [
        "",
        ".ts",
        ".tsx",
        ".js",
        ".jsx",
        ".mjs",
        ".cjs",
        "/index.ts",
        "/index.js",
    ]
    .iter()
    .filter_map(|suffix| files.get(format!("{path}{suffix}").as_str()).copied());
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

pub fn map(repo: &Repo, revision: &str, output: &Path) -> Result<()> {
    let tree = repo.git(&["ls-tree", "-rz", revision])?;
    let files: BTreeSet<_> = tree
        .split_terminator('\0')
        .filter_map(|entry| entry.split_once('\t'))
        .filter(|(header, name)| {
            header.starts_with("100")
                && source::allowed(name)
                && name.rsplit_once('.').is_some_and(|(_, ext)| {
                    matches!(ext, "ts" | "tsx" | "js" | "jsx" | "cjs" | "mjs")
                })
        })
        .map(|(_, path)| path)
        .collect();
    let mut edges = Vec::new();
    let mut locations = BTreeSet::new();
    let mut omitted = files.len().saturating_sub(32);
    let mut unresolved = 0;
    let mut bytes = 0;
    for &path in files.iter().take(32) {
        let Ok(Some(body)) = repo.blob(revision, path) else {
            omitted += 1;
            continue;
        };
        if body.len() > 65536 || body.len() + bytes > 262144 || source::blocked(&body) {
            omitted += 1;
            continue;
        }
        bytes += body.len();
        locations.insert(path);
        for (name, line) in static_imports(&body, path) {
            let Some(to) = resolve(&files, path, name) else {
                unresolved += 1;
                continue;
            };
            if edges.len() >= 48 {
                unresolved += 1;
                continue;
            }
            let id = hash(format!("{revision}\0{path}\0{line}\0{to}").as_bytes());
            edges.push(json!({"id":id,"from":path,"line":line,"to":to}));
        }
    }
    let result = json!({"schemaVersion":1,"revision":revision,"modules":locations,"directImports":edges,"omittedFiles":omitted,"unresolvedOrOmittedImports":unresolved});
    write_json(&output.join("components.json"), &result)?;
    println!(
        "Component sample: direct relative JS/TS imports only. Runtime paths, aliases and graph completeness unknown. Check callers, documented boundaries and explicitly allowed cycles before inferring intent.\n{}",
        serde_json::to_string(&source::brief(&result))?
    );
    Ok(())
}
