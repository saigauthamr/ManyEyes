use crate::{
    checks::Assessment,
    repo::{Repo, local_path},
};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const CRITERION: &str = "review.claims";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sheet {
    schema_version: u32,
    claims: Vec<Claim>,
}

#[derive(Clone, Deserialize)]
struct Reference {
    path: String,
    line: usize,
    quote: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Claim {
    criterion: Option<String>,
    criterion_version: Option<u32>,
    challenge: Option<String>,
    consequence: Option<String>,
    id: String,
    title: String,
    status: Option<String>,
    severity: String,
    confidence: String,
    effort: String,
    action: String,
    #[serde(default)]
    evidence: Vec<Reference>,
    #[serde(default)]
    counterevidence: Vec<Reference>,
    #[serde(default)]
    depends_on: Vec<String>,
    #[serde(default)]
    dissent: Vec<String>,
    cause: Option<String>,
}

fn id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

fn prose(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 400 && !value.chars().any(char::is_control)
}

/// One committed line. Tabs are ordinary source text. Other control characters are not.
fn quotation(value: &str) -> bool {
    !value.trim().is_empty()
        && value.len() <= 400
        && !value.chars().any(|c| c.is_control() && c != '\t')
}

pub(crate) fn plain(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '&' => "&amp;".into(),
            '\\' | '`' | '*' | '[' | ']' | '_' | '!' => format!("\\{ch}"),
            other => other.to_string(),
        })
        .collect()
}

fn reference(
    repo: &Repo,
    revision: &str,
    reference: &Reference,
    cache: &mut BTreeMap<String, Option<String>>,
) -> Result<Value> {
    if !local_path(&reference.path) || reference.line == 0 {
        bail!("Evidence requires a relative path and a positive line number.");
    }
    if !quotation(&reference.quote) {
        bail!(
            "The quote for {}:{} must be one non-empty committed line of at most 400 bytes. Tabs are accepted, other control characters are not.",
            reference.path,
            reference.line
        );
    }
    if !cache.contains_key(&reference.path) {
        cache.insert(
            reference.path.clone(),
            repo.blob(revision, &reference.path)?,
        );
    }
    let matched = cache[&reference.path].as_deref().is_some_and(|text| {
        text.lines()
            .nth(reference.line - 1)
            .is_some_and(|line| line.trim() == reference.quote.trim())
    });
    Ok(json!({"path":reference.path,"line":reference.line,"matched":matched}))
}

fn priority(status: &str, severity: &str, confidence: &str) -> (u8, &'static str) {
    if status != "confirmed" {
        return (3, "Requires clarification or verification.");
    }
    if severity == "high" && confidence == "high" {
        (1, "High severity with high reviewer confidence.")
    } else if severity == "high" || (severity == "medium" && confidence == "high") {
        (2, "Material severity or confidence warrants follow-up.")
    } else {
        (
            3,
            "Lower severity or confidence can be scheduled after higher-priority findings.",
        )
    }
}

fn report_references(lines: &mut Vec<String>, label: &str, references: &[Value]) {
    for reference in references {
        lines.push(format!(
            "  - {label} `{}:{}` · {}",
            reference["path"].as_str().unwrap_or_default(),
            reference["line"],
            if reference["matched"] == true {
                "matched"
            } else {
                "no longer matches"
            }
        ));
    }
}

pub fn assess(repo: &Repo, revision: &str, input: Value) -> Result<Assessment> {
    let sheet: Sheet = serde_json::from_value(input).context("Invalid reviewer claim sheet.")?;
    if sheet.schema_version != 1 || sheet.claims.len() > 100 {
        bail!("Expected schema version 1 and at most 100 claims.");
    }
    let mut statuses: BTreeMap<&str, &str> = BTreeMap::new();
    let mut cache = BTreeMap::new();
    let mut rows = Vec::new();
    for claim in &sheet.claims {
        let requested = claim.status.as_deref().unwrap_or("unknown");
        let category = |s: &str| matches!(s, "low" | "medium" | "high");
        if !id(&claim.id)
            || statuses.contains_key(claim.id.as_str())
            || !prose(&claim.title)
            || !prose(&claim.action)
            || !category(&claim.severity)
            || !category(&claim.confidence)
            || !category(&claim.effort)
            || !matches!(
                requested,
                "confirmed" | "suspected" | "recommendation" | "unknown" | "withdrawn" | "strength"
            )
            || claim.dissent.iter().any(|s| !prose(s))
        {
            bail!("Invalid or duplicate claim {}.", plain(&claim.id));
        }
        let mut uncertain_premises = Vec::new();
        for premise in claim.depends_on.iter().chain(claim.cause.iter()) {
            let status = statuses
                .get(premise.as_str())
                .context("List premises and causes before their dependent claims.")?;
            if *status != "confirmed" && !uncertain_premises.contains(&premise) {
                uncertain_premises.push(premise);
            }
        }
        let evidence = claim
            .evidence
            .iter()
            .map(|r| reference(repo, revision, r, &mut cache))
            .collect::<Result<Vec<_>>>()?;
        let counter = claim
            .counterevidence
            .iter()
            .map(|r| reference(repo, revision, r, &mut cache))
            .collect::<Result<Vec<_>>>()?;
        let status =
            if evidence.iter().any(|r| r["matched"] == false) || !uncertain_premises.is_empty() {
                "unknown"
            } else if requested == "withdrawn" {
                "withdrawn"
            } else if counter.iter().any(|r| r["matched"] == true) || !claim.dissent.is_empty() {
                "disputed"
            } else if matches!(requested, "confirmed" | "strength") && evidence.is_empty() {
                "unknown"
            } else {
                requested
            };
        statuses.insert(&claim.id, status);
        let (rank, rationale) = priority(status, &claim.severity, &claim.confidence);
        rows.push(json!({"id":claim.id,"title":claim.title,"status":status,"requestedStatus":requested,
            "evidence":evidence,"counterevidence":counter,"dissent":claim.dissent,"uncertainPremises":uncertain_premises,
            "cause":claim.cause,"dependsOn":claim.depends_on,"challenge":claim.challenge,"consequence":claim.consequence,"severity":claim.severity,"confidence":claim.confidence,"effort":claim.effort,
            "criterion":claim.criterion,"criterionVersion":claim.criterion_version,
            "priority":rank,"rationale":rationale,"action":claim.action}));
    }
    let mut roots = BTreeMap::new();
    let mut grouped: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    let mut top_level = Vec::new();
    for row in &rows {
        if row["status"] == "confirmed"
            && let Some(cause) = row["cause"].as_str()
            && let Some(&root) = roots.get(cause)
        {
            roots.insert(row["id"].as_str().context("Missing claim ID")?, root);
            grouped.entry(root).or_default().push(row);
        } else {
            let id = row["id"].as_str().context("Missing claim ID")?;
            roots.insert(id, id);
            top_level.push(row);
        }
    }
    let rank = |row: &Value| {
        let own = row["priority"].as_u64().unwrap_or(3);
        row["id"]
            .as_str()
            .and_then(|id| grouped.get(id))
            .map(|children| {
                children.iter().fold(own, |rank, child| {
                    rank.min(child["priority"].as_u64().unwrap_or(3))
                })
            })
            .unwrap_or(own)
    };
    top_level.sort_by_key(|row| rank(row));
    let mut lines = vec!["# ManyEyes reviewed findings".into(), "".into(), format!("Revision {revision}"), "".into(),
        "Findings use supplied reviewer judgments. The CLI checks citations and premise status against this revision. A matching citation establishes the referenced text. Interpretation, severity and effort retain the reviewer’s judgment.".into(), "".into()];
    let mut groups = Vec::new();
    for row in top_level {
        let identifier = row["id"].as_str().context("Missing claim ID")?;
        let symptoms = grouped.get(identifier);
        lines.push(format!(
            "## P{} · {}",
            rank(row),
            plain(row["title"].as_str().unwrap_or_default())
        ));
        lines.push(String::new());
        describe(&mut lines, row);
        if let Some(symptoms) = symptoms {
            if rank(row) < row["priority"].as_u64().unwrap_or(3) {
                lines.push(
                    "  - Group priority reflects the highest-priority confirmed symptom.".into(),
                );
            }
            lines.push("  - Related symptoms under the same supported cause".into());
            for symptom in symptoms {
                describe(&mut lines, symptom);
            }
            groups.push(json!({"cause":identifier,"priority":rank(row),"symptoms":symptoms.iter().map(|row| &row["id"]).collect::<Vec<_>>() }));
        }
        lines.push(String::new());
    }
    Ok(Assessment {
        stem: "review",
        report_name: "review.md",
        report: lines.join("\n"),
        data: json!({"schemaVersion":1,"revision":revision,"criterion":CRITERION,"claims":rows,"groups":groups}),
    })
}

fn describe(lines: &mut Vec<String>, row: &Value) {
    let field = |name: &str| row[name].as_str().unwrap_or_default();
    lines.push(format!(
        "- **{}** · {} · {}. Severity {}, confidence {}, effort {}. P{} · {}",
        field("status"),
        field("id"),
        plain(field("title")),
        field("severity"),
        field("confidence"),
        field("effort"),
        row["priority"],
        field("rationale")
    ));
    lines.push(format!("  - Suggested action: {}", plain(field("action"))));
    if let (Some(criterion), Some(version)) =
        (row["criterion"].as_str(), row["criterionVersion"].as_u64())
    {
        lines.push(format!("  - Criterion {} v{version}", plain(criterion)));
    }
    for (key, label) in [("consequence", "Consequence"), ("challenge", "Challenge")] {
        if let Some(text) = row[key].as_str() {
            lines.push(format!("  - {label}: {}", plain(text)));
        }
    }
    if let Some(references) = row["evidence"].as_array() {
        report_references(lines, "Evidence", references);
    }
    if let Some(references) = row["counterevidence"].as_array() {
        report_references(lines, "Counterevidence", references);
    }
    if let Some(items) = row["dissent"].as_array() {
        for item in items.iter().filter_map(Value::as_str) {
            lines.push(format!("  - Disagreement: {}", plain(item)));
        }
    }
    if let Some(items) = row["uncertainPremises"].as_array() {
        for item in items.iter().filter_map(Value::as_str) {
            lines.push(format!("  - Premise needs verification: {item}"));
        }
    }
    if row["requestedStatus"] == "confirmed" && row["status"] == "unknown" {
        lines.push("  - Confirmation withheld because supporting evidence or a premise could not be verified.".into());
    }
}

/// Confirm only the findings just saved. The final report repeats everything once.
pub fn receipt(checked: &Value, saved: &Value) -> String {
    let mut lines = vec!["Specialist contribution saved. Citations match this revision.".into()];
    let saved: Vec<_> = saved.as_array().into_iter().flatten().collect();
    for row in checked["claims"].as_array().into_iter().flatten() {
        if !saved.iter().any(|item| item["id"] == row["id"]) {
            continue;
        }
        let field = |name: &str| row[name].as_str().unwrap_or_default();
        let count = |name: &str| row[name].as_array().map_or(0, Vec::len);
        let mut line = format!(
            "- **{}** · {} · {}. P{} · {} supporting and {} contrary citations",
            field("status"),
            field("id"),
            plain(field("title")),
            row["priority"],
            count("evidence"),
            count("counterevidence")
        );
        if row["requestedStatus"] != row["status"] {
            line.push_str(&format!(
                ". Requested {}. {}",
                plain(field("requestedStatus")),
                field("rationale")
            ));
        }
        lines.push(line);
    }
    if saved.is_empty() {
        lines.push("No finding recorded for this specialist.".into());
    }
    lines.join("\n")
}

/// Name a citation in an error without repeating its text.
fn place(item: &Value) -> String {
    match item["path"].as_str().filter(|path| local_path(path)) {
        Some(path) => format!("{path}:{}", item["line"].as_u64().unwrap_or_default()),
        None => "with an unsupported path".into(),
    }
}

/// A citation must follow the same rule as the excerpt that shows the line.
fn hidden(repo: &Repo, revision: &str, item: &Value) -> Result<bool> {
    let path = item["path"].as_str().unwrap_or_default();
    let quote = item["quote"].as_str().unwrap_or_default();
    if crate::source::visible(path, quote).is_none_or(|lines| lines.contains(&None)) {
        return Ok(true);
    }
    let Some(body) = repo.blob(revision, path)? else {
        return Ok(false);
    };
    let Some(lines) = crate::source::visible(path, &body) else {
        return Ok(true);
    };
    let line = item["line"].as_u64().unwrap_or_default() as usize;
    Ok(line > 0 && lines.get(line - 1) == Some(&None))
}

pub fn challenged(
    repo: &Repo,
    revision: &str,
    input: &Value,
    separate: bool,
) -> Result<Assessment> {
    let claims = input
        .as_array()
        .filter(|list| list.len() <= 16)
        .context("Expected up to 16 investigator findings.")?;
    let mut count = 0;
    for claim in claims {
        for field in ["challenge", "consequence"] {
            if !claim[field].as_str().is_some_and(prose) {
                bail!("Each finding needs a concise consequence and challenge.")
            }
        }
        for key in ["evidence", "counterevidence"] {
            for item in claim[key].as_array().into_iter().flatten() {
                count += 1;
                if count > 64
                    || !item["path"].as_str().is_some_and(crate::source::allowed)
                    || !item["quote"].is_string()
                    || hidden(repo, revision, item)?
                {
                    bail!(
                        "Ineligible citation {}. Use bounded source evidence only.",
                        place(item)
                    )
                }
            }
        }
    }
    let mut result = assess(repo, revision, json!({"schemaVersion":1,"claims":claims}))?;
    for row in result.data["claims"]
        .as_array()
        .context("Missing findings")?
    {
        for key in ["evidence", "counterevidence"] {
            if let Some(item) = row[key]
                .as_array()
                .and_then(|refs| refs.iter().find(|item| item["matched"] != true))
            {
                bail!(
                    "Rejected unmatched citation {}. Recheck the committed line before recording.",
                    place(item)
                );
            }
        }
    }
    let mode = if separate {
        "Separate preliminary context, shared evidence. No vote counting."
    } else {
        "Single-context challenge. No independent reviewer."
    };
    result.data["reviewMode"] = json!(mode);
    result.report.push_str(&format!("\n{mode}\n"));
    Ok(result)
}

pub fn replay(
    repo: &Repo,
    revision: &str,
    output: &std::path::Path,
    separate: bool,
) -> Result<Assessment> {
    let read = |name: &str| -> Result<Value> {
        let path = output.join(name);
        if path.is_symlink() {
            bail!("Review inputs must be regular files.")
        }
        crate::readiness::read_json(&path, crate::repo::LIMIT)
    };
    let result = challenged(repo, revision, &read("judgments.json")?, separate)?;
    if read("challenge.json")? != result.data {
        bail!("Challenge verdict differs from its supporting evidence. Start a fresh audit.")
    }
    Ok(result)
}
