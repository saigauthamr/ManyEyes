use crate::{
    checks::{self, Assessment},
    readiness::read_json,
    repo::{LIMIT, Repo, hash},
    session::replace,
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub struct Store {
    root: PathBuf,
    identity: Value,
}

impl Store {
    pub fn report(&self, kind: &str) -> PathBuf {
        self.root.join(format!(
            ".manyeyes-{}-{kind}.json",
            self.identity["repository"].as_str().unwrap()
        ))
    }

    pub fn discover(&self, kind: &str) -> Result<Option<Value>> {
        let path = self.report(kind);
        if !path.try_exists()? {
            return Ok(None);
        }
        anyhow::ensure!(!path.is_symlink(), "Report link excluded");
        let data = read_json(&path, 4 * LIMIT)?;
        for key in ["repository", "revision"] {
            anyhow::ensure!(data[key] == self.identity[key], "Saved {key} differs");
        }
        verify_report(kind, &data)?;
        Ok(Some(data))
    }
    pub fn open(output: &Path, repo: &Repo, revision: &str) -> Option<Self> {
        let root = output.parent()?;
        if root != std::env::temp_dir().canonicalize().ok()? {
            return None;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let owner = root.metadata().ok()?;
            let probe = tempfile::tempfile_in(root).ok()?;
            if owner.uid() != probe.metadata().ok()?.uid() || owner.mode() & 0o077 != 0 {
                return None;
            }
            Some(Self {
                root: root.into(),
                identity: json!({"repository":repo.id(),"revision":revision,
                "scope":checks::TESTING_SCOPE,"configuration":hash(b"package.json#/scripts/test:non-empty-string:v1"),
                "producer":format!("manyeyes/{}:{}",env!("CARGO_PKG_VERSION"),hash(include_bytes!("checks.rs"))),
                "criterion":checks::TESTING,"coverage":"root declaration only"}),
            })
        }
        #[cfg(not(unix))]
        None
    }

    fn index(&self) -> PathBuf {
        self.root.join(format!(
            ".manyeyes-{}-testing.json",
            self.identity["repository"].as_str().unwrap()
        ))
    }

    pub fn save(&self, output: &Path) -> Result<()> {
        let mut record = self.identity.clone();
        record["directory"] = json!(
            output
                .file_name()
                .and_then(|n| n.to_str())
                .context("Missing report directory")?
        );
        for file in ["assessment.json", "report.md"] {
            record[file] = json!(hash(&std::fs::read(output.join(file))?));
        }
        replace(&self.index(), serde_json::to_vec_pretty(&record)?)
    }

    pub fn find(&self, explicit: Option<&Path>) -> Result<Option<Assessment>> {
        let index = self.index();
        if !index.try_exists()? {
            return Ok(None);
        }
        let record = read_json(&index, 8192).context("Unreadable session index")?;
        let name = record["directory"]
            .as_str()
            .filter(|s| {
                s.starts_with("manyeyes-")
                    && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            })
            .context("Invalid session locator")?;
        let dir = self.root.join(name);
        if explicit.is_some_and(|p| p != dir.join("assessment.json")) {
            return Ok(None);
        }
        for field in [
            "repository",
            "revision",
            "scope",
            "configuration",
            "producer",
            "criterion",
            "coverage",
        ] {
            anyhow::ensure!(
                record[field] == self.identity[field],
                "Saved {field} differs"
            );
        }
        anyhow::ensure!(!dir.is_symlink(), "Invalid session directory");
        let read = |file: &str| -> Result<Vec<u8>> {
            let path = dir.join(file);
            let meta = path.symlink_metadata()?;
            anyhow::ensure!(
                meta.is_file() && meta.len() <= LIMIT as u64,
                "Invalid evidence file"
            );
            let bytes = std::fs::read(path)?;
            anyhow::ensure!(record[file] == hash(&bytes), "Saved {file} changed");
            Ok(bytes)
        };
        let data = serde_json::from_slice(&read("assessment.json")?)?;
        let report = String::from_utf8(read("report.md")?)?;
        Ok(Some(Assessment {
            stem: "assessment",
            report_name: "report.md",
            data,
            report,
        }))
    }
}

pub fn verify_report(kind: &str, data: &Value) -> Result<()> {
    let (producer, config, field) = match kind {
        "graph" => ("dependency-cruiser", "--no-config", "graph"),
        "cargo" => (
            "cargo",
            "metadata --offline --no-deps --format-version 1",
            "metadata",
        ),
        _ => anyhow::bail!("Unknown evidence capability"),
    };
    anyhow::ensure!(
        data["schemaVersion"] == 1 && data["scope"] == "committed workspace",
        "Saved scope or schema differs"
    );
    anyhow::ensure!(
        data["configuration"] == config,
        "Saved configuration differs"
    );
    anyhow::ensure!(
        data["analyzer"] == producer
            && data["version"]
                .as_str()
                .is_some_and(|v| if kind == "graph" {
                    v == crate::tool::VERSION
                } else {
                    v.starts_with("1.")
                        && v.split('.').count() == 3
                        && v.split('.').all(|part| part.parse::<u32>().is_ok())
                }),
        "Saved producer or version differs"
    );
    anyhow::ensure!(
        data["coverage"] == "complete",
        "Partial evidence cannot resolve this gap"
    );
    anyhow::ensure!(
        data["digest"] == hash(&serde_json::to_vec(&data[field])?),
        "Report payload changed"
    );
    if kind == "graph" {
        if data.get("recipe").is_some() {
            anyhow::ensure!(
                data["recipe"] == crate::tool::recipe(),
                "Analyzer recipe changed"
            );
        }
        anyhow::ensure!(
            data[field]["modules"]
                .as_array()
                .is_some_and(|m| !m.is_empty()),
            "Missing graph modules"
        );
    } else {
        let members = data[field]["workspace_members"]
            .as_array()
            .filter(|m| !m.is_empty())
            .context("Missing workspace members")?;
        let packages = data[field]["packages"]
            .as_array()
            .context("Missing packages")?;
        anyhow::ensure!(
            members.iter().all(|id| id.is_string()
                && packages
                    .iter()
                    .any(|p| p["id"] == *id
                        && p["targets"].as_array().is_some_and(|t| !t.is_empty()))),
            "Incomplete Cargo target metadata"
        );
    }
    Ok(())
}
