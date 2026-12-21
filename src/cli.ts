#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { isDeepStrictEqual, parseArgs } from "node:util";
import { coverageReport, createReadiness, decideSetup, savedEvidence } from "./readiness.js";
import { installAnalyzer } from "./tool.js";
import { within } from "./paths.js";
import { assessArchitecture } from "./architecture.js";
import { assessMaintainability } from "./maintainability.js";

const criterion = "testing.npm.declaration";
const testingScope = "Committed root npm manifest";
const revisionPattern = /^(?:[a-f0-9]{40}|[a-f0-9]{64})$/;
const gitEnvironment = {
  ...Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("GIT_"))),
  GIT_CONFIG_NOSYSTEM: "1",
  GIT_CONFIG_GLOBAL: "/dev/null",
  GIT_NO_LAZY_FETCH: "1",
  GIT_NO_REPLACE_OBJECTS: "1",
  GIT_OPTIONAL_LOCKS: "0",
  GIT_TERMINAL_PROMPT: "0",
};

function git(repo: string, ...args: string[]) {
  return execFileSync("git", ["--no-pager", "-C", repo, ...args], {
    encoding: "utf8",
    env: gitEnvironment,
    stdio: ["ignore", "pipe", "pipe"],
    maxBuffer: 1024 * 1024,
    timeout: 10_000,
  });
}

function repositoryRoot(path: string) {
  try {
    return realpathSync(git(realpathSync(path), "rev-parse", "--show-toplevel").trimEnd());
  } catch {
    throw new Error("Choose a locally readable Git worktree. ManyEyes cannot inspect this path safely.");
  }
}

function readDeclaration(root: string, revision: string) {
  if (!revisionPattern.test(revision)) throw new Error("Expected a full Git commit ID.");
  const entry = git(root, "ls-tree", revision, "--", "package.json").trimEnd();
  if (!/^100(?:644|755) blob [a-f0-9]+\tpackage\.json$/.test(entry)) {
    return { status: "unknown", reason: "No regular root package.json is recorded at this revision." };
  }
  let manifest: unknown;
  try {
    manifest = JSON.parse(git(root, "cat-file", "blob", `${revision}:package.json`));
  } catch {
    return { status: "unknown", reason: "The committed root package.json could not be read as bounded JSON." };
  }
  const scripts = typeof manifest === "object" && manifest !== null && "scripts" in manifest
    ? manifest.scripts
    : undefined;
  const test = typeof scripts === "object" && scripts !== null && Object.hasOwn(scripts, "test")
    ? (scripts as Record<string, unknown>).test
    : undefined;
  if (typeof test !== "string" || !test.trim()) {
    return { status: "unknown", reason: "The committed manifest has no non-empty scripts.test string." };
  }
  return { status: "observed", evidence: { path: "package.json", pointer: "/scripts/test" } };
}

function readCommittedBlob(root: string, revision: string, path: string) {
  const entry = git(root, "ls-tree", revision, "--", path).trimEnd();
  return /^100(?:644|755) blob [a-f0-9]+\t/.test(entry)
    ? git(root, "cat-file", "blob", `${revision}:${path}`)
    : undefined;
}

function createAssessment(root: string, revision: string) {
  return {
    schemaVersion: 1,
    revision,
    scope: testingScope,
    criterion,
    result: readDeclaration(root, revision),
  };
}

function render(assessment: ReturnType<typeof createAssessment>) {
  const { revision, result, scope } = assessment;
  const observation = result.evidence
    ? "Observed a non-empty npm test declaration at `package.json#/scripts/test`."
    : result.reason;
  return [
    "# ManyEyes assessment", "", `Revision \`${revision}\``, "", `Scope: ${scope}`,
    "", `Criterion \`${criterion}\``, "", `**${result.status}**. ${observation}`,
    "", "Test execution, enforcement and quality are unverified.", "",
  ].join("\n");
}

function main() {
  const [command, ...args] = process.argv.slice(2);
  if (command === "--help" || command === undefined) {
    console.log("manyeyes audit --repo PATH [--focus standard|testing|architecture|maintainability] [--reuse PATH]\n"
      + "  [--setup approve|select|decline|pause] [--select CAPABILITY,...] [--graph PATH]\n"
      + "manyeyes setup-tool --repo PATH --plan PATH --tool-dir PATH --allow-execution [--allow-network]\n"
      + "manyeyes validate --repo PATH --artifact PATH");
    return;
  }
  const { values } = parseArgs({
    args,
    options: {
      repo: { type: "string" }, artifact: { type: "string" },
      focus: { type: "string" }, reuse: { type: "string" },
      setup: { type: "string" }, select: { type: "string" },
      plan: { type: "string" }, "tool-dir": { type: "string" },
      "allow-execution": { type: "boolean" }, "allow-network": { type: "boolean" },
      graph: { type: "string" },
    },
  });
  if (!values.repo) throw new Error("Specify the target with --repo PATH.");
  const root = repositoryRoot(values.repo);
  if (command === "setup-tool") {
    if (!values.plan || !values["tool-dir"]) throw new Error("Provide --plan and an existing --tool-dir.");
    const installed = installAnalyzer({
      root, revision: git(root, "rev-parse", "--verify", "HEAD^{commit}").trim(),
      plan: values.plan, baseDirectory: values["tool-dir"],
      network: values["allow-network"] === true, execution: values["allow-execution"] === true,
    });
    console.log(`${installed.reused ? "Reused" : "Installed"} verified dependency-cruiser at ${installed.path}`);
    return;
  }
  if (command === "audit" && values.artifact === undefined) {
    const focus = values.focus ?? "standard";
    if (focus !== "standard" && focus !== "testing" && focus !== "architecture" && focus !== "maintainability") {
      throw new Error("Choose standard, testing, architecture or maintainability for --focus.");
    }
    if ((focus === "architecture" || focus === "maintainability") && values.reuse) {
      throw new Error("--reuse expects testing evidence. Use --graph for a saved dependency graph.");
    }
    if (focus !== "standard" && focus !== "architecture" && values.graph) {
      throw new Error("Use standard or architecture scope for a graph.");
    }
    const outputRoot = realpathSync(tmpdir());
    if (within(root, outputRoot)) throw new Error("Choose a temporary directory outside the target worktree.");
    const revision = git(root, "rev-parse", "--verify", "HEAD^{commit}").trim();
    const existing = savedEvidence(values.reuse, testingScope, revision);
    const typescript = focus === "standard"
      && git(root, "ls-tree", revision, "--", "tsconfig.json").startsWith("100");
    const verified = focus === "standard" || focus === "testing" ? createAssessment(root, revision) : undefined;
    const reused = existing.state === "unverified" && isDeepStrictEqual(verified, existing.value);
    const readiness = createReadiness(root, revision, focus, typescript, reused ? "reused" : existing.state);
    if (values.graph) {
      const graphPath = realpathSync(values.graph);
      if (within(root, graphPath)) throw new Error("Supply a graph saved outside the target worktree.");
      readiness.capabilities = readiness.capabilities.filter(item => item.id !== "dependency-graph");
      readiness.capabilities.push({
        id: "dependency-graph", requirement: focus === "architecture" ? "required" : "recommended",
        resolution: "alternative", detail: "Use the supplied saved graph and corroborate reported imports with committed source.",
      });
    }
    const setup = decideSetup(readiness, values.setup, values.select);
    const coverage = coverageReport(readiness, setup);
    console.log(coverage);
    const output = mkdtempSync(join(outputRoot, "manyeyes-"));
    writeFileSync(join(output, "readiness.json"), JSON.stringify(readiness, null, 2) + "\n");
    writeFileSync(join(output, "setup.json"), JSON.stringify(setup, null, 2) + "\n");
    writeFileSync(join(output, "coverage.md"), coverage);
    const waiting = setup.choice === "awaiting-choice" || setup.choice === "pause";
    if (!waiting && (focus === "standard" || focus === "maintainability")) {
      const { assessment, report } = assessMaintainability(
        revision, path => readCommittedBlob(root, revision, path),
      );
      writeFileSync(join(output, "maintainability.json"), JSON.stringify(assessment, null, 2) + "\n");
      writeFileSync(join(output, "maintainability.md"), report);
      console.log(report);
    }
    if (values.graph && !waiting) {
      const { assessment, report } = assessArchitecture(
        values.graph, revision, path => readCommittedBlob(root, revision, path),
      );
      writeFileSync(join(output, "architecture.json"), JSON.stringify(assessment, null, 2) + "\n");
      writeFileSync(join(output, "architecture.md"), report);
      console.log(report);
    }
    if (verified && !waiting) {
      const assessment = reused ? existing.value as typeof verified : verified;
      const report = render(assessment);
      writeFileSync(join(output, "assessment.json"), JSON.stringify(assessment, null, 2) + "\n");
      writeFileSync(join(output, "report.md"), report);
      console.log("\n" + report);
    }
    console.log(`Artifacts saved to ${output}`);
    return;
  }
  if (command === "validate" && values.artifact && values.graph) {
    const given = JSON.parse(readFileSync(values.artifact, "utf8"));
    if (typeof given?.revision !== "string" || !revisionPattern.test(given.revision)) {
      throw new Error("Expected a versioned architecture assessment with a Git revision.");
    }
    const expected = assessArchitecture(values.graph, given.revision, path => readCommittedBlob(root, given.revision, path));
    if (!isDeepStrictEqual(given, expected.assessment) || readFileSync(join(dirname(values.artifact), "architecture.md"), "utf8") !== expected.report) {
      throw new Error("The architecture assessment disagrees with graph or Git evidence.");
    }
    console.log("Architecture evidence and Markdown report verified.");
    return;
  }
  if (command === "validate" && values.artifact && !values.focus && !values.reuse && !values.setup && !values.select) {
    const artifact = realpathSync(values.artifact);
    if (within(root, artifact)) throw new Error("Expected an assessment artifact outside the target worktree.");
    const given: unknown = JSON.parse(readFileSync(artifact, "utf8"));
    if (typeof given !== "object" || given === null || !("revision" in given)
      || typeof given.revision !== "string") {
      throw new Error("Expected a versioned assessment with a Git revision.");
    }
    if (!revisionPattern.test(given.revision)) throw new Error("Expected a full Git commit ID.");
    if ("criterion" in given && given.criterion === "maintainability.shared-policy") {
      const revision = given.revision;
      const expected = assessMaintainability(revision, path => readCommittedBlob(root, revision, path));
      if (!isDeepStrictEqual(given, expected.assessment)
        || readFileSync(join(dirname(artifact), "maintainability.md"), "utf8") !== expected.report) {
        throw new Error("The maintainability assessment disagrees with Git evidence.");
      }
      console.log("Maintainability evidence and Markdown report verified.");
      return;
    }
    const expected = createAssessment(root, given.revision);
    if (!isDeepStrictEqual(given, expected)
      || readFileSync(join(dirname(artifact), "report.md"), "utf8") !== render(expected)) {
      throw new Error("The assessment or report disagrees with Git evidence.");
    }
    console.log("Assessment evidence and Markdown report verified.");
    return;
  }
  throw new Error("Run manyeyes --help for supported commands.");
}

try {
  main();
} catch (error) {
  console.error(error instanceof Error ? error.message : "Unexpected assessment failure.");
  process.exitCode = 1;
}
