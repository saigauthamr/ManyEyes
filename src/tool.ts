import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, rmSync, statSync, writeFileSync,
} from "node:fs";
import { devNull } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { within } from "./paths.js";

const recipe = fileURLToPath(new URL("../tooling/dependency-cruiser/", import.meta.url));
const version = "18.9.1";

export function repositoryId(root: string) {
  return createHash("sha256").update(root).digest("hex");
}

export function toolEntry(install: string) {
  return join(install, "node_modules", "dependency-cruiser", "bin", "dependency-cruiser.mjs");
}

function childEnvironment() {
  return Object.fromEntries(Object.entries(process.env).filter(([key]) =>
    !/^(?:NODE_OPTIONS$|NODE_PATH$|npm_config_|npm_token$|node_auth_token$)/i.test(key)));
}

export function executeCruiser(install: string, cwd: string, entry: string) {
  const executable = realpathSync(toolEntry(install));
  if (!within(install, executable)) throw new Error("Analyzer executable is outside its cache.");
  return execFileSync(process.execPath, [
    executable, "--no-config", "--output-type", "json", entry,
  ], { cwd, encoding: "utf8", env: childEnvironment(), timeout: 20_000, maxBuffer: 4 * 1024 * 1024 });
}

function verifyTool(install: string, base: string) {
  const probe = mkdtempSync(join(base, ".probe-"));
  try {
    const manifest = JSON.parse(readFileSync(join(install, "node_modules/dependency-cruiser/package.json"), "utf8"));
    if (manifest.version !== version) throw new Error("Analyzer version mismatch.");
    writeFileSync(join(probe, "entry.js"), "import './leaf.js';\n");
    writeFileSync(join(probe, "leaf.js"), "export {};\n");
    const result = JSON.parse(executeCruiser(install, probe, "entry.js"));
    if (!Array.isArray(result.modules) || !result.modules.some(
      (entry: { source?: string; dependencies?: { resolved: string }[] }) =>
        entry.source === "entry.js" && entry.dependencies?.some(edge => edge.resolved === "leaf.js"),
    )) throw new Error("Analyzer did not resolve the known dependency.");
  } catch {
    throw new Error("Analyzer verification failed. Choose another cache, use verified equivalent evidence, exclude the check, or pause.");
  } finally {
    rmSync(probe, { recursive: true, force: true });
  }
}

function requireApproval(path: string, root: string, revision: string) {
  const source = realpathSync(path);
  if (within(root, source) || !statSync(source).isFile() || statSync(source).size > 64 * 1024) {
    throw new Error("Use a ManyEyes setup plan stored outside the repository.");
  }
  const plan = JSON.parse(readFileSync(source, "utf8"));
  if (plan?.schemaVersion !== 1 || plan.repository !== repositoryId(root) || plan.revision !== revision
    || !["approve", "select"].includes(plan.choice) || !Array.isArray(plan.approved)
    || !plan.approved.includes("dependency-graph")) {
    throw new Error("Analyzer setup requires an approved dependency graph plan for this worktree and revision.");
  }
}

export function installAnalyzer(options: {
  root: string;
  revision: string;
  plan: string;
  baseDirectory: string;
  network: boolean;
  execution: boolean;
}) {
  const { root, revision, plan, baseDirectory, network, execution } = options;
  requireApproval(plan, root, revision);
  if (!execution) throw new Error("Analyzer setup requires --allow-execution for the isolated verification probe.");
  const base = realpathSync(baseDirectory);
  if (within(root, base)) throw new Error("Choose a tool directory outside the target worktree.");
  const lock = readFileSync(join(recipe, "lock.json"));
  const key = createHash("sha256").update(lock).digest("hex").slice(0, 16);
  const destination = join(base, `dependency-cruiser-${version}-${key}`);
  if (within(root, destination)) throw new Error("Analyzer cache cannot be the target worktree.");
  if (existsSync(destination)) {
    if (realpathSync(destination) !== destination) throw new Error("Use a regular analyzer cache directory.");
    verifyTool(destination, base);
    return { path: destination, reused: true };
  }
  if (!network) throw new Error("No verified install was found. Grant --allow-network to fetch packages, choose equivalent evidence, exclude, or pause.");
  const staging = mkdtempSync(join(base, ".install-"));
  try {
    copyFileSync(join(recipe, "package.json"), join(staging, "package.json"));
    writeFileSync(join(staging, "package-lock.json"), lock);
    mkdirSync(join(staging, "cache"));
    try {
      execFileSync("npm", [
        "ci", "--ignore-scripts", "--no-audit", "--no-fund", "--engine-strict",
        "--registry=https://registry.npmjs.org", "--userconfig", devNull,
        "--globalconfig", join(staging, "global.npmrc"),
        "--cache", join(staging, "cache"),
      ], { cwd: staging, env: childEnvironment(), stdio: "pipe", timeout: 120_000, maxBuffer: 1024 * 1024 });
    } catch (error) {
      const detail = typeof error === "object" && error && "stderr" in error ? String(error.stderr) : "";
      const cause = /EINTEGRITY/.test(detail) ? "Package integrity check failed." : "Pinned package installation failed.";
      throw new Error(`${cause} Retry setup with approval, choose equivalent evidence, exclude, or pause.`);
    }
    verifyTool(staging, base);
    rmSync(join(staging, "cache"), { recursive: true, force: true });
    renameSync(staging, destination);
    return { path: destination, reused: false };
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
}
