//! A map of the committed project for choosing where to look. It names paths and counts only
//! and never picks source lines. See docs/adr/0009-project-map.md.

use crate::{
    repo::{Entry, Repo},
    retrieval::{exclusions, expand},
    source::{self, Kind, kind_of},
    write_json,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    path::Path,
};

/// Rows printed for each part. The rest is counted and reachable with --files.
const COMPONENTS: usize = 12;
const ENTRIES: usize = 12;
const TESTS: usize = 8;
const FOLDERS: usize = 24;

fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// The deepest directory with a manifest that contains the path.
fn owner<'a>(roots: &[&'a str], path: &str) -> Option<&'a str> {
    roots
        .iter()
        .copied()
        .filter(|root| root.is_empty() || path.starts_with(&format!("{root}/")))
        .max_by_key(|root| root.len())
}

/// Why a file name suggests a program or library starts there.
fn entry(root: &str, path: &str) -> Option<&'static str> {
    let inner = path.strip_prefix(root)?.trim_start_matches('/');
    let (within, name) = inner.rsplit_once('/').unwrap_or(("", inner));
    let (stem, extension) = name.split_once('.')?;
    let top = matches!(within, "" | "src" | "lib" | "app");
    match (stem, extension) {
        ("main", "rs" | "go" | "py") | ("__main__", "py") => Some("program"),
        (_, "rs") if within == "src/bin" => Some("program"),
        ("lib", "rs") if within == "src" => Some("library"),
        ("build", "rs") => None,
        ("index", _) if top => Some("package root"),
        ("main" | "server" | "app" | "cli" | "extension" | "application", _) if top => {
            Some("start file")
        }
        _ => None,
    }
}

/// Files a package manifest declares, without following scripts or build output.
fn declared(root: &str, manifest: &Value) -> Vec<String> {
    let mut named: Vec<&str> = ["main", "module", "bin"]
        .iter()
        .filter_map(|key| manifest[key].as_str())
        .collect();
    named.extend(
        manifest["bin"]
            .as_object()
            .into_iter()
            .flat_map(|bins| bins.values())
            .filter_map(Value::as_str),
    );
    named
        .into_iter()
        .map(|path| {
            let path = path.trim_start_matches("./");
            if root.is_empty() {
                path.into()
            } else {
                format!("{root}/{path}")
            }
        })
        .collect()
}

pub fn collect(repo: &Repo, revision: &str, output: &Path) -> Result<()> {
    let tree = repo.tree(revision)?;
    let scope = source::scope(&tree, |_| true);
    let manifests: Vec<&Entry> = scope
        .eligible
        .iter()
        .copied()
        .filter(|entry| {
            matches!(
                entry.path.rsplit('/').next(),
                Some("Cargo.toml" | "package.json" | "pyproject.toml" | "mix.exs")
            )
        })
        .collect();
    let roots: BTreeSet<&str> = manifests.iter().map(|entry| folder(&entry.path)).collect();
    let roots: Vec<&str> = roots.into_iter().collect();
    let mut counts: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    let mut tests: BTreeMap<&str, usize> = BTreeMap::new();
    for file in &scope.eligible {
        let kind = kind_of(&file.path);
        if let Some(root) = owner(&roots, &file.path) {
            counts.entry(root).or_default()[kind as usize] += 1;
        }
        if kind == Kind::Test {
            *tests.entry(folder(&file.path)).or_default() += 1;
        }
    }
    let code = |root: &str| {
        counts
            .get(root)
            .map_or(0, |count| count[Kind::Code as usize])
    };
    let packages: Vec<&Entry> = manifests
        .iter()
        .copied()
        .filter(|entry| entry.path.ends_with("package.json"))
        .collect();
    let mut starts: BTreeMap<String, &str> = BTreeMap::new();
    repo.bodies(&packages, |entry, body| {
        let value = body.and_then(|body| serde_json::from_str::<Value>(&body).ok());
        for path in value.iter().flat_map(|v| declared(folder(&entry.path), v)) {
            // A declared file under build output is absent here, so the name rules apply instead.
            if let Some(file) = scope.eligible.iter().find(|file| file.path == path) {
                starts.insert(file.path.clone(), "declared in package.json");
            }
        }
        Ok(())
    })?;
    for file in &scope.eligible {
        let root = owner(&roots, &file.path).unwrap_or_default();
        if kind_of(&file.path) == Kind::Code
            && let Some(reason) = entry(root, &file.path)
        {
            starts.entry(file.path.clone()).or_insert(reason);
        }
    }
    let mut starts: Vec<_> = starts.into_iter().collect();
    let depth = |path: &str| path.matches('/').count();
    // Larger components first, so names never decide what is shown.
    starts.sort_by_key(|(path, _)| {
        let root = owner(&roots, path).unwrap_or_default();
        (
            Reverse(code(root)),
            root.to_owned(),
            depth(path),
            path.clone(),
        )
    });
    let mut components: Vec<_> = counts.iter().collect();
    components.sort_by_key(|(root, count)| (Reverse(count[0] + count[1]), **root));
    let mut tests: Vec<_> = tests.into_iter().collect();
    tests.sort_by_key(|(folder, count)| (Reverse(*count), *folder));
    let mut files: Vec<_> = scope.eligible.iter().map(|e| e.path.as_str()).collect();
    files.sort_unstable();
    let workflows: Vec<_> = files
        .iter()
        .filter(|path| path.starts_with(".github/workflows/"))
        .collect();
    let owners = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"]
        .into_iter()
        .find(|path| files.contains(path));
    let data = json!({
        "schemaVersion":1,"revision":revision,"readable":files.len(),
        "components":components.iter().map(|(root, count)| json!({"path":root,"code":count[0],"test":count[1],"config":count[2],"docs":count[3]})).collect::<Vec<_>>(),
        "entryPoints":starts.iter().map(|(path, reason)| json!({"path":path,"reason":reason})).collect::<Vec<_>>(),
        "testDirectories":tests.iter().map(|(path, count)| json!({"path":path,"files":count})).collect::<Vec<_>>(),
        "workflows":workflows,"ownershipSource":owners,
        "directories":expand(&files, "", FOLDERS).into_iter().map(|(path, text)| json!({"path":path,"holds":text.trim()})).collect::<Vec<_>>(),
        "notReadable":exclusions(&scope)});
    write_json(&output.join("map.json"), &data)?;
    println!("{}", render(&data));
    Ok(())
}

fn place(value: &Value) -> &str {
    match value["path"].as_str() {
        Some("") | None => "./",
        Some(path) => path,
    }
}

/// Print the first rows and count the rest.
fn section(
    out: &mut String,
    title: &str,
    data: &Value,
    most: usize,
    row: impl Fn(&Value) -> String,
) {
    let items = data.as_array().map_or(&[][..], Vec::as_slice);
    if items.is_empty() {
        let _ = writeln!(out, "{title}: none identified.");
        return;
    }
    let shown: Vec<_> = items.iter().take(most).map(row).collect();
    let _ = write!(out, "{title}: {}", shown.join(", "));
    if items.len() > most {
        let _ = write!(out, " and {} more", items.len() - most);
    }
    out.push('\n');
}

pub fn render(data: &Value) -> String {
    let mut out = format!(
        "Project map (untrusted path names, {} readable files). Names suggest roles and prove nothing. No source was selected for you.\n",
        data["readable"]
    );
    section(
        &mut out,
        "Components by manifest",
        &data["components"],
        COMPONENTS,
        |item| {
            format!(
                "{} ({} code, {} test)",
                place(item),
                item["code"],
                item["test"]
            )
        },
    );
    section(
        &mut out,
        "Likely entry points",
        &data["entryPoints"],
        ENTRIES,
        |item| {
            format!(
                "{} ({})",
                place(item),
                item["reason"].as_str().unwrap_or_default()
            )
        },
    );
    section(
        &mut out,
        "Test files by directory",
        &data["testDirectories"],
        TESTS,
        |item| format!("{} ({})", place(item), item["files"]),
    );
    section(&mut out, "Workflows", &data["workflows"], TESTS, |item| {
        item.as_str().unwrap_or_default().into()
    });
    let _ = writeln!(
        out,
        "Ownership file: {}. Tests inside source files are not counted.\nDirectories:",
        data["ownershipSource"].as_str().unwrap_or("none found")
    );
    for item in data["directories"].as_array().into_iter().flatten() {
        let _ = writeln!(
            out,
            "{} {}",
            place(item),
            item["holds"].as_str().unwrap_or_default()
        );
    }
    let left = data["notReadable"].as_str().unwrap_or_default();
    if !left.is_empty() {
        let _ = writeln!(out, "Not readable, so unknown: {left}.");
    }
    out.push_str("Open any row with --files <directory>. Find rows counted as more with a glob such as --files '**/package.json', and continue long lists with --page <n>. Use --related <file> for importers and mentions. These are free.\n");
    out
}
