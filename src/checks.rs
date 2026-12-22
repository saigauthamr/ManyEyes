use crate::{
    readiness::read_json,
    repo::{Repo, local_path},
};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

pub const TESTING_SCOPE: &str = "Committed root npm manifest";
pub const ARCHITECTURE: &str = "architecture.dependency.direction";
pub const MAINTAINABILITY: &str = "maintainability.shared-policy";
pub const TESTING: &str = "testing.npm.declaration";

pub struct Assessment {
    pub stem: &'static str,
    pub report_name: &'static str,
    pub data: Value,
    pub report: String,
}

pub fn testing(repo: &Repo, revision: &str) -> Result<Assessment> {
    let path = "package.json";
    let (result, observation) = if repo.regular_file(revision, path)? {
        match repo
            .blob(revision, path)
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        {
            Some(manifest)
                if manifest["scripts"]["test"]
                    .as_str()
                    .is_some_and(|command| !command.trim().is_empty()) =>
            {
                (
                    json!({"status":"observed","evidence":{"path":path,"pointer":"/scripts/test"}}),
                    "Observed a non-empty npm test declaration at `package.json#/scripts/test`.",
                )
            }
            Some(_) => unknown("The committed manifest has no non-empty scripts.test string."),
            None => unknown("The committed root package.json could not be read as bounded JSON."),
        }
    } else {
        unknown("No regular root package.json is recorded at this revision.")
    };
    let status = result["status"].as_str().context("Missing result status")?;
    let report = format!(
        "# ManyEyes assessment\n\nRevision `{revision}`\n\nScope: {TESTING_SCOPE}\n\nCriterion `{TESTING}`\n\n**{status}**. {observation}\n\nTest execution, enforcement and quality are unverified.\n"
    );
    Ok(Assessment {
        stem: "assessment",
        report_name: "report.md",
        report,
        data: json!({"schemaVersion":1,"revision":revision,"scope":TESTING_SCOPE,"criterion":TESTING,"result":result}),
    })
}

fn unknown(reason: &str) -> (Value, &str) {
    (json!({"status":"unknown","reason":reason}), reason)
}

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-.".contains(&byte))
}

fn configured(repo: &Repo, revision: &str, file: &str) -> Result<Option<Value>> {
    repo.blob(revision, file)?
        .map(|text| serde_json::from_str(&text).with_context(|| format!("Invalid {file}.")))
        .transpose()
}

pub fn maintainability(repo: &Repo, revision: &str) -> Result<Assessment> {
    let policy = "manyeyes.maintainability.json";
    let configured = configured(repo, revision, policy)?;
    let mut findings = Vec::new();
    let mut lines = vec![
        "# ManyEyes maintainability assessment".into(),
        "".into(),
        format!("Revision {revision}"),
        "".into(),
        "Scope covers declared comparisons of committed JSON policy values.".into(),
        "".into(),
    ];
    if let Some(config) = &configured {
        let comparisons = config["comparisons"]
            .as_array()
            .filter(|list| list.len() <= 100)
            .context("Expected up to 100 maintainability comparisons.")?;
        for (index, item) in comparisons.iter().enumerate() {
            let id = item["id"].as_str().filter(|s| identifier(s)).context(
                "A comparison needs a rule ID and a shared, independent or unknown relationship.",
            )?;
            let relationship = item["relationship"].as_str().filter(|s| matches!(*s, "shared" | "independent" | "unknown"))
                .context("A comparison needs a rule ID and a shared, independent or unknown relationship.")?;
            let mut locations = Vec::new();
            let mut values = Vec::new();
            let mut references = Vec::new();
            for name in ["left", "right"] {
                let endpoint = &item[name];
                let path = endpoint["path"]
                    .as_str()
                    .filter(|s| policy_path(s))
                    .context("Each policy location needs a tracked JSON path and JSON pointer.")?;
                let pointer = endpoint["pointer"]
                    .as_str()
                    .filter(|s| valid_pointer(s))
                    .context("Each policy location needs a tracked JSON path and JSON pointer.")?;
                locations.push(json!({"path":path,"pointer":pointer}));
                references.push(format!("{path}#{pointer}"));
                values.push(
                    repo.blob(revision, path)?
                        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                        .and_then(|value| value.pointer(pointer).cloned()),
                );
            }
            if locations[0] == locations[1] {
                bail!("Choose two distinct policy locations.");
            }
            let status = if relationship == "independent" {
                "not applicable"
            } else if relationship != "shared" || values.contains(&None) {
                "unknown"
            } else if values[0] == values[1] {
                "satisfied"
            } else {
                "confirmed divergence"
            };
            let intent = format!("{policy}#/comparisons/{index}/relationship");
            lines.push(format!(
                "- **{status}** · {id}. Sources: {}. Intent: {intent}.",
                references.join(" and ")
            ));
            if status == "confirmed divergence" {
                lines.push("  Two values governed by a shared policy differ. Review the current intended value with the owner and add a comparison test or align the copies. A shared configuration costs more to coordinate and may couple consumers. Estimated effort is small for aligning values, with integration effort dependent on owners and rollout.".into());
            }
            findings.push(json!({"id":id,"status":status,"locations":locations,"intent":intent}));
        }
    }
    if findings.is_empty() {
        lines.push("**Unknown.** No policy relationships were supplied. This check covers declared JSON values only. Duplicated decisions and the cost of change in source remain uninvestigated.".into());
    }
    lines.push(String::new());
    Ok(Assessment {
        stem: "maintainability",
        report_name: "maintainability.md",
        report: lines.join("\n"),
        data: json!({"schemaVersion":1,"revision":revision,"criterion":MAINTAINABILITY,"findings":findings}),
    })
}

fn policy_path(path: &str) -> bool {
    let (dirs, name) = path.rsplit_once('/').unwrap_or(("", path));
    name.strip_suffix(".json").is_some_and(|stem| {
        !stem.is_empty() && !stem.starts_with('.') && local_path(name) && !name.contains('@')
    }) && dirs.trim_end_matches('/').split('/').all(|part| {
        part.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
    })
}

fn valid_pointer(pointer: &str) -> bool {
    let Some(body) = pointer.strip_prefix('/') else {
        return false;
    };
    if body.is_empty() {
        return false;
    }
    let mut chars = body.chars();
    while let Some(ch) = chars.next() {
        if ch == '~' {
            if !matches!(chars.next(), Some('0' | '1')) {
                return false;
            }
        } else if ch <= ' ' || ch == '#' {
            return false;
        }
    }
    true
}

struct Rule<'a> {
    id: &'a str,
    from: &'a str,
    to: &'a str,
    decision: &'a str,
}

pub fn load_graph(path: &Path, revision: &str) -> Result<Value> {
    verify_graph(read_json(path, 4 * 1024 * 1024)?, revision)
}

pub fn verify_graph(saved: Value, revision: &str) -> Result<Value> {
    if saved["schemaVersion"] != 1
        || saved["revision"] != revision
        || saved["analyzer"] != "dependency-cruiser"
        || !saved["graph"]["modules"].is_array()
    {
        bail!(
            "Saved graph must identify dependency-cruiser, schema version 1 and this committed revision."
        );
    }
    Ok(saved)
}

pub fn architecture(repo: &Repo, revision: &str, saved: &Value) -> Result<Assessment> {
    let modules = saved["graph"]["modules"]
        .as_array()
        .context("Expected graph modules")?;
    let config = configured(repo, revision, "manyeyes.architecture.json")?;
    let mut rules = Vec::new();
    if let Some(config) = &config {
        let list = config["rules"]
            .as_array()
            .filter(|list| !list.is_empty())
            .context("Invalid architecture rulebook.")?;
        for item in list {
            let id = item["id"].as_str().filter(|id| identifier(id));
            let from = item["from"].as_str().filter(|path| local_path(path));
            let to = item["to"].as_str().filter(|path| local_path(path));
            let decision = item["decision"]
                .as_str()
                .filter(|decision| matches!(*decision, "allow" | "deny"));
            let (Some(id), Some(from), Some(to), Some(decision)) = (id, from, to, decision) else {
                bail!("Each architecture rule needs an id, from and to paths, and allow or deny.");
            };
            rules.push(Rule {
                id,
                from,
                to,
                decision,
            });
        }
    }
    let mut observations = Vec::new();
    let mut lines = vec!["# ManyEyes architecture assessment".into(), "".into(), format!("Revision {revision}"), "".into(),
        "Scope covers edges in the supplied graph. Confirmed violations require a matching committed static import and a deny rule.".into(),
        "Graph completeness and analyzer settings were not independently verified. Missing edges cannot establish conformance.".into(), "".into()];
    let mut seen = HashSet::new();
    let mut blobs = HashMap::new();
    let mut skipped = 0;
    for (i, module) in modules.iter().enumerate() {
        let Some(source) = module["source"].as_str().filter(|s| local_path(s)) else {
            skipped += 1;
            continue;
        };
        let Some(dependencies) = module["dependencies"].as_array() else {
            skipped += 1;
            continue;
        };
        for (j, edge) in dependencies.iter().enumerate() {
            let target = edge["resolved"]
                .as_str()
                .filter(|s| local_path(s) && !s.starts_with("node_modules/"));
            let specifier = edge["module"].as_str();
            let (Some(target), Some(specifier)) = (target, specifier) else {
                skipped += 1;
                continue;
            };
            if edge["couldNotResolve"] == true {
                skipped += 1;
                continue;
            }
            if !seen.insert((source, target, specifier)) {
                continue;
            }
            for path in [source, target] {
                if let std::collections::hash_map::Entry::Vacant(entry) = blobs.entry(path) {
                    entry.insert(repo.blob(revision, path)?);
                }
            }
            let line = if blobs[target].is_some() {
                blobs[source]
                    .as_deref()
                    .and_then(|blob| source_line(blob, source, target, specifier))
            } else {
                None
            };
            let applicable: Vec<_> = rules
                .iter()
                .filter(|rule| covers(source, rule.from) && covers(target, rule.to))
                .collect();
            let exact = |rule: &&Rule<'_>| rule.from == source && rule.to == target;
            let deny = applicable.iter().any(|rule| rule.decision == "deny");
            let allow = applicable.iter().any(|rule| rule.decision == "allow");
            let exception = applicable
                .iter()
                .any(|rule| exact(rule) && rule.decision == "allow")
                && !applicable
                    .iter()
                    .any(|rule| exact(rule) && rule.decision == "deny");
            let disposition = if line.is_none() {
                "unverified edge"
            } else if allow && deny && !exception {
                "conflicting policy"
            } else if allow {
                "permitted"
            } else if deny {
                "confirmed violation"
            } else {
                "unknown intent"
            };
            let graph_pointer = format!("/graph/modules/{i}/dependencies/{j}");
            let ids: Vec<_> = applicable.iter().map(|rule| rule.id).collect();
            let display_ids = if ids.is_empty() {
                "none".into()
            } else {
                ids.join(", ")
            };
            let label = line.map_or_else(|| source.to_owned(), |line| format!("{source}:{line}"));
            lines.push(format!("- **{disposition}** · {label} → {target}. Rules: {display_ids} · Saved graph: {graph_pointer}"));
            let mut observation = json!({"source":source,"target":target,"disposition":disposition,"ruleIds":ids,"graphPointer":graph_pointer});
            if let Some(line) = line {
                observation["line"] = json!(line);
            }
            observations.push(observation);
        }
    }
    lines.extend([
        "".into(),
        format!("Skipped {skipped} unsupported or unresolved entries."),
        "Policy location is the committed manyeyes.architecture.json.".into(),
        "".into(),
    ]);
    Ok(Assessment {
        stem: "architecture",
        report_name: "architecture.md",
        report: lines.join("\n"),
        data: json!({"schemaVersion":1,"revision":revision,"criterion":ARCHITECTURE,"observations":observations,"skipped":skipped}),
    })
}

fn covers(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Files a relative import can name. TypeScript sources often import `./a.js` for `a.ts`.
pub fn import_candidates(source: &str, specifier: &str) -> Option<Vec<String>> {
    if !matches!(specifier, "." | "..")
        && !specifier.starts_with("./")
        && !specifier.starts_with("../")
    {
        return None;
    }
    let mut parts: Vec<_> = source.split('/').collect();
    parts.pop();
    for part in specifier.split('/') {
        match part {
            "." | "" => (),
            ".." => {
                parts.pop()?;
            }
            rest => parts.push(rest),
        }
    }
    let path = parts.join("/");
    let extensions = ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];
    let mut found: Vec<String> = extensions
        .iter()
        .map(|ext| format!("{path}.{ext}"))
        .collect();
    let folder = if path.is_empty() {
        String::new()
    } else {
        format!("{path}/")
    };
    found.extend(extensions.iter().map(|ext| format!("{folder}index.{ext}")));
    for (runtime, sources) in [
        (".js", &[".ts", ".tsx"][..]),
        (".jsx", &[".tsx"]),
        (".mjs", &[".mts"]),
        (".cjs", &[".cts"]),
    ] {
        if let Some(stem) = path.strip_suffix(runtime) {
            found.extend(sources.iter().map(|ext| format!("{stem}{ext}")));
        }
    }
    found.push(path);
    Some(found)
}

fn source_line(blob: &str, source: &str, target: &str, specifier: &str) -> Option<usize> {
    if !import_candidates(source, specifier)?
        .iter()
        .any(|path| path == target)
    {
        return None;
    }
    static_imports(blob, source)
        .into_iter()
        .find_map(|(name, line)| (name == specifier).then_some(line))
}

pub fn static_imports<'a>(blob: &'a str, source: &str) -> Vec<(&'a str, usize)> {
    let mut imports = Vec::new();
    let mut parser = tree_sitter::Parser::new();
    let language = if source.ends_with(".tsx") || source.ends_with(".jsx") {
        tree_sitter_typescript::LANGUAGE_TSX
    } else {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT
    };
    if parser.set_language(&language.into()).is_err() {
        return imports;
    }
    let Some(tree) = parser.parse(blob, None) else {
        return imports;
    };
    let root = tree.root_node();
    let mut cursor = root.walk();
    for statement in root.named_children(&mut cursor) {
        if statement.has_error()
            || !matches!(statement.kind(), "import_statement" | "export_statement")
        {
            continue;
        }
        let Some(literal) = statement.child_by_field_name("source") else {
            continue;
        };
        let Some(raw) = blob.get(literal.byte_range()) else {
            continue;
        };
        if let Some(raw) = raw
            .strip_prefix(['\'', '"'])
            .and_then(|raw| raw.strip_suffix(['\'', '"']))
            && !raw.contains('\\')
        {
            imports.push((raw, literal.start_position().row + 1));
        }
    }
    imports
}
