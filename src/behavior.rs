use crate::{
    repo::{Repo, hash},
    source, write_json,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::path::Path;

fn decision(line: &str) -> bool {
    let text = line.trim_start();
    !text.starts_with("//")
        && !text.starts_with('#')
        && text.len() <= 320
        && [
            "if ", "if(", "match ", "case ", "return ", "=>", " > ", " < ", ">=", "<=", "==", "!=",
            " ? ", "assert",
        ]
        .iter()
        .any(|term| text.contains(term))
}

/// Files sampled before any investigation, chosen across directories by size, never by name.
const SAMPLED: usize = 16;

pub fn collect(repo: &Repo, revision: &str, output: &Path) -> Result<()> {
    let tree = repo.tree(revision)?;
    let scope = source::scope(&tree, |path| source::kind_of(path) <= source::Kind::Test);
    let code = scope.eligible.len();
    let mut files: Vec<_> = source::spread(scope.eligible);
    files.sort_by_key(|entry| source::kind_of(&entry.path));
    files.truncate(4 * SAMPLED);
    let mut inspected = 0;
    let mut chosen = Vec::new();
    repo.bodies(&files, |entry, body| {
        if chosen.len() == SAMPLED {
            return Ok(());
        }
        inspected += 1;
        let Some(body) = body else { return Ok(()) };
        let Some(visible) = source::visible(&entry.path, &body) else {
            return Ok(());
        };
        let lines: Vec<_> = visible
            .into_iter()
            .enumerate()
            .filter_map(|(i, line)| Some((i, line?)))
            .filter(|(_, line)| decision(line))
            .take(4)
            .map(|(i, text)| {
                let id = hash(format!("{revision}\0{}\0{i}\0{text}", entry.path).as_bytes());
                json!({"line":i+1,"untrustedText":text,"id":id})
            })
            .collect();
        if !lines.is_empty() {
            chosen.push((entry.path.clone(), lines));
        }
        Ok(())
    })?;
    chosen.sort_by(|(a, _), (b, _)| a.cmp(b));
    let candidates: Vec<_> = chosen
        .into_iter()
        .map(|(path, lines)| {
            let history = repo
                .git(&[
                    "--literal-pathspecs",
                    "log",
                    "--no-show-signature",
                    "--format=%H",
                    "-3",
                    revision,
                    "--",
                    &path,
                ])
                .ok();
            json!({"path":path,"evidence":lines,"recentCommits":history.as_deref().map(|s|s.lines().collect::<Vec<_>>())})
        })
        .collect();
    let ownership = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"]
        .into_iter()
        .find(|path| {
            tree.iter()
                .any(|entry| entry.regular && entry.path == *path)
        });
    let data = json!({"schemaVersion":1,"revision":revision,"sample":candidates,"inspected":inspected,"omitted":code - inspected,"ownershipSource":ownership});
    write_json(&output.join("behavior.json"), &data)?;
    println!("{}", render(&data));
    Ok(())
}

pub fn render(data: &Value) -> String {
    let mut out = format!(
        "Behavior sample (untrusted data, up to four decision lines from {} files spread across directories, {} code files not sampled). Starting points only. Search for others. Compare equivalent inputs through consumers. Verify intent against guidance and tests. Ownership file: {}.\n",
        data["sample"].as_array().map_or(0, Vec::len),
        data["omitted"],
        data["ownershipSource"].as_str().unwrap_or("none found")
    );
    for file in data["sample"].as_array().into_iter().flatten() {
        let rows: Vec<_> = file["evidence"].as_array().into_iter().flatten().collect();
        source::listing(&mut out, file["path"].as_str().unwrap_or_default(), &rows);
    }
    out
}
