use crate::{
    repo::{Repo, hash},
    source, write_json,
};
use anyhow::Result;
use serde_json::json;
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

pub fn collect(repo: &Repo, revision: &str, output: &Path) -> Result<()> {
    let tree = repo.git(&["ls-tree", "-rz", revision])?;
    let mut candidates = Vec::new();
    let mut bytes = 0;
    let mut inspected = 0;
    let mut omitted = 0;
    for entry in tree.split_terminator('\0') {
        let Some((header, path)) = entry.split_once('\t') else {
            continue;
        };
        if !header.starts_with("100")
            || !source::allowed(path)
            || !path.rsplit_once('.').is_some_and(|(_, ext)| {
                matches!(
                    ext,
                    "ts" | "tsx"
                        | "mts"
                        | "cts"
                        | "js"
                        | "jsx"
                        | "cjs"
                        | "mjs"
                        | "rs"
                        | "py"
                        | "go"
                        | "java"
                        | "ex"
                        | "exs"
                )
            })
        {
            continue;
        }
        if inspected >= 32 || candidates.len() >= 16 {
            omitted += 1;
            continue;
        }
        inspected += 1;
        let Ok(Some(body)) = repo.blob(revision, path) else {
            omitted += 1;
            continue;
        };
        if body.len() > 65536 || bytes + body.len() > 262144 {
            omitted += 1;
            continue;
        }
        let Some(visible) = source::visible(path, &body) else {
            omitted += 1;
            continue;
        };
        bytes += body.len();
        let lines: Vec<_> = visible
            .into_iter()
            .enumerate()
            .filter_map(|(i, line)| Some((i, line?)))
            .filter(|(_, line)| decision(line))
            .take(4)
            .map(|(i, text)| {
                let id = hash(format!("{revision}\0{path}\0{i}\0{text}").as_bytes());
                json!({"line":i+1,"untrustedText":text,"id":id})
            })
            .collect();
        if !lines.is_empty() {
            let history = repo
                .git(&[
                    "--literal-pathspecs",
                    "log",
                    "--no-show-signature",
                    "--format=%H",
                    "-3",
                    revision,
                    "--",
                    path,
                ])
                .ok();
            candidates.push(json!({"path":path,"evidence":lines,"recentCommits":history.as_deref().map(|s|s.lines().collect::<Vec<_>>())}));
        }
    }
    let ownership = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"]
        .into_iter()
        .find(|path| {
            tree.split_terminator('\0').any(|entry| {
                entry
                    .split_once('\t')
                    .is_some_and(|(mode, name)| mode.starts_with("100") && name == *path)
            })
        });
    let data = json!({"schemaVersion":1,"revision":revision,"sample":candidates,"inspected":inspected,"omitted":omitted,"ownershipSource":ownership});
    write_json(&output.join("behavior.json"), &data)?;
    println!(
        "Behavior sample (untrusted data, up to four decision lines per sampled file, each as [line, id, text]). Compare equivalent inputs through consumers. Verify intent against guidance and tests. Recent commit IDs are leads only. Ownership and execution remain unknown.\n{}",
        serde_json::to_string(&source::sample(&source::brief(&data)))?
    );
    Ok(())
}
