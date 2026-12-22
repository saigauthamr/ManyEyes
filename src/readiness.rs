use crate::{
    inventory::Inventory,
    repo::{LIMIT, Repo, is_revision},
};
use anyhow::{Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeSet, env, fs, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Focus {
    #[default]
    Standard,
    Testing,
    Delivery,
    Architecture,
    Maintainability,
}

impl Focus {
    pub fn family(self) -> Option<&'static str> {
        match self {
            Self::Architecture => Some("architecture"),
            Self::Maintainability => Some("maintainability"),
            Self::Testing => Some("testing"),
            Self::Delivery => Some("delivery"),
            Self::Standard => None,
        }
    }
    pub fn testing(self) -> bool {
        matches!(self, Self::Standard | Self::Testing | Self::Delivery)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Choice {
    Approve,
    Select,
    Decline,
    Pause,
}

#[derive(Serialize)]
pub struct Capability {
    pub id: &'static str,
    pub requirement: &'static str,
    pub resolution: &'static str,
    pub detail: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readiness<'a> {
    pub resolution: String,
    inventory: Inventory,
    schema_version: u32,
    repository: String,
    revision: &'a str,
    focus: Focus,
    saved_testing_evidence: &'static str,
    capabilities: Vec<Capability>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup<'a> {
    schema_version: u32,
    repository: &'a str,
    revision: &'a str,
    focus: Focus,
    offered: Vec<&'static str>,
    choice: &'static str,
    approved: BTreeSet<&'static str>,
    declined: Vec<&'static str>,
}

impl Setup<'_> {
    pub fn limited(&self) -> bool {
        !self.offered.is_empty()
    }
    pub fn graph_offered(&self) -> bool {
        self.offered.contains(&"dependency-graph")
    }
    pub fn waiting(&self) -> bool {
        matches!(self.choice, "awaiting-choice" | "pause")
    }
}

pub fn read_json(path: &Path, limit: usize) -> Result<Value> {
    use std::io::Read;
    if !fs::metadata(path)?.is_file() {
        bail!("Expected a regular JSON file.");
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        bail!("JSON input exceeds the permitted size.");
    }
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn saved_evidence(
    path: Option<&Path>,
    revision: &str,
    expected: Option<&Value>,
) -> &'static str {
    let Some(path) = path else { return "missing" };
    let value = match read_json(path, LIMIT) {
        Ok(value) => value,
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
        {
            return "missing";
        }
        Err(_) => return "incompatible",
    };
    let Some(old_revision) = value["revision"]
        .as_str()
        .filter(|value| is_revision(value))
    else {
        return "incompatible";
    };
    if value["schemaVersion"] != 1 || value["scope"] != crate::checks::TESTING_SCOPE {
        return "incompatible";
    }
    if old_revision != revision {
        return "stale";
    }
    if expected == Some(&value) {
        "reused"
    } else {
        "unverified"
    }
}

fn detected(repo: &Repo) -> bool {
    let local = std::iter::once(repo.0.join("node_modules/.bin"));
    let path = env::var_os("PATH").unwrap_or_default();
    let names = if cfg!(windows) {
        ["dependency-cruiser.cmd", "depcruise.cmd"]
    } else {
        ["dependency-cruiser", "depcruise"]
    };
    local
        .chain(env::split_paths(&path))
        .filter(|dir| dir.is_absolute())
        .any(|dir| {
            names.iter().any(|name| {
                let Ok(metadata) = fs::metadata(dir.join(name)) else {
                    return false;
                };
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
                }
                #[cfg(not(unix))]
                {
                    metadata.is_file()
                }
            })
        })
}

impl<'a> Readiness<'a> {
    pub fn new(
        repo: &Repo,
        revision: &'a str,
        focus: Focus,
        evidence: &'static str,
        has_graph: bool,
        has_cargo: bool,
        inventory: Inventory,
    ) -> Result<Self> {
        let mut capabilities = Vec::new();
        if focus.testing() && inventory.root_npm {
            let reused = evidence == "reused";
            capabilities.push(Capability {
                id: "test-declaration", requirement: "required",
                resolution: if reused { "satisfied" } else { "alternative" },
                detail: if reused { "Reused the saved declaration result after verifying it against committed Git evidence." }
                    else { "Use Git to inspect the committed root npm manifest. This can establish a declaration only." },
            });
            capabilities.push(Capability { id: "test-execution", requirement: "optional", resolution: "missing",
                detail: "No project tests will run. The delivery assessment can use supplied observations, while test quality remains unverified." });
        }
        if has_graph
            || focus == Focus::Architecture
            || (focus == Focus::Standard && inventory.typescript)
        {
            let (resolution, detail) = if has_graph {
                (
                    "alternative",
                    "Use the supplied saved graph and corroborate reported imports with committed source.",
                )
            } else if detected(repo) {
                (
                    "detected",
                    "A compatible JavaScript or TypeScript dependency graph can establish cross-module edges and cycles. Found a dependency-cruiser executable. It needs verification and execution approval. Graph-based coverage is unavailable without a verified graph.",
                )
            } else {
                (
                    "missing",
                    "A compatible JavaScript or TypeScript dependency graph can establish cross-module edges and cycles. Use a current graph or set up dependency-cruiser in an isolated environment. Graph-based coverage is unavailable without a verified graph.",
                )
            };
            capabilities.push(Capability {
                id: "dependency-graph",
                requirement: if focus == Focus::Architecture {
                    "required"
                } else {
                    "recommended"
                },
                resolution,
                detail,
            });
        }
        if inventory.workspace && matches!(focus, Focus::Standard | Focus::Architecture) {
            capabilities.push(Capability {
                id:"cargo-metadata", requirement:"recommended", resolution:if has_cargo {"alternative"} else {"missing"},
                detail:if has_cargo {"Saved Cargo metadata identifies workspace members and crate targets. It does not establish execution."} else {"Resolve Cargo workspace membership and crate targets. Without metadata only path candidates are known. Use a trusted Cargo metadata report. Fresh metadata would require isolated offline Cargo execution, no builds, network or installation. Time and temporary disk use unknown. Output stays in the external session. Collection remains pending until a report is supplied."}
            });
        }
        Ok(Self {
            resolution: String::new(),
            inventory,
            schema_version: 1,
            repository: repo.id(),
            revision,
            focus,
            saved_testing_evidence: evidence,
            capabilities,
        })
    }

    pub fn setup(&self, choice: Option<Choice>, selection: Option<&str>) -> Result<Setup<'_>> {
        let offered: Vec<_> = self
            .capabilities
            .iter()
            .filter(|item| {
                matches!(item.id, "dependency-graph" | "cargo-metadata")
                    && matches!(item.resolution, "missing" | "detected")
            })
            .map(|item| item.id)
            .collect();
        let mut approved = BTreeSet::new();
        if choice == Some(Choice::Select) {
            let selected = selection.unwrap_or("").split(',').map(str::trim);
            for name in selected {
                let Some(&name) = offered.iter().find(|item| **item == name) else {
                    bail!(
                        "--select must name capabilities offered by preflight and requires --setup select."
                    );
                };
                approved.insert(name);
            }
        } else if selection.is_some() {
            bail!(
                "--select must name capabilities offered by preflight and requires --setup select."
            );
        }
        if offered.is_empty() && choice.is_some() {
            bail!("Preflight has no material setup choices for this scope.");
        }
        if choice == Some(Choice::Approve) {
            approved.extend(&offered);
        }
        let declined = if matches!(choice, Some(Choice::Decline | Choice::Select)) {
            offered
                .iter()
                .copied()
                .filter(|item| !approved.contains(item))
                .collect()
        } else {
            Vec::new()
        };
        let choice = match choice {
            Some(Choice::Approve) => "approve",
            Some(Choice::Select) => "select",
            Some(Choice::Decline) => "decline",
            Some(Choice::Pause) => "pause",
            None if offered.is_empty() => "not-needed",
            None => "awaiting-choice",
        };
        Ok(Setup {
            schema_version: 1,
            repository: &self.repository,
            revision: self.revision,
            focus: self.focus,
            offered,
            choice,
            approved,
            declined,
        })
    }

    pub fn report(&self, setup: &Setup, host: bool) -> String {
        use std::fmt::Write;
        let focus = self.focus.to_possible_value().expect("known focus");
        let mut out = format!(
            "# ManyEyes readiness and coverage\n\nReadiness for {} audit at {}\n",
            focus.get_name(),
            self.revision
        );
        out.push_str(&self.inventory.plan(self.focus));
        if !self.resolution.is_empty() {
            let _ = writeln!(out, "{}", self.resolution);
        }
        if self.focus.testing() && self.inventory.root_npm {
            let message = match self.saved_testing_evidence {
                "stale" => "Saved testing evidence is from a different committed revision.",
                "incompatible" => {
                    "Saved testing evidence does not match the format or scope of this assessment."
                }
                "unverified" => {
                    "Saved testing evidence could not be verified against the configured criterion and Git observation."
                }
                "reused" => "Saved testing evidence matches the revision, scope and criterion.",
                _ => "No saved testing evidence supplied or found.",
            };
            let _ = writeln!(out, "{message}");
        }
        for item in &self.capabilities {
            let _ = writeln!(
                out,
                "- {} ({}, {}). {}",
                item.id, item.requirement, item.resolution, item.detail
            );
        }
        if !setup.offered.is_empty() {
            if setup.offered.contains(&"dependency-graph") {
                out.push_str("\n## Dependency graph setup\n\nThe private session cache stores dependency-cruiser 18.9.1. npm receives pinned package requests and connection metadata. Analysis stays local. No license fee. Time and disk requirements unknown. Installation, network, analyzer execution and source analysis require separate grants.\n");
            }
            if host && setup.waiting() {
                out.push_str(
                    "Use the foreground grant prompt below. No setup runs before consent.\n",
                );
                return out;
            }
            if setup.waiting() {
                let _ = writeln!(
                    out,
                    "\nChoose one action for all listed gaps: approve all (--setup approve), select by ID (--setup select --select {}), decline others (--setup decline), or pause (--setup pause). No setup runs before consent.",
                    setup.offered[0]
                );
            } else {
                let _ = writeln!(
                    out,
                    "Approved: {:?}. Declined: {:?}.",
                    setup.approved, setup.declined
                );
            }
            let message = match setup.choice {
                "approve" => {
                    "Approved capabilities are pending verification. Approval does not establish coverage."
                }
                "select" => {
                    "Selected capabilities are pending verification. Other offered checks are excluded."
                }
                "decline" => {
                    "Setup declined. Checks requiring the declined capabilities are excluded and architectural coverage is reduced."
                }
                "pause" => "Paused before assessment. No approval or refusal has been inferred.",
                _ => "Waiting for your choice before assessment.",
            };
            let _ = writeln!(out, "{message}");
            if self.focus == Focus::Architecture && setup.graph_offered() {
                out.push_str("Graph checks remain unavailable. After a decision the built-in source sample can show direct imports only.\n");
            }
        }
        out
    }
}
