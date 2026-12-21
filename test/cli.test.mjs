import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const cli = fileURLToPath(new URL("../dist/cli.js", import.meta.url));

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
  return { content, git, instructions, repo, run };
}

test("audits committed metadata without running target instructions and verifies the artifacts", t => {
  const { content, git, instructions, repo, run } = fixture(t, { scripts: { test: "touch executed" } });
  writeFileSync(join(repo, "package.json"), '{"scripts":{}}\n');
  const before = git("status", "--porcelain");
  const audited = run("audit");
  assert.equal(audited.status, 0, audited.stderr);
  assert.match(audited.stdout, /observed/);
  assert.match(audited.stdout, /Test execution, enforcement and quality are unverified/);
  const output = audited.stdout.trimEnd().split("\n").at(-1).replace("Artifacts saved to ", "");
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
