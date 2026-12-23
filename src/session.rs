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
    #[serde(default)]
    pub specialists: Vec<SpecialistStage>,
    /// Families closed without a stage, with the reviewer's reason.
    #[serde(default)]
    pub omitted: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub perspective: Option<String>,
    #[serde(default)]
    pub record: Option<String>,
    #[serde(default)]
    pub synthesis: Option<String>,
    #[serde(default)]
    samples: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    runtime: String,
    schema_version: u32,
    repository: String,
    revision: String,
    pub settings: Settings,
    progress: Vec<Progress>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialistStage {
    pub family: String,
    pub metadata: serde_json::Value,
    pub digest: String,
}

pub fn replace(path: &Path, bytes: impl AsRef<[u8]>) -> Result<()> {
    let parent = path.parent().context("Missing artifact directory")?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(bytes.as_ref())?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    Ok(())
}

/// Distinct source requests a standard audit may spend across its four specialists.
pub const STANDARD_REQUESTS: usize = 12;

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
            synthesis: None,
            omitted: Default::default(),
            specialists: Vec::new(),
            perspective: None,
            record: None,
            samples: Default::default(),
            runtime: format!(
                "manyeyes {} / committed only / dirty state unknown / {}",
                env!("CARGO_PKG_VERSION"),
                hash(
                    concat!(
                        include_str!("checks.rs"),
                        include_str!("source.rs"),
                        include_str!("retrieval.rs"),
                        include_str!("behavior.rs"),
                        include_str!("components.rs"),
                        include_str!("quality.rs"),
                        include_str!("policy.rs"),
                        include_str!("report.rs"),
                        include_str!("../knowledge/catalog.json"),
                        include_str!("../plugin/skills/audit/SKILL.md")
                    )
                    .as_bytes()
                )
            ),
            schema_version: 2,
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
        let mut value = read_json(&source, 64 * 1024)
            .context("Unreadable checkpoint. Start a new audit and preserve this directory.")?;
        let digest = value.as_object_mut().and_then(|obj| obj.remove("digest"));
        if digest != Some(serde_json::json!(hash(&serde_json::to_vec(&value)?))) {
            bail!(
                "Checkpoint integrity unavailable or changed. Start a new audit. Existing reports are preserved."
            );
        }
        let session: Self = serde_json::from_value(value).context("Invalid audit checkpoint.")?;
        if session.schema_version != 2 || session.repository != repo.id() {
            bail!("Checkpoint does not belong to this worktree.");
        }
        if session.revision != revision {
            bail!(
                "The committed revision changed. The checkpoint and setup decisions are stale. Start a new audit."
            );
        }
        let expected = Self::new(repo, revision, session.settings.clone());
        if session.runtime != expected.runtime {
            bail!(
                "Investigation procedure changed. Start a new audit. Previous results remain available."
            );
        }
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
        let mut data = serde_json::to_value(self)?;
        data["digest"] = serde_json::json!(hash(&serde_json::to_vec(&data)?));
        let mut bytes = serde_json::to_vec_pretty(&data)?;
        bytes.push(b'\n');
        replace(&directory.join("session.json"), bytes)
    }

    pub fn has_work(&self) -> bool {
        self.samples.len() < self.plan().len()
            || self
                .progress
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
        self.stage_claims(directory)?;
        if let Some(digest) = &self.perspective {
            let path = directory.join("perspective.md");
            if path.is_symlink()
                || !path
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024)
                || hash(&fs::read(path)?) != *digest
            {
                bail!("Independent perspective changed. Start a fresh audit.")
            }
        }
        if let Some(digest) = &self.record {
            let path = directory.join("judgments.json");
            if path.is_symlink()
                || hash(&serde_json::to_vec(&read_json(&path, 1024 * 1024)?)?) != *digest
            {
                bail!("Investigator judgments changed. Start a fresh audit.")
            }
        }
        if let Some(digest) = &self.synthesis {
            let path = directory.join("synthesis.md");
            if path.is_symlink()
                || !path
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024)
                || hash(&fs::read(path)?) != *digest
            {
                bail!("Saved synthesis changed. Start a fresh audit. Prior reports are preserved.");
            }
        }
        for (name, expected) in &self.samples {
            let path = directory.join(name);
            if !self.plan().contains(&name.as_str())
                || path.is_symlink()
                || !path
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024)
                || hash(&fs::read(&path)?) != *expected
            {
                bail!(
                    "Investigation evidence changed. Start a new audit. Prior reports are preserved."
                );
            }
        }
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

    /// Specialist families of a standard audit without a recorded contribution.
    pub fn unstaged(&self) -> Vec<&'static str> {
        if self.settings.focus != Focus::Standard {
            return Vec::new();
        }
        [
            Focus::Architecture,
            Focus::Maintainability,
            Focus::Testing,
            Focus::Delivery,
        ]
        .into_iter()
        .filter_map(Focus::family)
        .filter(|family| !self.specialists.iter().any(|stage| stage.family == *family))
        .collect()
    }

    /// Requests this audit may spend. A saved preliminary perspective used some already.
    fn allowance(&self) -> usize {
        STANDARD_REQUESTS + if self.perspective.is_some() { 6 } else { 0 }
    }

    /// Say what is left, so an unfinished audit is not reported as a result.
    pub fn open_notice(&self, requests: usize) -> String {
        let allowance = self.allowance();
        let left = allowance.saturating_sub(requests);
        let unstaged = self.unstaged();
        let next = if unstaged.is_empty() {
            "Every specialist stage is saved. Finish once with --record '[]'.".into()
        } else {
            format!(
                "Specialist stages remaining: {}. For each, load --guide <family>, investigate, then save it with --record '<JSON array>' --stage <family>. Afterwards finish once with --record '[]'.",
                unstaged.join(", ")
            )
        };
        format!(
            "This audit is still open. {left} of {allowance} source requests remain. {next} Do not answer the user yet. A preliminary second look skips saving and closing."
        )
    }

    /// Hold back two requests for each specialist after the current one.
    pub fn admit(&self, requests: usize, wanted: usize) -> Result<()> {
        if self.settings.focus != Focus::Standard {
            return Ok(());
        }
        let unstaged = self.unstaged();
        let limit = self.allowance() - 2 * unstaged.len().saturating_sub(1);
        if requests + wanted <= limit {
            return Ok(());
        }
        if requests < limit {
            bail!(
                "Nothing was read. This command needs {wanted} source requests and {} remain for this specialist. Send fewer together.",
                limit - requests
            );
        }
        if unstaged.len() > 1 {
            bail!(
                "Nothing was read. The remaining source requests are reserved for the specialists after this one. Save the current specialist with --stage <family>, recording open questions as unknown, then load the next. Without a stage: {}.",
                unstaged.join(", ")
            );
        }
        bail!(
            "Nothing was read. All {} source requests are spent. Record open questions as unknown and finish the audit.",
            self.allowance()
        );
    }

    /// Require a stated reason for every family without a stage before closing.
    pub fn omit(&mut self, entries: &[String], requests: usize) -> Result<()> {
        let unstaged = self.unstaged();
        let mut omitted = std::collections::BTreeMap::new();
        for entry in entries {
            let valid = entry.split_once('=').filter(|(family, reason)| {
                unstaged.contains(family) && matches!(*reason, "inapplicable" | "budget")
            });
            let Some((family, reason)) = valid else {
                bail!(
                    "Use --omit <family>=inapplicable or --omit <family>=budget for a specialist without a saved stage."
                );
            };
            if omitted.insert(family.into(), reason.into()).is_some() {
                bail!("Give one reason for each omitted specialist.");
            }
        }
        let missing: Vec<_> = unstaged
            .into_iter()
            .filter(|family| !omitted.contains_key(*family))
            .collect();
        if !missing.is_empty() {
            bail!(
                "Specialist stages remaining: {}. Nothing was closed. Load each with --guide <family> and save it with --stage <family>. To close without one, repeat this command with --omit <family>=inapplicable or --omit <family>=budget for each.",
                missing.join(", ")
            );
        }
        let allowance = self.allowance();
        let left = allowance.saturating_sub(requests);
        let early: Vec<&str> = omitted
            .iter()
            .filter(|(_, reason): &(&String, &String)| *reason == "budget")
            .map(|(family, _)| family.as_str())
            .collect();
        if left > 0 && !early.is_empty() {
            bail!(
                "Nothing was closed. {left} of {allowance} source requests remain, so the budget is not spent. Load --guide <family>, investigate and save a stage for: {}. Repeating an identical request does not count.",
                early.join(", ")
            );
        }
        self.omitted = omitted;
        Ok(())
    }

    pub fn stage_claims(&self, directory: &Path) -> Result<Vec<serde_json::Value>> {
        let mut claims = Vec::new();
        let mut families = std::collections::BTreeSet::new();
        for stage in &self.specialists {
            if !families.insert(stage.family.as_str()) {
                bail!("Duplicate specialist stage.")
            }
            let (metadata, _) = crate::knowledge::select(&stage.family)?;
            if metadata != stage.metadata {
                bail!("Specialist knowledge changed. Start a fresh audit.")
            }
            let file = directory.join(format!("specialist-{}.json", stage.family));
            if file.is_symlink() {
                bail!("Invalid specialist evidence locator.")
            }
            let data = read_json(&file, crate::repo::LIMIT)?;
            if hash(&serde_json::to_vec(&data)?) != stage.digest {
                bail!("Specialist judgments changed. Start a fresh audit.")
            }
            claims.extend(
                data.as_array()
                    .context("Invalid specialist judgment list.")?
                    .iter()
                    .cloned(),
            );
        }
        Ok(claims)
    }

    fn plan(&self) -> Vec<&'static str> {
        let mut plan = vec!["guidance.json"];
        if self.settings.focus.testing() {
            plan.push("quality.json");
        }
        if matches!(self.settings.focus, Focus::Standard | Focus::Architecture) {
            plan.push("components.json");
        }
        if matches!(
            self.settings.focus,
            Focus::Standard | Focus::Maintainability
        ) {
            plan.push("behavior.json");
        }
        plan
    }

    pub fn investigate(
        &mut self,
        repo: &Repo,
        directory: &Path,
        remaining: &mut usize,
    ) -> Result<()> {
        for name in self.plan() {
            crate::process::check()?;
            let path = directory.join(name);
            if self.samples.contains_key(name) {
                let data = read_json(&path, 4 * 1024 * 1024)?;
                let text = match name {
                    "guidance.json" => crate::policy::render(&data),
                    "quality.json" => crate::quality::render(&data),
                    "components.json" => crate::components::render(&data),
                    _ => crate::behavior::render(&data),
                };
                println!("Reused verified {name} (untrusted data).\n{text}");
                continue;
            }
            if *remaining == 0 {
                println!("Paused at the activity budget before {name}.");
                break;
            }
            *remaining -= 1;
            match name {
                "guidance.json" => crate::policy::collect(
                    repo,
                    &self.revision,
                    &self.settings.guidance,
                    directory,
                )?,
                "quality.json" => crate::quality::collect(repo, &self.revision, directory)?,
                "components.json" => crate::components::map(repo, &self.revision, directory)?,
                "behavior.json" => crate::behavior::collect(repo, &self.revision, directory)?,
                _ => bail!("Unknown investigation"),
            }
            crate::process::check()?;
            self.samples.insert(name.into(), hash(&fs::read(path)?));
            self.save(directory)?;
        }
        Ok(())
    }

    pub fn run(
        &mut self,
        directory: &Path,
        budget: usize,
        mut assess: impl FnMut(Activity) -> Result<Assessment>,
    ) -> Result<usize> {
        let mut remaining = budget;
        for index in 0..self.progress.len() {
            crate::process::check()?;
            let progress = &mut self.progress[index];
            if matches!(progress.status, Status::Complete { .. }) {
                println!("Reused completed {:?} activity.", progress.activity);
                println!(
                    "{}",
                    fs::read_to_string(directory.join(progress.activity.artifacts().1))?
                );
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
        Ok(remaining)
    }
}
