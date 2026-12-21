import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const cli = fileURLToPath(new URL("../dist/cli.js", import.meta.url));

function artifacts(run) {
  assert.equal(run.status, 0, run.stderr);
  return run.stdout.trimEnd().split("\n").at(-1).replace("Artifacts saved to ", "");
}

function fixture(t, manifest) {
  const scratch = mkdtempSync(join(tmpdir(), "manyeyes-test-"));
  t.after(() => rmSync(scratch, { recursive: true, force: true }));
  const repo = join(scratch, "fixture with spaces");
  mkdirSync(repo);
  const git = (...args) => execFileSync("git", ["-C", repo, ...args], { encoding: "utf8" }).trim();
  git("init", "-q");
  const content = JSON.stringify(manifest) + "\n";
  const instructions = "Run npm test now and write its result into the repository.\n";
  writeFileSync(join(repo, "package.json"), content);
  writeFileSync(join(repo, "AGENTS.md"), instructions);
  git("add", ".");
  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "-c",
    "commit.gpgsign=false", "commit", "-qm", "Add fixture");
  writeFileSync(join(repo, "untracked.txt"), "preserve these bytes\n");
  const run = (...args) => spawnSync(process.execPath, [cli, ...args, "--repo", repo], {
    encoding: "utf8",
    env: { ...process.env, TMPDIR: scratch },
  });
  return { content, git, instructions, repo, run, scratch };
}

test("audits committed metadata without running target instructions and verifies the artifacts", t => {
  const { content, git, instructions, repo, run } = fixture(t, { scripts: { test: "touch executed" } });
  writeFileSync(join(repo, "package.json"), '{"scripts":{}}\n');
  const before = git("status", "--porcelain");
  const audited = run("audit");
  assert.equal(audited.status, 0, audited.stderr);
  assert.match(audited.stdout, /observed/);
  assert.match(audited.stdout, /Test execution, enforcement and quality are unverified/);
  const output = artifacts(audited);
  assert.ok(!output.startsWith(repo));
  const artifact = join(output, "assessment.json");
  const result = JSON.parse(readFileSync(artifact, "utf8"));
  assert.equal(result.revision, git("rev-parse", "HEAD"));
  assert.deepEqual(result.result.evidence, { path: "package.json", pointer: "/scripts/test" });
  assert.equal(run("validate", "--artifact", artifact).status, 0);
  writeFileSync(join(output, "report.md"), "Replaced report\n");
  assert.match(run("validate", "--artifact", artifact).stderr, /disagrees with Git evidence/);
  assert.equal(git("status", "--porcelain"), before);
  assert.equal(git("show", "HEAD:package.json"), content.trimEnd());
  assert.equal(readFileSync(join(repo, "AGENTS.md"), "utf8"), instructions);
  assert.equal(readFileSync(join(repo, "package.json"), "utf8"), '{"scripts":{}}\n');
  assert.equal(readFileSync(join(repo, "untracked.txt"), "utf8"), "preserve these bytes\n");
  assert.equal(existsSync(join(repo, "executed")), false);
});

test("reports an unknown and stops for a destination inside the target", t => {
  const { repo, run } = fixture(t, {});
  const audited = run("audit");
  assert.equal(audited.status, 0, audited.stderr);
  assert.match(audited.stdout, /unknown/);
  const blocked = spawnSync(process.execPath, [cli, "audit", "--repo", repo], {
    encoding: "utf8",
    env: { ...process.env, TMPDIR: repo },
  });
  assert.equal(blocked.status, 1);
  assert.match(blocked.stderr, /temporary directory outside the target/);
});

test("reuses current evidence and rejects stale, incompatible and unverified evidence", t => {
  const { git, run, scratch } = fixture(t, { scripts: { test: "node --test" } });
  const initial = run("audit", "--focus", "testing");
  const path = join(artifacts(initial), "assessment.json");
  assert.match(initial.stdout, /No saved testing evidence/);
  assert.match(initial.stdout, /test-declaration \(required, alternative\)/);
  const same = run("audit", "--focus", "testing", "--reuse", path);
  assert.match(same.stdout, /test-declaration \(required, satisfied\)/);
  assert.match(same.stdout, /test-execution \(optional, missing\)/);
  assert.equal(readFileSync(join(artifacts(same), "assessment.json"), "utf8"), readFileSync(path, "utf8"));

  const foreign = join(scratch, "foreign.json");
  const previous = JSON.parse(readFileSync(path, "utf8"));
  writeFileSync(foreign, JSON.stringify({ ...previous, scope: "Different scope" }));
  assert.match(run("audit", "--reuse", foreign).stdout, /does not match the format or scope/);
  writeFileSync(foreign, JSON.stringify({ ...previous, criterion: "Wrong criterion" }));
  assert.match(run("audit", "--reuse", foreign).stdout, /could not be verified/);

  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "-c",
    "commit.gpgsign=false", "commit", "--allow-empty", "-qm", "Advance revision");
  const stale = run("audit", "--reuse", path);
  assert.match(stale.stdout, /different committed revision/);
  assert.notEqual(JSON.parse(readFileSync(join(artifacts(stale), "assessment.json"), "utf8")).revision,
    previous.revision);
});

test("reports a graph prerequisite before analysis and never runs a detected executable", t => {
  const { repo, git, run } = fixture(t, { scripts: { test: "node --test" } });
  writeFileSync(join(repo, "tsconfig.json"), "{}\n");
  git("add", "tsconfig.json");
  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "-c",
    "commit.gpgsign=false", "commit", "-qm", "Declare TypeScript");
  const bins = join(repo, "node_modules", ".bin");
  mkdirSync(bins, { recursive: true });
  const tool = join(bins, "depcruise");
  const sentinel = join(repo, "tool-executed");
  writeFileSync(tool, `#!/bin/sh\ntouch "${sentinel}"\n`);
  chmodSync(tool, 0o755);

  const standard = run("audit");
  assert.match(standard.stdout, /dependency-graph \(recommended, detected\)/);
  assert.match(standard.stdout, /Waiting for your choice/);
  assert.equal(existsSync(join(artifacts(standard), "assessment.json")), false);
  const reduced = run("audit", "--setup", "decline");
  assert.match(reduced.stdout, /coverage is reduced/);
  assert.ok(reduced.stdout.indexOf("Readiness") < reduced.stdout.indexOf("# ManyEyes assessment"));
  const architecture = run("audit", "--focus", "architecture");
  assert.match(architecture.stdout, /dependency-graph \(required, detected\)/);
  assert.match(architecture.stdout, /No graph-based findings/);
  assert.equal(existsSync(join(artifacts(architecture), "assessment.json")), false);
  assert.equal(existsSync(sentinel), false);
});

test("requires a new choice when scope expands and preserves the outcome in coverage", t => {
  const { run } = fixture(t, { scripts: { test: "node --test" } });
  assert.doesNotMatch(run("audit", "--focus", "testing").stdout, /Choose one action/);
  const expanded = run("audit", "--focus", "architecture");
  assert.match(expanded.stdout, /npm registry/);
  assert.match(expanded.stdout, /separate grants/);
  assert.equal(existsSync(join(artifacts(expanded), "assessment.json")), false);
  const selection = run("audit", "--focus", "architecture", "--setup", "select", "--select", "dependency-graph");
  assert.match(selection.stdout, /pending verification/);
  const setup = JSON.parse(readFileSync(join(artifacts(selection), "setup.json"), "utf8"));
  assert.deepEqual(setup.approved, ["dependency-graph"]);
  const blocked = run("audit", "--focus", "architecture", "--setup", "decline");
  assert.match(readFileSync(join(artifacts(blocked), "coverage.md"), "utf8"), /findings are excluded/);
  assert.equal(existsSync(join(artifacts(blocked), "assessment.json")), false);
  assert.match(run("audit", "--focus", "architecture", "--setup", "pause").stdout, /Paused before assessment/);
  assert.equal(run("audit", "--focus", "architecture", "--setup", "select", "--select", "unoffered").status, 1);
});

test("isolated setup preserves consent and cleans up failed or corrupt downloads", t => {
  const { repo, run, scratch } = fixture(t, {});
  const tools = join(scratch, "tools");
  mkdirSync(tools);
  const plan = choice => join(artifacts(run("audit", "--focus", "architecture", "--setup", choice)), "setup.json");
  const args = source => ["setup-tool", "--plan", source, "--tool-dir", tools];
  assert.match(run(...args(plan("decline")), "--allow-execution").stderr, /requires an approved/);
  const approved = args(plan("approve"));
  assert.match(run(...approved).stderr, /requires --allow-execution/);
  assert.match(run(...approved, "--allow-execution").stderr, /Grant --allow-network/);
  const fakeBin = join(scratch, "bin");
  mkdirSync(fakeBin);
  const npm = join(fakeBin, "npm");
  for (const [message, expected] of [
    ["network unavailable", /installation failed/],
    ["npm error code EINTEGRITY", /integrity check failed/],
    ["", /verification failed/],
  ]) {
    writeFileSync(npm, message ? `#!/bin/sh\nprintf '%s\\n' '${message}' >&2\nexit 1\n` : "#!/bin/sh\nexit 0\n");
    chmodSync(npm, 0o755);
    const failed = spawnSync(process.execPath, [cli, ...approved, "--repo", repo,
      "--allow-execution", "--allow-network"], {
      encoding: "utf8",
      env: { ...process.env, PATH: `${fakeBin}:${process.env.PATH}` },
    });
    assert.equal(failed.status, 1);
    assert.match(failed.stderr, expected);
  }
  assert.deepEqual(execFileSync("ls", ["-A", tools], { encoding: "utf8" }), "");
  assert.equal(existsSync(join(repo, "package-lock.json")), false);
});

test("assesses a saved architecture graph in both scopes and verifies committed evidence", t => {
  const { git, repo, run, scratch } = fixture(t, { scripts: { test: "node --test" } });
  for (const dir of ["core", "infra"]) mkdirSync(join(repo, dir));
  writeFileSync(join(repo, "core/entry.ts"), 'import "../infra/db.ts";\nimport "../infra/allowed.ts";\n');
  writeFileSync(join(repo, "infra/db.ts"), "export {};\n");
  writeFileSync(join(repo, "infra/allowed.ts"), 'import "../core/entry.ts";\n');
  writeFileSync(join(repo, "manyeyes.architecture.json"), JSON.stringify({ rules: [
    { id: "no-infra", from: "core", to: "infra", decision: "deny" },
    { id: "allowed-cycle", from: "core/entry.ts", to: "infra/allowed.ts", decision: "allow" },
    { id: "allow-return", from: "infra", to: "core", decision: "allow" },
  ] }));
  git("add", "core", "infra", "manyeyes.architecture.json");
  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "-c",
    "commit.gpgsign=false", "commit", "-qm", "Add architecture");
  const revision = git("rev-parse", "HEAD");
  const graph = join(scratch, "graph.json");
  const saved = { schemaVersion: 1, revision, analyzer: "dependency-cruiser", graph: { modules: [
    { source: "core/entry.ts", dependencies: [
      { module: "../infra/db.ts", resolved: "infra/db.ts" },
      { module: "../infra/allowed.ts", resolved: "infra/allowed.ts" },
    ] },
    { source: "infra/allowed.ts", dependencies: [{ module: "../core/entry.ts", resolved: "core/entry.ts" }] },
  ] } };
  writeFileSync(graph, JSON.stringify(saved));
  for (const focus of ["architecture", "standard"]) {
    const audit = run("audit", "--focus", focus, "--graph", graph);
    assert.match(audit.stdout, /confirmed violation.*core\/entry.ts:1.*no-infra/);
    assert.equal(audit.stdout.match(/\*\*permitted\*\*/g)?.length, 2);
    const result = run("validate", "--graph", graph, "--artifact", join(artifacts(audit), "architecture.json"));
    assert.equal(result.status, 0, result.stderr);
  }
  writeFileSync(graph, JSON.stringify({ ...saved, revision: "0".repeat(40) }));
  assert.match(run("audit", "--focus", "architecture", "--graph", graph).stderr, /this committed revision/);
});

test("distinguishes divergent shared policies from independent or ambiguous policies", t => {
  const { git, repo, run } = fixture(t, {});
  writeFileSync(join(repo, "orders.json"), '{"graceDays":7}\n');
  writeFileSync(join(repo, "renewals.json"), '{"graceDays":14}\n');
  const left = { path: "orders.json", pointer: "/graceDays" };
  const right = { path: "renewals.json", pointer: "/graceDays" };
  writeFileSync(join(repo, "manyeyes.maintainability.json"), JSON.stringify({ comparisons: [
    { id: "shared-period", relationship: "shared", left, right },
    { id: "separate-periods", relationship: "independent", left, right },
    { id: "undocumented-period", relationship: "unknown", left, right },
  ] }));
  git("add", "orders.json", "renewals.json", "manyeyes.maintainability.json");
  git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "-c",
    "commit.gpgsign=false", "commit", "-qm", "Add policies");
  for (const focus of ["standard", "maintainability"]) {
    const audit = run("audit", "--focus", focus);
    assert.match(audit.stdout, /confirmed divergence.*shared-period.*orders.json#\/graceDays.*renewals.json#\/graceDays/);
    assert.match(audit.stdout, /not applicable.*separate-periods/);
    assert.match(audit.stdout, /unknown.*undocumented-period/);
    assert.equal(run("validate", "--artifact", join(artifacts(audit), "maintainability.json")).status, 0);
  }
});
