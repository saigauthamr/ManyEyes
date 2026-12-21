use crate::{
    checks::Assessment,
    readiness::{Choice, Focus, read_json},
    repo::{Repo, hash},
};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub path: PathBuf,
    pub fingerprint: String,
}

impl Input {
    pub fn capture(path: PathBuf, limit: usize) -> Result<Self> {
        let value = read_json(&path, limit)?;
        Ok(Self {
            path,
            fingerprint: hash(&serde_json::to_vec(&value)?),
        })
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub guidance: Vec<crate::policy::Document>,
    #[serde(default)]
    pub skip_root_npm: bool,
    pub focus: Focus,
    pub graph: Option<Input>,
    #[serde(default)]
    pub cargo: Option<Input>,
    #[serde(default)]
    pub discovery: Vec<String>,
    pub delivery: Option<Input>,
    pub reuse: Option<PathBuf>,
    pub setup: Option<Choice>,
    pub select: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Activity {
    Maintainability,
    Architecture,
    Delivery,
    Declaration,
}

impl Activity {
    fn artifacts(self) -> (&'static str, &'static str) {
        match self {
            Self::Maintainability => ("maintainability.json", "maintainability.md"),
            Self::Architecture => ("architecture.json", "architecture.md"),
            Self::Delivery => ("delivery.json", "delivery.md"),
            Self::Declaration => ("assessment.json", "report.md"),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
enum Status {
    Pending,
    Complete { json: String, markdown: String },
    Failed,
}

#[derive(Serialize, Deserialize)]
struct Progress {
    activity: Activity,
    #[serde(flatten)]
    status: Status,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    schema_version: u32,
    repository: String,
    revision: String,
    pub settings: Settings,
    progress: Vec<Progress>,
}

pub fn replace(path: &Path, bytes: impl AsRef<[u8]>) -> Result<()> {
    let parent = path.parent().context("Missing artifact directory")?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(bytes.as_ref())?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    Ok(())
}

impl Session {
    pub fn new(repo: &Repo, revision: &str, settings: Settings) -> Self {
        let activities = [
            (
                matches!(settings.focus, Focus::Standard | Focus::Maintainability),
                Activity::Maintainability,
            ),
            (settings.graph.is_some(), Activity::Architecture),
            (
                settings.focus.testing() && !settings.skip_root_npm,
                Activity::Declaration,
            ),
            (
                settings.focus.testing() && !settings.skip_root_npm,
                Activity::Delivery,
            ),
        ];
        let progress = activities
            .into_iter()
            .filter(|(enabled, _)| *enabled)
            .map(|(_, activity)| Progress {
                activity,
                status: Status::Pending,
            })
            .collect();
        Self {
            schema_version: 1,
            repository: repo.id(),
            revision: revision.into(),
            settings,
            progress,
        }
    }

    pub fn resume(repo: &Repo, revision: &str, directory: &Path) -> Result<Self> {
        let source = directory.join("session.json");
        if source.is_symlink() {
            bail!("Expected a regular local checkpoint.");
        }
        let value = read_json(&source, 64 * 1024)?;
        let session: Self = serde_json::from_value(value).context("Invalid audit checkpoint.")?;
        if session.schema_version != 1 || session.repository != repo.id() {
            bail!("Checkpoint does not belong to this worktree.");
        }
        if session.revision != revision {
            bail!(
                "The committed revision changed. The checkpoint and setup decisions are stale. Start a new audit."
            );
        }
        let expected = Self::new(repo, revision, session.settings.clone());
        if !session
            .progress
            .iter()
            .map(|p| p.activity)
            .eq(expected.progress.iter().map(|p| p.activity))
        {
            bail!("Checkpoint has an inconsistent activity list. Start a new audit.");
        }
        Ok(session)
    }

    pub fn save(&self, directory: &Path) -> Result<()> {
        let mut bytes = serde_json::to_vec_pretty(self)?;
        bytes.push(b'\n');
        replace(&directory.join("session.json"), bytes)
    }

    pub fn has_work(&self) -> bool {
        self.progress
            .iter()
            .any(|p| !matches!(p.status, Status::Complete { .. }))
    }

    pub fn completed(&self, activity: Activity) -> bool {
        self.progress.iter().any(|progress| {
            progress.activity == activity && matches!(progress.status, Status::Complete { .. })
        })
    }

    pub fn describe(&self) {
        for progress in &self.progress {
            let state = match progress.status {
                Status::Pending => "pending",
                Status::Complete { .. } => "complete",
                Status::Failed => "failed",
            };
            println!("{:?} · {state}", progress.activity);
        }
        println!(
            "The activity budget counts new assessment checks. Model tokens and host usage are not metered."
        );
    }

    pub fn verify_artifacts(&self, directory: &Path) -> Result<()> {
        for progress in &self.progress {
            if let Status::Complete { json, markdown } = &progress.status {
                let names = progress.activity.artifacts();
                for (name, expected) in [(names.0, json), (names.1, markdown)] {
                    let path = directory.join(name);
                    let valid = !path.is_symlink()
                        && fs::metadata(&path)
                            .is_ok_and(|m| m.is_file() && m.len() <= 16 * 1024 * 1024)
                        && fs::read(&path).is_ok_and(|contents| hash(&contents) == *expected);
                    if !valid {
                        bail!(
                            "Completed artifact {name} changed or is missing. Start a new audit."
                        );
                    }
                }
            }
        }
        Ok(())
    }

    pub fn run(
        &mut self,
        directory: &Path,
        budget: usize,
        mut assess: impl FnMut(Activity) -> Result<Assessment>,
    ) -> Result<()> {
        let mut remaining = budget;
        for index in 0..self.progress.len() {
            let progress = &mut self.progress[index];
            if matches!(progress.status, Status::Complete { .. }) {
                println!("Reused completed {:?} activity.", progress.activity);
                continue;
            }
            if remaining == 0 {
                println!("Paused at the activity budget.");
                break;
            }
            remaining -= 1;
            let activity = progress.activity;
            let result = assess(activity).and_then(|result| {
                let (json_name, markdown_name) = activity.artifacts();
                if json_name != format!("{}.json", result.stem)
                    || markdown_name != result.report_name
                {
                    bail!("Activity produced an unexpected artifact.");
                }
                let mut bytes = serde_json::to_vec_pretty(&result.data)?;
                bytes.push(b'\n');
                replace(&directory.join(json_name), &bytes)?;
                replace(&directory.join(markdown_name), &result.report)?;
                println!("{}", result.report);
                Ok(Status::Complete {
                    json: hash(&bytes),
                    markdown: hash(result.report.as_bytes()),
                })
            });
            match result {
                Ok(status) => {
                    self.progress[index].status = status;
                    self.save(directory)?;
                }
                Err(error) => {
                    self.progress[index].status = Status::Failed;
                    self.save(directory)?;
                    return Err(error.context(format!(
                        "Assessment paused after a failed activity. Resume from {}",
                        directory.display()
                    )));
                }
            }
        }
        Ok(())
    }
}
