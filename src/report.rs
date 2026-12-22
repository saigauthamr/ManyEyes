use crate::{
    checks::Assessment, inventory::Inventory, readiness::Setup, repo::Repo, review,
    session::Session,
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{fmt::Write, path::Path};

pub const CRITERION: &str = "audit.decision";

/// Remind the session writing the answer what each actionable finding means.
/// Printed only, so saved reports keep their verified text.
pub fn handoff(data: &Value) -> Option<String> {
    let lines: Vec<_> = data["review"]["claims"]
        .as_array()?
        .iter()
        .filter(|row| matches!(row["status"].as_str(), Some("confirmed" | "recommendation")))
        .map(|row| {
            let field = |name: &str| review::plain(row[name].as_str().unwrap_or_default());
            format!(
                "- {} · {}. {}",
                field("status"),
                field("title"),
                field("consequence")
            )
        })
        .collect();
    (!lines.is_empty()).then(|| {
        format!(
            "Keep these consequences in the final answer. Say what goes wrong as well as what the code does. When space is short, trim readiness, scope and evidence IDs first.\n{}\n",
            lines.join("\n")
        )
    })
}

pub fn render(
    repo: &Repo,
    revision: &str,
    session: &Session,
    setup: &Setup<'_>,
    directory: &Path,
) -> Result<Assessment> {
    let checked = review::replay(repo, revision, directory, session.perspective.is_some())?;
    let rows = checked.data["claims"]
        .as_array()
        .context("Missing checked findings")?;
    let confirmed = rows
        .iter()
        .filter(|row| row["status"] == "confirmed")
        .count();
    let strengths = rows
        .iter()
        .filter(|row| row["status"] == "strength")
        .count();
    let unresolved = rows
        .iter()
        .filter(|row| {
            matches!(
                row["status"].as_str(),
                Some("unknown" | "suspected" | "disputed")
            )
        })
        .count();
    let state = match (
        rows.is_empty(),
        confirmed + strengths,
        setup.limited(),
        unresolved,
    ) {
        (true, _, _, _) => "empty",
        (_, 0, _, _) => "inconclusive",
        (_, _, true, _) => "reduced",
        (_, _, _, 1..) => "partial",
        _ => "reported",
    };
    let groups = checked.data["groups"]
        .as_array()
        .context("Missing checked groups")?;
    let mut priorities: Vec<_> = rows
        .iter()
        .filter(|row| matches!(row["status"].as_str(), Some("confirmed" | "recommendation")))
        .filter(|row| {
            !groups.iter().any(|group| {
                group["symptoms"]
                    .as_array()
                    .is_some_and(|items| items.contains(&row["id"]))
            })
        })
        .collect();
    let rank = |row: &Value| {
        groups
            .iter()
            .find(|g| g["cause"] == row["id"])
            .map(|group| &group["priority"])
            .unwrap_or(&row["priority"])
            .as_u64()
            .unwrap_or(3)
    };
    priorities.sort_by_key(|row| rank(row));

    let mut report = format!(
        "# ManyEyes decision report\n\nRevision \x60{revision}\x60 · {state}\n\n## Decisions\n\n"
    );
    if priorities.is_empty() {
        report.push_str("No supported priority action was recorded. Review the findings and their limits before acting.\n");
    }
    for row in priorities.iter().take(3) {
        writeln!(
            report,
            "- P{} · **{}**. {} {}",
            rank(row),
            review::plain(row["title"].as_str().unwrap_or_default()),
            review::plain(row["action"].as_str().unwrap_or_default()),
            review::plain(row["consequence"].as_str().unwrap_or_default())
        )?;
    }
    report.push_str("\n## Scope and coverage\n");
    report.push_str(&Inventory::discover(repo, revision)?.plan(session.settings.focus));
    writeln!(
        report,
        "\nRecorded {confirmed} confirmed findings, {strengths} strengths and {unresolved} unresolved findings. Counts describe the reviewed claims only. Unexamined behavior remains unknown."
    )?;
    if setup.limited() {
        report.push_str("Some capabilities were declined or remain pending. See [setup decisions](setup.json).\n");
    }
    for stage in &session.specialists {
        writeln!(
            report,
            "- Specialist {} · {} guide bytes. [Recorded contribution](specialist-{}.json).",
            stage.family, stage.metadata["guideBytes"], stage.family
        )?;
    }
    let unstaged = session.unstaged();
    for family in &unstaged {
        let reason = match session.omitted.get(*family).map(String::as_str) {
            Some("inapplicable") => "The reviewer marked it inapplicable.",
            _ => "The budget ran out. Treat this competency as unreviewed.",
        };
        writeln!(
            report,
            "- Specialist {family} · no recorded contribution. {reason}"
        )?;
    }
    report.push_str("\nSee [readiness](readiness.json), [guidance](guidance.json), [checked claims](challenge.json) and [judgments with quotations](judgments.json). Individual activity reports remain alongside this report.\n\n");
    report.push_str("## Checked findings\n\n");
    if let Some((_, details)) = checked.report.split_once("\n\nRevision ") {
        if let Some((_, details)) = details.split_once("\n\n") {
            report.push_str(details);
        }
    }
    report.push('\n');

    let data = json!({"schemaVersion":1,"criterion":CRITERION,"revision":revision,
            "focus":session.settings.focus,"state":state,"setup":setup,"confirmed":confirmed,
            "strengths":strengths,"unresolved":unresolved,"review":checked.data,"specialists":session.specialists,"unstaged":unstaged,"omitted":session.omitted});
    Ok(Assessment {
        stem: "audit",
        report_name: "synthesis.md",
        data,
        report,
    })
}
