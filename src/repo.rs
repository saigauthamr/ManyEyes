use crate::process::run;
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

pub const LIMIT: usize = 1024 * 1024;
pub struct Repo(pub PathBuf);

impl Repo {
    pub fn open(path: &Path) -> Result<Self> {
        let enter = || -> Result<Self> {
            let location = Self(path.canonicalize()?);
            let root = location.git(&["rev-parse", "--show-toplevel"])?;
            Ok(Self(
                Path::new(root.trim_end_matches(['\r', '\n'])).canonicalize()?,
            ))
        };
        enter().context(
            "Choose a locally readable Git worktree. ManyEyes cannot inspect this path safely.",
        )
    }

    pub(crate) fn git(&self, args: &[&str]) -> Result<String> {
        let mut cmd = Command::new("git");
        cmd.arg("--no-pager").arg("-C").arg(&self.0).args(args);
        for (key, _) in env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                cmd.env_remove(key);
            }
        }
        for (key, value) in [
            ("GIT_CONFIG_NOSYSTEM", "1"),
            (
                "GIT_CONFIG_GLOBAL",
                if cfg!(windows) { "NUL" } else { "/dev/null" },
            ),
            ("GIT_NO_LAZY_FETCH", "1"),
            ("GIT_NO_REPLACE_OBJECTS", "1"),
            ("GIT_OPTIONAL_LOCKS", "0"),
            ("GIT_TERMINAL_PROMPT", "0"),
        ] {
            cmd.env(key, value);
        }
        let output = run(&mut cmd, 10, LIMIT)?;
        if !output.status.success() {
            bail!("Could not read committed Git metadata.");
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    pub fn head(&self) -> Result<String> {
        Ok(self
            .git(&["rev-parse", "--verify", "HEAD^{commit}"])?
            .trim()
            .into())
    }

    pub fn id(&self) -> String {
        hash(self.0.to_string_lossy().as_bytes())
    }

    pub fn regular_file(&self, revision: &str, path: &str) -> Result<bool> {
        if !is_revision(revision) || !local_path(path) {
            bail!("Invalid commit ID or evidence path.");
        }
        let entry = self.git(&["--literal-pathspecs", "ls-tree", "-z", revision, "--", path])?;
        Ok(entry.split_once('\t').is_some_and(|(header, name)| {
            (header.starts_with("100644 blob ") || header.starts_with("100755 blob "))
                && name.strip_suffix('\0') == Some(path)
        }))
    }

    pub fn blob(&self, revision: &str, path: &str) -> Result<Option<String>> {
        if !self.regular_file(revision, path)? {
            return Ok(None);
        }
        self.git(&["cat-file", "blob", &format!("{revision}:{path}")])
            .map(Some)
    }

    pub fn workflows(&self, revision: &str) -> Result<Vec<String>> {
        if !is_revision(revision) {
            bail!("Invalid commit ID.");
        }
        let files = self.git(&[
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            revision,
            "--",
            ".github/workflows/",
        ])?;
        Ok(files
            .split('\0')
            .filter(|path| {
                local_path(path)
                    && path.strip_prefix(".github/workflows/").is_some_and(|file| {
                        !file.contains('/') && (file.ends_with(".yml") || file.ends_with(".yaml"))
                    })
            })
            .map(str::to_owned)
            .collect())
    }
}

pub fn is_revision(value: &str) -> bool {
    matches!(value.len(), 40 | 64)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub fn local_path(value: &str) -> bool {
    value.split('/').all(|part| {
        !part.is_empty()
            && !matches!(part, "." | "..")
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_@.-".contains(&byte))
    })
}

pub fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
