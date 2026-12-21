mod checks;
mod delivery;
mod process;
mod readiness;
mod repo;
mod tool;

use anyhow::{Context, Result, bail};
use checks::Assessment;
use clap::{Args, Parser, Subcommand};
use readiness::{Choice, Focus, Readiness, read_json, saved_evidence};
use repo::{LIMIT, Repo, is_revision};
use serde::Serialize;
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

#[derive(Args)]
struct Audit {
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
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(fs::write(path, bytes)?)
}

fn emit(output: &Path, result: Assessment) -> Result<()> {
    write_json(&output.join(format!("{}.json", result.stem)), &result.data)?;
    fs::write(output.join(result.report_name), &result.report)?;
    println!("{}", result.report);
    Ok(())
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
        repo,
        focus,
        reuse,
        setup,
        select,
        graph,
        delivery_evidence,
    } = options;
    let repo = Repo::open(&repo)?;
    if !focus.testing() && reuse.is_some() {
        bail!("--reuse expects testing evidence. Use --graph for a saved dependency graph.");
    }
    if !focus.testing() && delivery_evidence.is_some() {
        bail!("Use standard or testing scope for delivery evidence.");
    }
    if !matches!(focus, Focus::Standard | Focus::Architecture) && graph.is_some() {
        bail!("Use standard or architecture scope for a graph.");
    }
    let output_root = external(
        &repo,
        &env::temp_dir(),
        "Choose a temporary directory outside the target worktree.",
    )?;
    let revision = repo.head()?;
    let hosted = load_delivery_evidence(&repo, delivery_evidence.as_deref())?;
    let graph = graph
        .map(|path| {
            let source = external(
                &repo,
                &path,
                "Supply a graph saved outside the target worktree.",
            )?;
            checks::load_graph(&source, &revision)
        })
        .transpose()?;
    let testing = focus
        .testing()
        .then(|| checks::testing(&repo, &revision))
        .transpose()?;
    let evidence = saved_evidence(
        reuse.as_deref(),
        &revision,
        testing.as_ref().map(|r| &r.data),
    );
    let readiness = Readiness::new(&repo, &revision, focus, evidence, graph.is_some())?;
    let setup = readiness.setup(setup, select.as_deref())?;
    let coverage = readiness.report(&setup);
    println!("{coverage}");
    let output = tempfile::Builder::new()
        .prefix("manyeyes-")
        .tempdir_in(output_root)?
        .keep();
    write_json(&output.join("readiness.json"), &readiness)?;
    write_json(&output.join("setup.json"), &setup)?;
    fs::write(output.join("coverage.md"), coverage)?;
    if !setup.waiting() {
        if matches!(focus, Focus::Standard | Focus::Maintainability) {
            emit(&output, checks::maintainability(&repo, &revision)?)?;
        }
        if let Some(graph) = graph {
            emit(&output, checks::architecture(&repo, &revision, &graph)?)?;
        }
        if let Some(testing) = testing {
            emit(
                &output,
                delivery::assess(
                    &repo,
                    &revision,
                    testing.data["result"]["status"] == "observed",
                    hosted.as_ref(),
                )?,
            )?;
            emit(&output, testing)?;
        }
    }
    println!("Artifacts saved to {}", output.display());
    Ok(())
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
) -> Result<()> {
    let repo = Repo::open(repo)?;
    let artifact = external(
        &repo,
        artifact,
        "Expected an assessment artifact outside the target worktree.",
    )?;
    let given = read_json(&artifact, 16 * LIMIT)?;
    let revision = given["revision"]
        .as_str()
        .filter(|value| is_revision(value))
        .context("Expected a versioned assessment with a Git revision.")?;
    let (expected, label, failure) = match (given["criterion"].as_str(), graph, delivery_evidence) {
        (Some(checks::ARCHITECTURE), Some(path), None) => {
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
        (Some(checks::MAINTAINABILITY), None, None) => (
            checks::maintainability(&repo, revision)?,
            "Maintainability",
            "The maintainability assessment disagrees with Git evidence.",
        ),
        (Some(checks::TESTING), None, None) => (
            checks::testing(&repo, revision)?,
            "Assessment",
            "The assessment or report disagrees with Git evidence.",
        ),
        (Some(delivery::CRITERION), None, evidence) => {
            let evidence = load_delivery_evidence(&repo, evidence)?;
            let declaration =
                checks::testing(&repo, revision)?.data["result"]["status"] == "observed";
            (
                delivery::assess(&repo, revision, declaration, evidence.as_ref())?,
                "Delivery",
                "The delivery assessment disagrees with Git or supplied delivery evidence.",
            )
        }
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

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Audit(options) => audit(options),
        Command::Validate {
            repo,
            artifact,
            graph,
            delivery_evidence,
        } => validate(
            &repo,
            &artifact,
            graph.as_deref(),
            delivery_evidence.as_deref(),
        ),
        Command::SetupTool {
            repo,
            plan,
            tool_dir,
            allow_execution,
            allow_network,
        } => {
            let repo = Repo::open(&repo)?;
            let (path, reused) =
                tool::install(&repo, &plan, &tool_dir, allow_network, allow_execution)?;
            println!(
                "{} verified dependency-cruiser at {}",
                if reused { "Reused" } else { "Installed" },
                path.display()
            );
            Ok(())
        }
    }
}
