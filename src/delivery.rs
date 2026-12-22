use crate::{checks::Assessment, repo::Repo};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use serde_yaml_ng::Value as Yaml;

pub const CRITERION: &str = "testing.delivery.npm";

fn root_run(config: &Yaml) -> bool {
    config.is_null()
        || config
            .as_str()
            .is_some_and(|value| matches!(value, "." | "./"))
}

fn handling(workflow: &Yaml, job: &Yaml, step: &Yaml) -> &'static str {
    let allowances = [&job["continue-on-error"], &step["continue-on-error"]];
    if allowances.iter().any(|item| item.as_bool() == Some(true)) {
        return "failure tolerated";
    }
    if allowances
        .iter()
        .any(|item| !item.is_null() && item.as_bool().is_none())
        // A condition can skip the step, and a skipped test blocks nothing.
        || [&job["if"], &step["if"]].iter().any(|item| !item.is_null())
        || [
            &workflow["defaults"]["run"]["shell"],
            &job["defaults"]["run"]["shell"],
            &step["shell"],
        ]
        .iter()
        .any(|shell| !shell.is_null())
    {
        return "failure propagation unknown";
    }
    "failure fails job"
}

struct Hosted<'a> {
    run: Option<&'a str>,
    check: Option<&'a str>,
    branch: Option<&'a str>,
    conclusion: Option<&'a str>,
    required: Option<bool>,
}

fn hosted<'a>(
    evidence: Option<&'a Value>,
    workflow: &str,
    job: &str,
    step: usize,
) -> Result<Hosted<'a>> {
    let mut result = Hosted {
        run: None,
        check: None,
        branch: None,
        conclusion: None,
        required: None,
    };
    let Some(entries) = evidence.and_then(|e| e["observations"].as_array()) else {
        return Ok(result);
    };
    let mut matches = entries.iter().filter(|item| {
        item["workflow"] == workflow && item["job"] == job && item["step"] == step as u64
    });
    if let Some(item) = matches.next() {
        if matches.next().is_some() {
            bail!("Duplicate hosted observations for {workflow}, job {job}, step {step}.");
        }
        result.run = item["runId"]
            .as_str()
            .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()));
        result.conclusion = result
            .run
            .and_then(|_| item["conclusion"].as_str())
            .filter(|s| matches!(*s, "success" | "failure" | "skipped" | "cancelled"));
        let safe = |s: &&str| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || " _.-/".contains(c))
        };
        result.branch = item["branch"].as_str().filter(safe);
        result.check = item["check"].as_str().filter(safe);
        result.required = result
            .branch
            .zip(result.check)
            .and_then(|_| item["required"].as_bool());
    }
    Ok(result)
}

pub fn assess(
    repo: &Repo,
    revision: &str,
    declared: bool,
    evidence: Option<&Value>,
) -> Result<Assessment> {
    if let Some(evidence) = evidence
        && (evidence["schemaVersion"] != 1
            || evidence["revision"] != revision
            || !evidence["observations"].is_array())
    {
        bail!("Delivery evidence must use schema version 1 and match the assessed revision.");
    }
    let mut jobs = Vec::new();
    let mut skipped = Vec::new();
    let mut lines = vec![
        "# ManyEyes delivery assessment".into(),
        "".into(),
        format!("Revision {revision}"),
        "".into(),
    ];
    lines.push(if declared { "Test declaration: package.json#/scripts/test." } else {
        "Test declaration unknown. No GitHub Actions invocation could be linked to a declared root npm test."
    }.into());
    if declared {
        for path in repo.workflows(revision)? {
            let config = repo.blob(revision, &path);
            let Some(config) = config
                .ok()
                .flatten()
                .and_then(|s| serde_yaml_ng::from_str::<Yaml>(&s).ok())
            else {
                skipped.push(path);
                continue;
            };
            let Some(configured_jobs) = config["jobs"].as_mapping() else {
                skipped.push(path);
                continue;
            };
            for (key, job) in configured_jobs {
                let Some(job_id) = key.as_str().filter(|s| {
                    !s.is_empty()
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
                }) else {
                    continue;
                };
                let Some(steps) = job["steps"].as_sequence() else {
                    continue;
                };
                for (step_index, step) in steps.iter().enumerate() {
                    if !step["run"]
                        .as_str()
                        .is_some_and(|run| matches!(run.trim(), "npm test" | "npm run test"))
                    {
                        continue;
                    }
                    let directory = [
                        &step["working-directory"],
                        &job["defaults"]["run"]["working-directory"],
                        &config["defaults"]["run"]["working-directory"],
                    ]
                    .into_iter()
                    .find(|v| !v.is_null());
                    if directory.is_some_and(|directory| !root_run(directory)) {
                        continue;
                    }
                    let status = handling(&config, job, step);
                    let observation = hosted(evidence, &path, job_id, step_index)?;
                    let location = format!("{path}#/jobs/{job_id}/steps/{step_index}");
                    let result = observation.conclusion.unwrap_or("unknown");
                    let enforcement =
                        match (observation.required, observation.branch, observation.check) {
                            (Some(required), Some(branch), Some(check)) => format!(
                                "Supplied settings record check {check} as {} for {branch}.",
                                if required { "required" } else { "not required" }
                            ),
                            _ => "Merge enforcement unknown.".into(),
                        };
                    lines.push(format!("- **{status}** · {location}. Supplied step result: {result}{}. {enforcement}",
                        observation.run.map_or_else(String::new, |id| format!(" (run {id})"))));
                    jobs.push(json!({"workflow":path,"job":job_id,"step":step_index,"location":location,
                        "handling":status,"conclusion":observation.conclusion,"runId":observation.run,
                        "branch":observation.branch,"check":observation.check,"required":observation.required}));
                }
            }
        }
    }
    if declared && jobs.is_empty() {
        lines.push(
            "No supported direct root npm test invocation was found in the inspected workflows."
                .into(),
        );
    }
    if !skipped.is_empty() {
        lines.push(format!(
            "Workflow configuration could not be inspected: {}.",
            skipped.join(", ")
        ));
    }
    lines.extend(["".into(), "Scope covers direct root npm test steps in committed GitHub Actions workflows. Failure propagation describes a step that runs and exits unsuccessfully. It does not establish triggers, skipped jobs, deployment enforcement, or test quality. Hosted results and required-check settings are supplied observations. Their authenticity and current applicability were not independently verified.".into(), "".into()]);
    Ok(Assessment {
        stem: "delivery",
        report_name: "delivery.md",
        report: lines.join("\n"),
        data: json!({"schemaVersion":1,"revision":revision,"criterion":CRITERION,"testDeclared":declared,"jobs":jobs,"skipped":skipped}),
    })
}
