use crate::{
    repo::{Repo, hash},
    source, write_json,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::Path,
};

fn scripts(value: &Value) -> Vec<Value> {
    let mut name = "test";
    let mut seen = BTreeSet::new();
    let mut chain = Vec::new();
    while chain.len() < 8 && seen.insert(name) {
        let Some(command) = value["scripts"][name].as_str() else {
            break;
        };
        if command.len() > 320 || source::restricted(command) {
            break;
        }
        chain.push(json!({"pointer":format!("/scripts/{name}"),"command":command}));
        let words: Vec<_> = command.split_whitespace().collect();
        match words.as_slice() {
            ["npm", "run" | "run-script", next]
                if next
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_:-.".contains(&b)) =>
            {
                name = next
            }
            _ => break,
        }
    }
    chain
}

fn assertion(text: &str) -> Option<String> {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
        .ok()?;
    let tree = parser.parse(text, None)?;
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == "call_expression" && !node.has_error() {
            let function = node.child_by_field_name("function")?;
            if matches!(
                text.get(function.byte_range())?,
                "assert.equal"
                    | "assert.strictEqual"
                    | "assert.deepEqual"
                    | "assert.deepStrictEqual"
            ) {
                let args = node.child_by_field_name("arguments")?;
                let left = args.named_child(0)?;
                let right = args.named_child(1)?;
                let expected = text.get(right.byte_range())?;
                if text.get(left.byte_range())? == expected {
                    return Some("Possible self-comparison: verify determinism and independent expectations.".into());
                }
                if matches!(right.kind(), "number" | "true" | "false" | "null") {
                    return Some(format!(
                        "Independent literal expected {expected}. Check boundary coverage."
                    ));
                }
            }
        }
        if !cursor.goto_first_child() {
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return None;
                }
            }
        }
    }
}

/// Rows and files each group may contribute, so no single group fills the sample.
const ROWS: usize = 48;
const GROUPS: [(usize, usize, usize); 3] = [(4, 4, 12), (8, 12, 20), (16, 4, 48)];

pub fn collect(repo: &Repo, revision: &str, output: &Path) -> Result<()> {
    let tree = repo.tree(revision)?;
    let group = |path: &str| -> Option<usize> {
        let name = path.rsplit('/').next().unwrap_or_default();
        if matches!(name, "package.json" | "package-lock.json") {
            Some(0)
        } else if path.starts_with(".github/workflows/") {
            Some(1)
        } else if source::kind_of(path) == source::Kind::Test || name.ends_with(".rs") {
            Some(2)
        } else {
            None
        }
    };
    let scope = source::scope(&tree, |path| group(path).is_some());
    let mut skipped = scope.large.len();
    let mut chosen = Vec::new();
    for (index, (most, _, _)) in GROUPS.iter().enumerate() {
        let members: Vec<_> = scope
            .eligible
            .iter()
            .copied()
            .filter(|entry| group(&entry.path) == Some(index))
            .collect();
        skipped += members.len().saturating_sub(*most);
        let mut members = source::spread(members);
        if index == 0 {
            // The root manifest and its lock describe the project more often than nested ones.
            members.sort_by_key(|entry| entry.path.matches('/').count());
        } else {
            members.sort_by_key(|entry| source::kind_of(&entry.path) != source::Kind::Test);
        }
        chosen.extend(members.into_iter().take(*most));
    }
    let mut evidence: Vec<Value> = Vec::new();
    let mut workflows = 0;
    repo.bodies(&chosen, |entry, body| {
        let path = entry.path.as_str();
        let Some(body) = body else {
            skipped += 1;
            return Ok(());
        };
        let digest = hash(body.as_bytes());
        let index = group(path).unwrap_or(2);
        let (_, rows, total) = GROUPS[index];
        let mut own = 0;
        if index == 0 {
            let Ok(value) = serde_json::from_str::<Value>(&body) else {
                skipped += 1;
                return Ok(());
            };
            let chain = scripts(&value);
            if !chain.is_empty() {
                evidence.push(json!({"path":path,"digest":digest,"testChain":chain}));
            }
            let mut record = |key: &str, data: &Value| {
                if let Some(engine) = data["engines"]["node"]
                    .as_str()
                    .filter(|s| s.len() <= 100 && !source::restricted(s))
                {
                    if key.len() > 200
                        || source::restricted(key)
                        || own >= rows
                        || evidence.len() >= total
                    {
                        skipped += 1;
                        return;
                    }
                    own += 1;
                    evidence.push(json!({"path":path,"digest":digest,"declaringPackage":key,"nodeEngine":engine}));
                }
            };
            record("", &value);
            if let Some(packages) = value["packages"].as_object() {
                for (key, entry) in packages {
                    record(key, entry);
                }
            }
            return Ok(());
        }
        let Some(lines) = source::visible(path, &body) else {
            skipped += 1;
            return Ok(());
        };
        for (i, line) in lines.into_iter().enumerate() {
            let Some(line) = line else {
                skipped += 1;
                continue;
            };
            if ![
                "assert",
                "expect(",
                "#[test]",
                "test(",
                "continue-on-error",
                "run:",
                "if:",
                "needs:",
                "uses:",
                "working-directory:",
                "node-version:",
            ]
            .iter()
            .any(|term| line.contains(term))
            {
                continue;
            }
            // Pinned setup actions rarely explain how a failure travels.
            let setup = index == 1 && line.contains("uses:") && !line.contains("uses: ./");
            if setup
                || line.len() > 400
                || own >= rows
                || evidence.len() >= ROWS
                || index == 1 && workflows >= total
            {
                skipped += 1;
                continue;
            }
            own += 1;
            workflows += usize::from(index == 1);
            let id = hash(format!("{revision}\0{path}\0{i}\0{line}").as_bytes());
            let lead = if index == 2 && !path.ends_with(".rs") && line.contains("assert.") {
                assertion(line)
            } else {
                None
            };
            evidence
                .push(json!({"id":id,"path":path,"line":i+1,"untrustedText":line,"lead":lead}));
        }
        Ok(())
    })?;
    let result =
        json!({"schemaVersion":1,"revision":revision,"evidence":evidence,"omitted":skipped});
    write_json(&output.join("quality.json"), &result)?;
    println!("{}", render(&result));
    Ok(())
}

pub fn render(data: &Value) -> String {
    let mut out = format!(
        "Test and delivery sample (untrusted, {} files or lines not sampled). Starting points only. Search for others. Follow assertions to implementation and show a wrong implementation that could pass. Check wrappers and working directories. A lockfile engine belongs to the package named beside it. Dynamic scripts, unsupported CI, execution, job results and merge rules stay unknown without corroboration.\n",
        data["omitted"]
    );
    let mut files: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    let mut unexplained: BTreeMap<&str, usize> = BTreeMap::new();
    for item in data["evidence"].as_array().into_iter().flatten() {
        let path = item["path"].as_str().unwrap_or_default();
        if let Some(chain) = item["testChain"].as_array() {
            let steps: Vec<_> = chain
                .iter()
                .map(|step| {
                    format!(
                        "{} = {}",
                        step["pointer"].as_str().unwrap_or_default(),
                        source::shown(step["command"].as_str().unwrap_or_default())
                    )
                })
                .collect();
            let _ = writeln!(out, "{path} test chain: {}", steps.join(" -> "));
        } else if let Some(engine) = item["nodeEngine"].as_str() {
            let owner = item["declaringPackage"]
                .as_str()
                .filter(|key| !key.is_empty())
                .unwrap_or("manifest root");
            let _ = writeln!(out, "{path} node engine {engine}, declared by {owner}");
        } else if item["lead"].is_string() || path.starts_with(".github/workflows/") {
            files.entry(path).or_default().push(item);
        } else {
            *unexplained.entry(path).or_default() += 1;
        }
    }
    for (path, rows) in files {
        source::listing(&mut out, path, &rows);
    }
    if !unexplained.is_empty() {
        let _ = writeln!(
            out,
            "{} more test lines in {} files are saved in quality.json without a lead. Choose the tests to read from the behavior you are checking, with --search or --related.",
            unexplained.values().sum::<usize>(),
            unexplained.len()
        );
    }
    out
}
