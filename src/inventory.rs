use crate::{
    readiness::Focus,
    repo::{Repo, local_path},
};
use anyhow::Result;
use serde::Serialize;
use std::{collections::BTreeSet, fmt::Write};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    pub root_npm: bool,
    pub typescript: bool,
    pub workspace: bool,
    manifests: Vec<String>,
    controls: Vec<String>,
    examples: Vec<String>,
    excluded: BTreeSet<String>,
    omitted: usize,
}

pub fn excluded(path: &str) -> bool {
    path.split('/').any(|part| {
        matches!(
            part,
            "node_modules" | "vendor" | "generated" | "dist" | "target" | "coverage" | "build"
        )
    })
}

impl Inventory {
    pub fn discover(repo: &Repo, revision: &str) -> Result<Self> {
        let tree = repo.git(&["ls-tree", "-rz", revision])?;
        let mut result = Self::default();
        for entry in tree.split_terminator('\0') {
            let Some((header, path)) = entry.split_once('\t') else {
                continue;
            };
            if !local_path(path) || !header.starts_with("100") || path.len() > 240 {
                result.omitted += 1;
                continue;
            }
            if excluded(path) {
                if let Some(part) = path.split('/').find(|part| excluded(part)) {
                    result.excluded.insert(part.into());
                }
                continue;
            }
            let name = path.rsplit('/').next().unwrap_or_default();
            let label = match name {
                "Cargo.toml" => {
                    let workspace = result.manifests.len() < 32
                        && repo
                            .blob(revision, path)
                            .ok()
                            .flatten()
                            .is_some_and(|body| {
                                body.lines().any(|line| {
                                    line.split('#').next().unwrap_or("").trim() == "[workspace]"
                                })
                            });
                    result.workspace |= workspace;
                    result.manifests.push(format!(
                        "Rust / Cargo{}: {path}",
                        if workspace { " workspace" } else { "" }
                    ));
                    continue;
                }
                "package.json" => {
                    result.root_npm |= path == "package.json";
                    result
                        .manifests
                        .push(format!("npm package manifest: {path}"));
                    continue;
                }
                "tsconfig.json" => {
                    result.typescript = true;
                    "TypeScript configuration"
                }
                "main.rs" if path.ends_with("src/main.rs") => "Likely Rust CLI entry",
                "lib.rs" => "Rust library candidate",
                "Cargo.lock" | "package-lock.json" => "Dependency lock",
                "README.md" => "Project documentation",
                _ if path.starts_with(".github/workflows/") => "Delivery workflow candidate",
                _ if path.ends_with(".rs") && path.split('/').any(|p| p == "tests") => {
                    "Rust integration test candidate"
                }
                _ if path.contains(".test.") || path.contains(".spec.") => "Test candidate",
                _ => {
                    if result.examples.len() < 12
                        && !name.starts_with('.')
                        && !name.ends_with(".pem")
                        && !name.ends_with(".key")
                    {
                        result.examples.push(path.into());
                    } else {
                        result.omitted += 1;
                    }
                    continue;
                }
            };
            if result.controls.len() < 64 {
                result.controls.push(format!("{label}: {path}"));
            } else {
                result.omitted += 1;
            }
        }
        Ok(result)
    }

    pub fn plan(&self, focus: Focus) -> String {
        let mut out = String::from(
            "\n## Committed scope\n\nDirty state unknown. Local changes and untracked files are excluded. No target programs run. Paths indicate candidates, not executed controls.\n",
        );
        for line in self.manifests.iter().chain(&self.controls).take(80) {
            let _ = writeln!(out, "- {line}");
        }
        if self.manifests.is_empty() {
            out.push_str("Unsupported or unidentified stack. No Cargo or npm manifest detected. Supply build context for a source review.\n");
        }
        if !self.examples.is_empty() {
            let _ = writeln!(
                out,
                "Other committed paths (sample): {}",
                self.examples.join(", ")
            );
        }
        for name in &self.excluded {
            let _ = writeln!(
                out,
                "- {name}/ excluded as likely generated or third-party output."
            );
        }
        let omitted =
            self.omitted + (self.manifests.len() + self.controls.len()).saturating_sub(80);
        let _ = writeln!(
            out,
            "{omitted} additional entries omitted by path, type or display limits. Tree listing limited to 1 MiB. Workspace detection samples up to 32 manifests."
        );
        let questions = match focus {
            Focus::Standard => "component boundaries, maintainability, tests and delivery",
            Focus::Testing => "tests and delivery",
            Focus::Delivery => "delivery and release gates",
            Focus::Architecture => "component boundaries",
            Focus::Maintainability => "maintainability",
        };
        let _ = writeln!(
            out,
            "Plan: review {questions}. Use --focus to narrow the audit or --max-activities to cap new checks."
        );
        if focus.testing() && !self.root_npm {
            out.push_str("Test effectiveness and delivery remain unknown. Review the component test sources and CI configuration before relying on coverage.\n");
        }
        out
    }
}
