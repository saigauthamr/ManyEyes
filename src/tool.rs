use crate::{
    process::run,
    readiness::read_json,
    repo::{LIMIT, Repo, hash},
};
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const MANIFEST: &[u8] = include_bytes!("../tooling/dependency-cruiser/package.json");
const LOCK: &[u8] = include_bytes!("../tooling/dependency-cruiser/lock.json");
pub const VERSION: &str = "18.9.1";

pub fn recipe() -> String {
    hash(LOCK)
}

fn sanitized(cmd: &mut Command) {
    for (key, _) in env::vars_os() {
        let lower = key.to_string_lossy().to_ascii_lowercase();
        if lower.starts_with("npm_config_")
            || matches!(
                lower.as_str(),
                "node_options" | "node_path" | "npm_token" | "node_auth_token"
            )
        {
            cmd.env_remove(key);
        }
    }
}

fn verify(install: &Path, base: &Path, isolated: bool) -> Result<()> {
    let check = || -> Result<()> {
        let probe = tempfile::Builder::new()
            .prefix(".probe-")
            .tempdir_in(base)?;
        let crate_dir = install.join("node_modules/dependency-cruiser");
        let executable = crate_dir
            .join("bin/dependency-cruiser.mjs")
            .canonicalize()?;
        if !executable.starts_with(install) {
            bail!("Analyzer executable is outside its cache.");
        }
        let manifest = read_json(&crate_dir.join("package.json"), LIMIT)?;
        if manifest["version"] != VERSION {
            bail!("Analyzer version mismatch.");
        }
        fs::write(
            probe.path().join("entry.ts"),
            "import { n } from './leaf';\nexport const total: number = n;\n",
        )?;
        fs::write(
            probe.path().join("leaf.ts"),
            "export const n: number = 1;\n",
        )?;
        let mut node = if isolated {
            crate::host::isolated(install, probe.path())?
        } else {
            let mut cmd = Command::new("node");
            sanitized(&mut cmd);
            cmd.current_dir(probe.path()).arg(executable).args([
                "--no-config",
                "--output-type",
                "json",
            ]);
            cmd
        };
        let output = run(node.arg("entry.ts"), 20, 4 * LIMIT)?;
        if !output.status.success() {
            bail!("Analyzer probe could not run.");
        }
        let graph: Value = serde_json::from_slice(&output.stdout)?;
        let found = graph["modules"].as_array().is_some_and(|modules| {
            modules.iter().any(|module| {
                module["source"] == "entry.ts"
                    && module["dependencies"]
                        .as_array()
                        .is_some_and(|edges| edges.iter().any(|edge| edge["resolved"] == "leaf.ts"))
            })
        });
        if !found {
            bail!("Analyzer did not resolve the known dependency.");
        }
        Ok(())
    };
    check().context("Analyzer verification failed. Choose another cache, use verified equivalent evidence, exclude the check, or pause.")
}

pub fn install(
    repo: &Repo,
    plan: &Path,
    base: &Path,
    network: bool,
    execution: bool,
    isolated: bool,
) -> Result<(PathBuf, bool)> {
    let source = plan.canonicalize()?;
    if source.starts_with(&repo.0) {
        bail!("Use a ManyEyes setup plan stored outside the repository.");
    }
    let plan = read_json(&source, 64 * 1024)?;
    let approved = plan["approved"]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item == "dependency-graph"));
    if plan["schemaVersion"] != 1
        || plan["repository"] != repo.id()
        || plan["revision"] != repo.head()?
        || !matches!(plan["choice"].as_str(), Some("approve" | "select"))
        || !approved
    {
        bail!(
            "Analyzer setup requires an approved dependency graph plan for this worktree and revision."
        );
    }
    if !execution {
        bail!("Analyzer setup requires --allow-execution for the isolated verification probe.");
    }
    let base = base.canonicalize()?;
    if base.starts_with(&repo.0) {
        bail!("Choose a tool directory outside the target worktree.");
    }
    let key = hash(LOCK);
    let destination = base.join(format!("dependency-cruiser-{VERSION}-{}", &key[..16]));
    if destination.starts_with(&repo.0) {
        bail!("Analyzer cache cannot be the target worktree.");
    }
    if destination.symlink_metadata().is_ok() {
        if destination.canonicalize()? != destination {
            bail!("Use a regular analyzer cache directory.");
        }
        verify(&destination, &base, isolated)?;
        return Ok((destination, true));
    }
    if !network {
        bail!(
            "No verified install was found. Grant --allow-network to fetch packages, choose equivalent evidence, exclude, or pause."
        );
    }
    let staging = tempfile::Builder::new()
        .prefix(".install-")
        .tempdir_in(&base)?;
    let path = staging.path();
    fs::write(path.join("package.json"), MANIFEST)?;
    fs::write(path.join("package-lock.json"), LOCK)?;
    fs::write(path.join("user.npmrc"), "")?;
    fs::write(path.join("global.npmrc"), "")?;
    let cache = path.join("cache");
    let mut npm = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
    sanitized(&mut npm);
    let installed = run(
        npm.current_dir(path)
            .args([
                "ci",
                "--ignore-scripts",
                "--no-audit",
                "--no-fund",
                "--engine-strict",
                "--registry=https://registry.npmjs.org",
                "--userconfig",
            ])
            .arg(path.join("user.npmrc"))
            .arg("--globalconfig")
            .arg(path.join("global.npmrc"))
            .arg("--cache")
            .arg(&cache),
        120,
        LIMIT,
    );
    match installed {
        Ok(output) if output.status.success() => {}
        Ok(output) if String::from_utf8_lossy(&output.stderr).contains("EINTEGRITY") => bail!(
            "Package integrity check failed. Retry setup with approval, choose equivalent evidence, exclude, or pause."
        ),
        _ => {
            crate::process::check()?;
            bail!(
                "Pinned package installation failed. Retry setup with approval, choose equivalent evidence, exclude, or pause."
            )
        }
    }
    verify(path, &base, isolated)?;
    if cache.exists() {
        fs::remove_dir_all(cache)?;
    }
    fs::rename(path, &destination)?;
    Ok((destination, false))
}
