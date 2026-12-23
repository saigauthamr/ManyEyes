mod checks;
mod components;
mod delivery;
mod evidence;
mod host;
mod inventory;
mod knowledge;
mod map;
mod policy;
mod process;
mod quality;
mod readiness;
mod repo;
mod report;
mod retrieval;
mod review;
mod session;
mod source;
mod tool;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use readiness::{Choice, Focus, Readiness, read_json, saved_evidence};
use repo::{LIMIT, Repo, is_revision};
use serde_json::Value;
use session::{Activity, Input, Session, Settings, replace};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(subcommand, about = "Discover trusted investigation criteria")]
    Knowledge(knowledge::Command),
    #[command(about = "Inspect a committed revision and save an evidence-backed report")]
    Audit(Audit),
    #[command(about = "Verify an assessment and its Markdown report against committed evidence")]
    Validate {
        #[arg(long)]
        repo: PathBuf,
        #[arg(long)]
        artifact: PathBuf,
        #[arg(long)]
        graph: Option<PathBuf>,
        #[arg(long)]
        delivery_evidence: Option<PathBuf>,
        #[arg(long)]
        claims: Option<PathBuf>,
    },
    #[command(about = "Check reviewer claims against Git evidence and prioritize the results")]
    Review {
        #[arg(long)]
        repo: PathBuf,
        #[arg(long)]
        claims: PathBuf,
    },
    #[command(about = "Install or verify an approved analyzer outside the target")]
    SetupTool {
        #[arg(long)]
        repo: PathBuf,
        #[arg(long)]
        plan: PathBuf,
        #[arg(long)]
        tool_dir: PathBuf,
        #[arg(long)]
        allow_execution: bool,
        #[arg(long)]
        allow_network: bool,
    },
}

#[derive(Args, Default)]
struct Audit {
    #[arg(
        long,
        requires = "record",
        help = "Checkpoint one specialist contribution before standard synthesis"
    )]
    stage: Option<String>,
    #[arg(
        long,
        requires = "record",
        conflicts_with = "stage",
        help = "Close without a specialist, as <family>=inapplicable or <family>=budget, repeatable"
    )]
    omit: Vec<String>,
    #[arg(long,requires="resume",conflicts_with_all=["host","record","setup","select"],help="Load one specialist guide during a standard audit")]
    guide: Option<String>,
    #[arg(long, requires = "harness")]
    second_look: bool,
    #[arg(long,requires="resume",conflicts_with_all=["host","setup","select"],help="Record the investigator's challenged findings as JSON")]
    record: Option<String>,
    #[arg(long, value_parser=clap::value_parser!(u64).range(1..=86400),default_value_t=180)]
    max_seconds: u64,
    #[arg(long, requires = "harness")]
    max_usd: Option<f64>,
    #[arg(long, help = "External mandatory Markdown standard, repeatable")]
    standard: Vec<PathBuf>,
    #[arg(
        long,
        help = "Explicitly authorized external Markdown exception, repeatable"
    )]
    exception: Vec<PathBuf>,
    #[arg(long, help="Resolve graph consent in this trusted terminal before investigation", conflicts_with_all=["setup","select","search","excerpt","files","related"])]
    host: bool,
    #[arg(long, value_enum, requires = "host")]
    harness: Option<host::Harness>,
    #[command(flatten)]
    source: retrieval::Request,
    #[arg(long)]
    repo: PathBuf,
    #[arg(long, value_enum, default_value = "standard")]
    focus: Focus,
    #[arg(long)]
    reuse: Option<PathBuf>,
    #[arg(long, value_enum)]
    setup: Option<Choice>,
    #[arg(long)]
    select: Option<String>,
    #[arg(long)]
    graph: Option<PathBuf>,
    #[arg(long)]
    delivery_evidence: Option<PathBuf>,
    #[arg(long)]
    resume: Option<PathBuf>,
    #[arg(long)]
    max_activities: Option<usize>,
}

fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    replace(path, bytes)
}

fn external(repo: &Repo, path: &Path, message: &str) -> Result<PathBuf> {
    let canonical = path.canonicalize()?;
    if canonical.starts_with(&repo.0) {
        bail!("{message}");
    }
    Ok(canonical)
}

fn audit(options: Audit) -> Result<()> {
    let Audit {
        stage,
        omit,
        guide,
        record,
        second_look,
        max_seconds,
        max_usd,
        standard,
        exception,
        host,
        harness,
        source,
        repo,
        focus,
        reuse,
        setup,
        select,
        graph,
        delivery_evidence,
        resume,
        max_activities,
    } = options;
    process::start(max_seconds);
    if max_usd.is_some_and(|cap| {
        !cap.is_finite() || cap <= 0.0 || !matches!(harness, Some(host::Harness::Claude))
    }) {
        bail!(
            "A positive dollar cap requires --harness claude. Codex has no enforceable dollar or token meter here. Use --max-seconds and --max-activities instead."
        );
    }
    source.check_options()?;
    if source.active() && (guide.is_some() || record.is_some()) {
        bail!(
            "Nothing was read or saved. --search, --excerpt, --files and --related can be combined with each other, but not with --guide or --record, which change the audit. Send the source requests first, then repeat the other option in its own command."
        );
    }
    let budget = max_activities.unwrap_or(12);
    if !source.active() {
        println!(
            "Budget per invocation: {max_seconds}s, {budget} new activities. Token meter unavailable. External sessions control their own spend."
        );
    }
    if source.active()
        && (resume.is_none() || setup.is_some() || select.is_some() || max_activities.is_some())
    {
        bail!(
            "Nothing was read. Use --resume with a completed preflight before reading source. Send --setup, --select and --max-activities in their own command."
        );
    }
    let repo = Repo::open(&repo)?;
    if host && env::current_dir()?.starts_with(&repo.0) {
        bail!("Start the host audit from a trusted directory outside the assessed worktree.");
    }
    let revision = repo.head()?;
    let inventory = inventory::Inventory::discover(&repo, &revision)?;
    let (output, mut session) = if let Some(resume) = resume {
        if focus != Focus::Standard
            || !standard.is_empty()
            || !exception.is_empty()
            || reuse.is_some()
            || graph.is_some()
            || delivery_evidence.is_some()
        {
            bail!("Resume uses saved scope and inputs. Start a new audit to change them.");
        }
        let output = external(
            &repo,
            &resume,
            "Choose a checkpoint outside the target worktree.",
        )?;
        let mut session = Session::resume(&repo, &revision, &output)?;
        session.verify_artifacts(&output)?;
        if setup.is_some() || select.is_some() {
            if !matches!(session.settings.setup, None | Some(Choice::Pause)) {
                bail!("The saved setup choice is in effect. Start a new audit to change it.");
            }
            session.settings.setup = setup;
            session.settings.select = select;
        }
        (output, session)
    } else {
        if !focus.testing() && (reuse.is_some() || delivery_evidence.is_some()) {
            bail!("Use standard or testing scope for testing and delivery evidence.");
        }
        if !matches!(focus, Focus::Standard | Focus::Architecture) && graph.is_some() {
            bail!("Use standard or architecture scope for a graph.");
        }
        let output_root = external(
            &repo,
            &env::temp_dir(),
            "Choose a temporary directory outside the target worktree.",
        )?;
        let output = tempfile::Builder::new()
            .prefix("manyeyes-")
            .tempdir_in(output_root)?
            .keep();
        let store = evidence::Store::open(&output, &repo, &revision);
        let mut discovery = Vec::new();
        let mut discover = |kind: &str| -> Result<Option<Input>> {
            let Some(store) = &store else { return Ok(None) };
            match store.discover(kind) {
                Ok(Some(data)) => {
                    let dest = output.join(format!("{kind}-input.json"));
                    write_json(&dest, &data)?;
                    discovery.push(format!("Reused verified {kind} evidence for this revision from the private session."));
                    capture(&repo, Some(dest), 4 * LIMIT)
                }
                Ok(None) => Ok(None),
                Err(err) => {
                    discovery.push(format!("Rejected {kind} evidence: {err}."));
                    Ok(None)
                }
            }
        };
        let architecture = matches!(focus, Focus::Standard | Focus::Architecture);
        let graph = if graph.is_none()
            && architecture
            && (inventory.typescript || focus == Focus::Architecture)
        {
            discover("graph")?
        } else {
            capture(&repo, graph, 4 * LIMIT)?
        };
        let cargo = if architecture && inventory.workspace {
            discover("cargo")?
        } else {
            None
        };
        let delivery = capture(&repo, delivery_evidence, LIMIT)?;
        let reuse = reuse.map(std::path::absolute).transpose()?;
        let settings = Settings {
            guidance: policy::capture(&repo, standard, exception)?,
            discovery,
            cargo,
            skip_root_npm: !inventory.root_npm && reuse.is_none() && delivery.is_none(),
            focus,
            graph,
            delivery,
            reuse,
            setup,
            select,
        };
        (output, Session::new(&repo, &revision, settings))
    };
    let settings = &session.settings;
    policy::verify(&repo, &settings.guidance)?;
    if let Some(input) = &settings.cargo {
        let data = load_input(&repo, input, 4 * LIMIT)?;
        evidence::verify_report("cargo", &data)?;
        if data["repository"] != repo.id() || data["revision"] != revision {
            bail!("Cargo evidence belongs to another subject or revision.")
        }
    }
    let graph = settings
        .graph
        .as_ref()
        .map(|input| load_input(&repo, input, 4 * LIMIT))
        .transpose()?
        .map(|graph| checks::verify_graph(graph, &revision))
        .transpose()?;
    let hosted = settings
        .delivery
        .as_ref()
        .map(|input| load_input(&repo, input, LIMIT))
        .transpose()?;
    let store = evidence::Store::open(&output, &repo, &revision);
    let mut testing = None;
    let mut resolution = String::new();
    if settings.focus.testing() && inventory.root_npm && !session.completed(Activity::Declaration) {
        if let Some(cache) = &store {
            match cache.find(settings.reuse.as_deref()) {
                Ok(Some(hit)) => {
                    resolution =
                        "Verified private session evidence. Skipping declaration collection."
                            .into();
                    testing = Some(hit);
                }
                Err(err) => {
                    resolution = format!(
                        "Session evidence rejected: {err}. Fall back to committed evidence."
                    )
                }
                Ok(None) => {}
            }
        }
    }
    let pending = settings.setup.is_none() || settings.setup == Some(Choice::Pause);
    if testing.is_none()
        && settings.reuse.is_some()
        && session.has_work()
        && !(pending
            && settings.focus == Focus::Standard
            && (inventory.typescript || inventory.workspace))
    {
        testing = Some(checks::testing(&repo, &revision)?);
    }
    let evidence = if settings.reuse.is_none() && testing.is_some() {
        "reused"
    } else {
        saved_evidence(
            settings.reuse.as_deref(),
            &revision,
            testing.as_ref().map(|r| &r.data),
        )
    };
    let mut declared = if session.completed(Activity::Declaration) {
        Some(read_json(&output.join("assessment.json"), LIMIT)?["result"]["status"] == "observed")
    } else {
        None
    };
    let mut readiness = Readiness::new(
        &repo,
        &revision,
        settings.focus,
        evidence,
        graph.is_some(),
        settings.cargo.is_some(),
        inventory,
    )?;
    readiness.resolution = settings
        .discovery
        .iter()
        .cloned()
        .chain([resolution])
        .collect::<Vec<_>>()
        .join("\n");
    let setup = readiness.setup(settings.setup, settings.select.as_deref())?;
    if let Some(family) = guide {
        if setup.waiting() || budget == 0 || settings.focus != Focus::Standard {
            bail!(
                "Guide unavailable in this checkpoint. Resolve preflight and use a nonzero activity budget in a standard audit."
            );
        }
        if let Some(saved) = session
            .specialists
            .iter()
            .find(|stage| stage.family == family)
        {
            println!(
                "Specialist {family} already completed. Reused checked judgments.\n{}",
                fs::read_to_string(output.join(format!("specialist-{}.json", saved.family)))?
            );
            return Ok(());
        }
        emit_guide(&output, &family, &format!("knowledge-{family}.json"))?;
        println!("\n{}", session.open_notice(retrieval::requests(&output)?));
        return Ok(());
    }
    if let Some(raw) = record {
        if setup.waiting() || session.has_work() || budget == 0 {
            bail!("Complete pending activities before recording judgments.")
        }
        let mut incoming: Vec<Value> =
            serde_json::from_str(&raw).context("Expected a JSON claim array")?;
        retrieval::resolve_citations(&output, &mut incoming)?;
        if session.record.is_some() {
            bail!("Findings already recorded. Resume to inspect them or start a new audit.")
        }
        if let Some(family) = stage {
            if settings.focus != Focus::Standard
                || session
                    .specialists
                    .iter()
                    .any(|stage| stage.family == family)
            {
                bail!("Choose an unfinished specialist in a standard audit.");
            }
            let (metadata, _) = knowledge::select(&family)?;
            let guide = output.join(format!("knowledge-{family}.json"));
            if !guide.exists() || read_json(&guide, LIMIT)? != metadata {
                bail!(
                    "Nothing was saved. Load the {family} guide first with --guide {family}, check the judgments against it, then repeat this command."
                );
            }
            for claim in &mut incoming {
                let criterion = claim["criterion"]
                    .as_str()
                    .context("Name the specialist criterion for each finding.")?;
                let selected = metadata["criteria"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|item| {
                        item["id"] == criterion && criterion.starts_with(&format!("{family}."))
                    })
                    .context("Finding criterion is outside the loaded specialist.")?;
                claim["criterionVersion"] = selected["version"].clone();
            }
            let mut combined = session.stage_claims(&output)?;
            combined.extend(incoming.iter().cloned());
            let checked = review::challenged(
                &repo,
                &revision,
                &serde_json::json!(combined),
                session.perspective.is_some(),
            )?;
            let data = serde_json::json!(incoming);
            write_json(&output.join(format!("specialist-{family}.json")), &data)?;
            session.specialists.push(session::SpecialistStage {
                family,
                metadata,
                digest: repo::hash(&serde_json::to_vec(&data)?),
            });
            session.save(&output)?;
            println!("{}", review::receipt(&checked.data, &data));
            println!("{}", session.open_notice(retrieval::requests(&output)?));
            return Ok(());
        }
        let mut combined = session.stage_claims(&output)?;
        combined.extend(incoming);
        let value = serde_json::json!(combined);
        let result = review::challenged(&repo, &revision, &value, session.perspective.is_some())?;
        session.omit(&omit, retrieval::requests(&output)?)?;
        write_json(&output.join("judgments.json"), &value)?;
        write_json(&output.join("challenge.json"), &result.data)?;
        session.record = Some(repo::hash(&serde_json::to_vec(&value)?));
        let report = report::render(&repo, &revision, &session, &setup, &output)?;
        write_json(&output.join("audit.json"), &report.data)?;
        replace(&output.join("synthesis.md"), &report.report)?;
        session.synthesis = Some(repo::hash(report.report.as_bytes()));
        session.save(&output)?;
        println!("{}", report.report);
        if let Some(handoff) = report::handoff(&report.data) {
            println!("{handoff}");
        }
        return Ok(());
    }
    if source.active() {
        process::check()?;
        if setup.waiting() {
            bail!(
                "Source evidence unknown. Resolve the pending preflight choice before investigation."
            );
        }
        return source.collect(
            &retrieval::Access {
                repo: &repo,
                revision: &revision,
                focus: settings.focus,
                output: &output,
            },
            &session,
        );
    }
    let coverage = readiness.report(&setup, host && setup.graph_offered());
    println!("{coverage}");
    write_json(&output.join("readiness.json"), &readiness)?;
    write_json(&output.join("setup.json"), &setup)?;
    replace(&output.join("coverage.md"), coverage)?;
    session.save(&output)?;
    println!("Checkpoint directory: {}", output.display());
    let mut remaining = budget;
    if host && setup.waiting() && setup.graph_offered() {
        if budget == 0 {
            println!(
                "Paused at the activity budget.\nArtifacts saved to {}",
                output.display()
            );
            return Ok(());
        }
        return host::resolve(
            &repo,
            &revision,
            &output,
            session,
            host::Limits {
                activities: budget - 1,
                seconds: max_seconds,
                usd: max_usd,
                second_look,
            },
            harness,
        );
    }
    session.describe();
    for done in &session.specialists {
        println!("Reused completed specialist {}.", done.family);
    }
    if !setup.waiting() {
        if let Some(family) = settings.focus.family() {
            if budget > 0 && knowledge::available(family)? {
                emit_guide(&output, family, "knowledge.json")?;
            }
        }
        let completed = session.completed(Activity::Declaration);
        remaining = session.run(&output, budget, |activity| match activity {
            Activity::Maintainability => checks::maintainability(&repo, &revision),
            Activity::Architecture => checks::architecture(
                &repo,
                &revision,
                graph.as_ref().context("Missing saved graph")?,
            ),
            Activity::Delivery => delivery::assess(
                &repo,
                &revision,
                declared.context("Missing test declaration checkpoint")?,
                hosted.as_ref(),
            ),
            Activity::Declaration => {
                let result = testing
                    .take()
                    .map_or_else(|| checks::testing(&repo, &revision), Ok)?;
                declared = Some(result.data["result"]["status"] == "observed");
                Ok(result)
            }
        })?;
        session.investigate(&repo, &output, &mut remaining)?;
        if session.record.is_some() {
            let checked = verify_report(&repo, &revision, &output, &session)?;
            println!("Reused verified decision report.\n{}", checked.report);
            if harness.is_none()
                && let Some(handoff) = report::handoff(&checked.data)
            {
                println!("{handoff}");
            }
        }
        session.describe();
        if !completed && session.completed(Activity::Declaration) {
            if let Some(cache) = store {
                if let Err(err) = cache.save(&output) {
                    eprintln!("Evidence index unavailable: {err}");
                }
            }
        }
    }
    let unstaged = session.unstaged();
    if !setup.waiting()
        && !session.has_work()
        && budget > 0
        && session.record.is_none()
        && !unstaged.is_empty()
    {
        println!(
            "Specialist stages pending: {}.\nNext, for each applicable family in turn, run this audit with --resume and --guide <family>, investigate its question, then save the judgments with --record '<JSON array>' --stage <family>. The built-in checks above do not replace a stage. Save '[]' as the stage when an investigated family has no supported finding. Load a guide before spending source requests on its question, and keep at least one request for each remaining family. A standard audit allows {} source requests in total. Two stay reserved for each family you have not reached, so save a stage before moving on. {READING} Finish once with --record '[]' and no --stage. Closing requires --omit <family>=inapplicable or --omit <family>=budget for every family without a saved stage. Skip staging in a preliminary second look.",
            unstaged.join(", "),
            session::STANDARD_REQUESTS
        );
    }
    if session.settings.focus != Focus::Standard
        && !setup.waiting()
        && !session.has_work()
        && budget > 0
        && session.record.is_none()
    {
        println!("{READING} Use at most six requests.\n{RECORDING}");
    }
    if session.record.is_none() {
        println!(
            "Add the next option to this command, keeping both paths as shown.\nContinue this audit with: manyeyes audit --repo {} --resume {}",
            quoted(&repo.0),
            quoted(&output)
        );
    }
    println!("Artifacts saved to {}", output.display());
    if let Some(harness) = harness {
        if !setup.waiting() && !session.has_work() {
            if session.synthesis.is_some() {
                return Ok(());
            } else if remaining == 0 {
                println!("Paused at the activity budget before harness reasoning.");
            } else {
                let separate = second_look && remaining >= 2 && session.record.is_none();
                let cap = if separate {
                    Some(max_usd.unwrap_or(0.50) / 2.0)
                } else {
                    max_usd
                };
                if separate && session.perspective.is_none() {
                    match harness.start(&repo, &output, cap, true, None) {
                        Ok(review) => {
                            replace(&output.join("perspective.md"), &review)?;
                            session.perspective = Some(repo::hash(review.as_bytes()));
                            session.save(&output)?;
                        }
                        Err(err) => {
                            process::check()?;
                            eprintln!(
                                "Preliminary review unavailable: {err}. Continuing with one context."
                            );
                        }
                    }
                }
                let perspective = session
                    .perspective
                    .as_ref()
                    .map(|_| fs::read_to_string(output.join("perspective.md")))
                    .transpose()?;
                if perspective.is_none() {
                    println!(
                        "Single-context challenge. No independent perspective available within the selected budget."
                    );
                }
                harness.start(&repo, &output, cap, false, perspective.as_deref())?;
                session = Session::resume(&repo, &revision, &output)?;
                session.verify_artifacts(&output)?;
                if session.record.is_none() {
                    bail!(
                        "No checked findings were recorded. Resume with the audit skill to finish synthesis."
                    );
                }
                let checked = verify_report(&repo, &revision, &output, &session)?;
                println!("{}", checked.report);
            }
        }
    }
    Ok(())
}

/// Quote a path as one literal shell argument.
fn quoted(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

/// Search advice for every specialist. It adds no criterion and no requests.
const BROAD: &str = "Start broad, then follow the evidence. Turn the question below into one search across the whole repository, without --in, for a name you saw in the map or an earlier result. Combine it with a free --files or --related. Then open a caller, or a control that could prevent the problem, in a file that setup did not name. Narrow with --in only after a broad result shows where to look, and continue with --page when the matches you need are not shown. Skip a request that an earlier result already answers, and stop once the evidence settles the question. Unused requests are fine.";

fn opening(family: &str) -> Option<&'static str> {
    Some(match family {
        "architecture" => {
            "Question: which code outside a component uses the operation it is meant to own, and does each user go through the intended entry?"
        }
        "maintainability" => {
            "Question: where else is this rule, limit or list of values decided, and does each place agree?"
        }
        "testing" => {
            "Question: which tests mention the operation that matters most, and which of its callers do they never exercise?"
        }
        "delivery" => {
            "Question: which steps use the result that should stop a release, and can any path reach the release without it?"
        }
        _ => return None,
    })
}

/// Focused skills rely on this text because a harness may not let them open the audit skill.
const READING: &str = "Read committed source with this audit and --resume <directory>. --files [<directory or glob>] lists files and --related <path> shows importers and mentions. Both are free. --search '<literal>' covers every eligible file, with --in <directory or glob>, --word, --ignore-case, --regex, --context <0-5> and --page <n>. --excerpt <path>:<first line> returns up to 80 lines. Combine up to eight of these four options in one command, repeated or mixed. Each distinct --search or --excerpt counts as one source request. If any part is invalid nothing is read or counted. Send --guide and --record in their own commands. Only a complete search with no match supports a claim that something is absent, and only for the files it searched.";
const RECORDING: &str = "Findings are not saved yet. Investigate, look for the strongest contrary evidence, then run this audit with --resume <directory> and --record '<JSON array>' once. Each item needs id, title, status (confirmed, suspected, withdrawn, recommendation, strength or unknown), severity, confidence and effort (each low, medium or high), action, consequence, challenge (the strongest alternative and how it was resolved) and evidence (an array of objects with path, line and source, where source is the ID printed after a search or excerpt that shows that line, or quote with one complete committed line instead). Optional fields are counterevidence (same shape), dissent (array of unresolved objections), dependsOn (earlier ids) and cause (an earlier id). Matching counterevidence or any dissent makes a claim disputed, so put resolved alternatives in challenge. Prose is a single line of at most 400 characters. Save '[]' when nothing is supported. Answer from the checked verdicts. Skip saving in a preliminary second look.";

fn emit_guide(output: &Path, family: &str, file: &str) -> Result<()> {
    let (metadata, guides) = knowledge::select(family)?;
    let target = output.join(file);
    let mut known = Vec::new();
    // A second load of the same guide prints everything again, for a session that lost it.
    if !target.exists() {
        for entry in fs::read_dir(output)?.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("knowledge-") && name.ends_with(".json") {
                let loaded = read_json(&entry.path(), LIMIT)?;
                for item in loaded["criteria"].as_array().into_iter().flatten() {
                    known.push((item["id"].clone(), item["version"].clone()));
                }
            }
        }
    }
    write_json(&target, &metadata)?;
    let mut names = Vec::new();
    let mut text = Vec::new();
    let criteria = metadata["criteria"].as_array().into_iter().flatten();
    for (item, guide) in criteria.zip(guides) {
        let name = format!(
            "{} v{}",
            item["id"].as_str().unwrap_or_default(),
            item["version"]
        );
        if known.contains(&(item["id"].clone(), item["version"].clone())) {
            text.push(format!("{name} was printed earlier in this audit and still applies. Repeat this command to print it again."));
        } else {
            text.push(guide);
        }
        names.push(name);
    }
    println!(
        "Trusted investigation guide for {family}. Criteria: {}.\n{}",
        names.join(", "),
        text.join("\n\n")
    );
    if let Some(question) = opening(family) {
        println!("\n{BROAD} {question}");
    }
    if let Some(saved) = retrieval::retrieved(output)? {
        println!("\n{saved}");
    }
    Ok(())
}

fn capture(repo: &Repo, path: Option<PathBuf>, limit: usize) -> Result<Option<Input>> {
    path.map(|path| {
        let source = external(
            repo,
            &path,
            "Supply evidence saved outside the target worktree.",
        )?;
        Input::capture(source, limit)
    })
    .transpose()
}

fn load_input(repo: &Repo, input: &Input, limit: usize) -> Result<Value> {
    let path = external(
        repo,
        &input.path,
        "Supply evidence saved outside the target worktree.",
    )?;
    let value = read_json(&path, limit)?;
    if repo::hash(&serde_json::to_vec(&value)?) != input.fingerprint {
        bail!("Saved evidence changed. Start a new audit to reassess it.");
    }
    Ok(value)
}

fn load_delivery_evidence(repo: &Repo, path: Option<&Path>) -> Result<Option<serde_json::Value>> {
    path.map(|path| {
        let path = external(
            repo,
            path,
            "Supply delivery evidence saved outside the target worktree.",
        )?;
        read_json(&path, LIMIT)
    })
    .transpose()
}

fn validate(
    repo: &Path,
    artifact: &Path,
    graph: Option<&Path>,
    delivery_evidence: Option<&Path>,
    claims: Option<&Path>,
) -> Result<()> {
    let repo = Repo::open(repo)?;
    let artifact = external(
        &repo,
        artifact,
        "Expected an assessment artifact outside the target worktree.",
    )?;
    let given = read_json(&artifact, 16 * LIMIT)?;
    if given["criterion"] == report::CRITERION {
        if graph.is_some() || delivery_evidence.is_some() || claims.is_some() {
            bail!("The decision report uses evidence from its saved audit directory.");
        }
        let directory = artifact.parent().context("Missing report directory")?;
        let revision = repo.head()?;
        let session = Session::resume(&repo, &revision, directory)?;
        let expected = verify_report(&repo, &revision, directory, &session)?;
        if given != expected.data {
            bail!("Decision report differs from checked judgments.");
        }
        println!("Decision report and committed citations verified offline.");
        return Ok(());
    }
    let revision = given["revision"]
        .as_str()
        .filter(|value| is_revision(value))
        .context("Expected a versioned assessment with a Git revision.")?;
    let (expected, label, failure) = match (
        given["criterion"].as_str(),
        graph,
        delivery_evidence,
        claims,
    ) {
        (Some(checks::ARCHITECTURE), Some(path), None, None) => {
            let path = external(
                &repo,
                path,
                "Supply a graph saved outside the target worktree.",
            )?;
            let graph = checks::load_graph(&path, revision)?;
            (
                checks::architecture(&repo, revision, &graph)?,
                "Architecture",
                "The architecture assessment disagrees with graph or Git evidence.",
            )
        }
        (Some(checks::MAINTAINABILITY), None, None, None) => (
            checks::maintainability(&repo, revision)?,
            "Maintainability",
            "The maintainability assessment disagrees with Git evidence.",
        ),
        (Some(checks::TESTING), None, None, None) => (
            checks::testing(&repo, revision)?,
            "Assessment",
            "The assessment or report disagrees with Git evidence.",
        ),
        (Some(delivery::CRITERION), None, evidence, None) => {
            let evidence = load_delivery_evidence(&repo, evidence)?;
            let declaration =
                checks::testing(&repo, revision)?.data["result"]["status"] == "observed";
            (
                delivery::assess(&repo, revision, declaration, evidence.as_ref())?,
                "Delivery",
                "The delivery assessment disagrees with Git or supplied delivery evidence.",
            )
        }
        (Some(review::CRITERION), None, None, Some(claims)) => (
            review::assess(&repo, revision, load_claims(&repo, claims)?)?,
            "Review",
            "The review disagrees with Git evidence or the supplied claims.",
        ),
        _ => bail!("Unknown criterion or incompatible evidence options."),
    };
    let report = artifact
        .parent()
        .context("Missing artifact directory")?
        .join(expected.report_name);
    let report = external(
        &repo,
        &report,
        "Expected a report outside the target worktree.",
    )?;
    if given != expected.data || fs::read_to_string(report)? != expected.report {
        bail!("{failure}");
    }
    println!("{label} evidence and Markdown report verified.");
    Ok(())
}

fn verify_report(
    repo: &Repo,
    revision: &str,
    directory: &Path,
    session: &Session,
) -> Result<checks::Assessment> {
    session.verify_artifacts(directory)?;
    if session.record.is_none() || session.synthesis.is_none() || session.has_work() {
        bail!("This checkpoint has no finished decision report.");
    }
    let settings = &session.settings;
    policy::verify(repo, &settings.guidance)?;
    for input in settings
        .graph
        .iter()
        .chain(settings.cargo.iter())
        .chain(settings.delivery.iter())
    {
        load_input(repo, input, 4 * LIMIT)?;
    }
    let inventory = inventory::Inventory::discover(repo, revision)?;
    let readiness = Readiness::new(
        repo,
        revision,
        settings.focus,
        "missing",
        settings.graph.is_some(),
        settings.cargo.is_some(),
        inventory,
    )?;
    let setup = readiness.setup(settings.setup, settings.select.as_deref())?;
    let expected = report::render(repo, revision, session, &setup, directory)?;
    if fs::read_to_string(directory.join(expected.report_name))? != expected.report
        || directory.join("audit.json").is_symlink()
        || read_json(&directory.join("audit.json"), 16 * LIMIT)? != expected.data
    {
        bail!("Decision report differs from checked judgments.");
    }
    Ok(expected)
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Knowledge(command) => knowledge::invoke(command),
        Command::Audit(options) => audit(options),
        Command::Validate {
            repo,
            artifact,
            graph,
            delivery_evidence,
            claims,
        } => validate(
            &repo,
            &artifact,
            graph.as_deref(),
            delivery_evidence.as_deref(),
            claims.as_deref(),
        ),
        Command::Review { repo, claims } => {
            let repo = Repo::open(&repo)?;
            let root = external(
                &repo,
                &env::temp_dir(),
                "Choose a temporary directory outside the target worktree.",
            )?;
            let result = review::assess(&repo, &repo.head()?, load_claims(&repo, &claims)?)?;
            let output = tempfile::Builder::new()
                .prefix("manyeyes-review-")
                .tempdir_in(root)?
                .keep();
            write_json(&output.join("review.json"), &result.data)?;
            replace(&output.join("review.md"), &result.report)?;
            println!("{}\nArtifacts saved to {}", result.report, output.display());
            Ok(())
        }
        Command::SetupTool {
            repo,
            plan,
            tool_dir,
            allow_execution,
            allow_network,
        } => {
            let repo = Repo::open(&repo)?;
            let (path, reused) = tool::install(
                &repo,
                &plan,
                &tool_dir,
                allow_network,
                allow_execution,
                false,
            )?;
            println!(
                "{} verified dependency-cruiser at {}",
                if reused { "Reused" } else { "Installed" },
                path.display()
            );
            Ok(())
        }
    }
}

fn load_claims(repo: &Repo, claims: &Path) -> Result<Value> {
    let path = external(
        repo,
        claims,
        "Supply review claims saved outside the target worktree.",
    )?;
    read_json(&path, LIMIT)
}
