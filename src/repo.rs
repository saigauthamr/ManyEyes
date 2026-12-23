use crate::process::{check, run};
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::{
    env,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

pub const LIMIT: usize = 1024 * 1024;
/// Room for a listing of several hundred thousand files.
const TREE: usize = 64 * LIMIT;
pub struct Repo(pub PathBuf);

/// One committed path. The size is the committed byte count.
pub struct Entry {
    pub path: String,
    pub size: usize,
    pub regular: bool,
    object: String,
}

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

    fn command(&self, args: &[&str]) -> Command {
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
        cmd
    }

    pub(crate) fn git(&self, args: &[&str]) -> Result<String> {
        self.read(args, LIMIT)
    }

    fn read(&self, args: &[&str], limit: usize) -> Result<String> {
        let output = run(&mut self.command(args), 10, limit)?;
        if !output.status.success() {
            bail!("Could not read committed Git metadata.");
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    /// List every committed path at a revision.
    pub fn tree(&self, revision: &str) -> Result<Vec<Entry>> {
        if !is_revision(revision) {
            bail!("Invalid commit ID.");
        }
        Ok(self
            .read(&["ls-tree", "-rlz", revision], TREE)?
            .split_terminator('\0')
            .filter_map(|entry| {
                let (header, path) = entry.split_once('\t')?;
                let mut fields = header.split_whitespace();
                let regular = fields.next()?.starts_with("100");
                let object = fields.nth(1)?.to_owned();
                let size = fields
                    .next()
                    .and_then(|size| size.parse().ok())
                    .unwrap_or(0);
                Some(Entry {
                    path: path.into(),
                    size,
                    regular,
                    object,
                })
            })
            .collect())
    }

    /// Read many committed files through one Git process, in the given order.
    /// A body is None when the object is missing or is not UTF-8 text.
    pub fn bodies(
        &self,
        entries: &[&Entry],
        mut each: impl FnMut(&Entry, Option<String>) -> Result<()>,
    ) -> Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut child = self
            .command(&["cat-file", "--batch", "--buffer"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("Could not start Git")?;
        let mut input = child.stdin.take().context("Missing Git input")?;
        let output = child.stdout.take().context("Missing Git output")?;
        let ids: String = entries.iter().map(|e| format!("{}\n", e.object)).collect();
        thread::spawn(move || input.write_all(ids.as_bytes()));
        let count = entries.len();
        let (send, receive) = mpsc::sync_channel(64);
        thread::spawn(move || {
            let mut output = BufReader::new(output);
            for _ in 0..count {
                let body = object(&mut output);
                let failed = body.is_err();
                if send.send(body).is_err() || failed {
                    break;
                }
            }
        });
        let mut consume = || -> Result<()> {
            for entry in entries {
                let body = loop {
                    check()?;
                    match receive.recv_timeout(Duration::from_millis(100)) {
                        Ok(body) => break body?,
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(_) => bail!("Could not read committed files."),
                    }
                };
                each(entry, body.and_then(|bytes| String::from_utf8(bytes).ok()))?;
            }
            Ok(())
        };
        let result = consume();
        let _ = child.kill();
        let _ = child.wait();
        result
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

fn object(output: &mut impl BufRead) -> Result<Option<Vec<u8>>> {
    let mut header = String::new();
    output.read_line(&mut header)?;
    let mut fields = header.split_whitespace();
    let (Some(_), Some(kind)) = (fields.next(), fields.next()) else {
        bail!("Could not read committed files.");
    };
    let Some(size) = fields.next().and_then(|size| size.parse::<usize>().ok()) else {
        return Ok(None);
    };
    let mut body = vec![0; size];
    output.read_exact(&mut body)?;
    output.read_exact(&mut [0])?;
    Ok((kind == "blob").then_some(body))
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
