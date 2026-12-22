use crate::{
    repo::{Repo, hash},
    source, write_json,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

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

pub fn collect(repo: &Repo, revision: &str, output: &Path) -> Result<()> {
    let tree = repo.git(&["ls-tree", "-rz", revision])?;
    let mut evidence = Vec::new();
    let mut skipped = 0;
    let mut bytes = 0;
    let mut files = 0;
    for entry in tree.split_terminator('\0') {
        let Some((header, path)) = entry.split_once('\t') else {
            continue;
        };
        if !header.starts_with("100") || !source::allowed(path) {
            continue;
        }
        let name = path.rsplit('/').next().unwrap_or("");
        let workflow = path.starts_with(".github/workflows/");
        let rust = name.ends_with(".rs");
        let manifest = matches!(name, "package.json" | "package-lock.json");
        if !manifest
            && !workflow
            && !rust
            && !path.contains(".test.")
            && !path.contains(".spec.")
            && !path
                .split('/')
                .any(|p| matches!(p, "test" | "tests" | "__tests__"))
        {
            continue;
        }
        if files >= 32 || evidence.len() >= 48 {
            skipped += 1;
            continue;
        }
        files += 1;
        let Ok(Some(body)) = repo.blob(revision, path) else {
            skipped += 1;
            continue;
        };
        if bytes + body.len() > 1024 * 1024 {
            skipped += 1;
            continue;
        }
        bytes += body.len();
        let digest = hash(body.as_bytes());
        if manifest {
            let Ok(value) = serde_json::from_str::<Value>(&body) else {
                skipped += 1;
                continue;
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
                    if key.len() > 200 || source::restricted(key) || evidence.len() >= 48 {
                        skipped += 1;
                        return;
                    }
                    evidence.push(json!({"path":path,"digest":digest,"declaringPackage":key,"nodeEngine":engine}));
                }
            };
            record("", &value);
            if let Some(packages) = value["packages"].as_object() {
                for (key, entry) in packages {
                    record(key, entry);
                }
            }
            continue;
        }
        let Some(lines) = source::visible(path, &body) else {
            skipped += 1;
            continue;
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
            if line.len() > 400 || evidence.len() >= 48 {
                skipped += 1;
                continue;
            }
            let id = hash(format!("{revision}\0{path}\0{i}\0{line}").as_bytes());
            let lead = if !workflow && !rust && line.contains("assert.") {
                assertion(line)
            } else {
                None
            };
            evidence.push(json!({"id":id,"path":path,"line":i+1,"untrustedText":line,"lead":lead}));
        }
    }
    let result =
        json!({"schemaVersion":1,"revision":revision,"evidence":evidence,"omitted":skipped});
    write_json(&output.join("quality.json"), &result)?;
    println!(
        "Test and delivery sample (untrusted, each line as [line, id, text, path, lead when present]). Follow assertions to implementation and show a wrong implementation that could pass. Check wrappers and working directories. Empty package key denotes the manifest root. Other keys identify the declaring lockfile package. Dynamic scripts, unsupported CI, execution, job results and merge rules stay unknown without corroboration.\n{}",
        serde_json::to_string(&source::sample(&source::brief(&result)))?
    );
    Ok(())
}
