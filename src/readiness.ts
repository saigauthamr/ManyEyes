import { accessSync, constants, readFileSync, statSync } from "node:fs";
import { delimiter, isAbsolute, join } from "node:path";
import { repositoryId } from "./tool.js";

export type Focus = "standard" | "testing" | "architecture" | "maintainability";
export type SetupChoice = "approve" | "select" | "decline" | "pause";

type Capability = {
  id: string;
  requirement: "required" | "recommended" | "optional";
  resolution: "satisfied" | "alternative" | "missing" | "detected";
  detail: string;
};

type EvidenceState = "missing" | "stale" | "incompatible" | "unverified" | "reused";

export function savedEvidence(path: string | undefined, scope: string, revision: string) {
  if (!path) return { state: "missing" } as const;
  let value: unknown;
  try {
    const file = statSync(path);
    if (!file.isFile() || file.size > 1024 * 1024) return { state: "incompatible" } as const;
    value = JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") {
      return { state: "missing" } as const;
    }
    return { state: "incompatible" } as const;
  }
  if (!value || typeof value !== "object" || !("schemaVersion" in value) || value.schemaVersion !== 1
    || !("scope" in value) || value.scope !== scope || !("revision" in value)
    || typeof value.revision !== "string" || !/^(?:[a-f0-9]{40}|[a-f0-9]{64})$/.test(value.revision)) {
    return { state: "incompatible" } as const;
  }
  if (value.revision !== revision) return { state: "stale" } as const;
  return { state: "unverified", value } as const;
}

function detectDependencyCruiser(root: string) {
  const dirs = [join(root, "node_modules", ".bin"), ...(process.env.PATH ?? "").split(delimiter)];
  const names = process.platform === "win32"
    ? ["dependency-cruiser.cmd", "depcruise.cmd"]
    : ["dependency-cruiser", "depcruise"];
  for (const dir of dirs.filter(isAbsolute)) {
    for (const name of names) {
      try {
        const file = join(dir, name);
        if (!statSync(file).isFile()) continue;
        accessSync(file, constants.X_OK);
        return true;
      } catch {
        continue;
      }
    }
  }
  return false;
}

export function createReadiness(
  root: string,
  revision: string,
  focus: Focus,
  typescript: boolean,
  evidenceState: EvidenceState,
) {
  const capabilities: Capability[] = [];
  if (focus === "standard" || focus === "testing") {
    capabilities.push({
      id: "test-declaration",
      requirement: "required",
      resolution: evidenceState === "reused" ? "satisfied" : "alternative",
      detail: evidenceState === "reused"
        ? "Reused the saved declaration result after verifying it against committed Git evidence."
        : "Use Git to inspect the committed root npm manifest. This can establish a declaration only.",
    }, {
      id: "test-execution",
      requirement: "optional",
      resolution: "missing",
      detail: "Test results are outside this slice. Execution, quality and CI enforcement remain unverified.",
    });
  }
  if (focus === "architecture" || (focus === "standard" && typescript)) {
    const detected = detectDependencyCruiser(root);
    capabilities.push({
      id: "dependency-graph",
      requirement: focus === "architecture" ? "required" : "recommended",
      resolution: detected ? "detected" : "missing",
      detail: [
        "A compatible JavaScript or TypeScript dependency graph can establish cross-module edges and cycles.",
        detected ? "Found a dependency-cruiser executable. It needs verification and execution approval."
          : "Use a current graph or set up dependency-cruiser for JavaScript or TypeScript in an isolated environment.",
        "Version, configuration and graph contents have not been verified. Graph-based coverage is unavailable in this slice.",
      ].join(" "),
    });
  }
  return { schemaVersion: 1, repository: repositoryId(root), revision, focus, savedTestingEvidence: evidenceState, capabilities };
}

export function formatReadiness(readiness: ReturnType<typeof createReadiness>) {
  const evidenceMessage: Record<EvidenceState, string> = {
    missing: "No saved testing evidence supplied or found.",
    stale: "Saved testing evidence is from a different committed revision.",
    incompatible: "Saved testing evidence does not match the format or scope of this assessment.",
    unverified: "Saved testing evidence could not be verified against the configured criterion and Git observation.",
    reused: "Saved testing evidence matches the revision, scope and criterion.",
  };
  return [
    `Readiness for ${readiness.focus} audit at ${readiness.revision}`,
    ...(readiness.focus === "standard" || readiness.focus === "testing"
      ? [evidenceMessage[readiness.savedTestingEvidence]] : []),
    ...readiness.capabilities.map(
      ({ id, requirement, resolution, detail }) => `- ${id} (${requirement}, ${resolution}). ${detail}`,
    ),
  ].join("\n");
}

export function decideSetup(
  readiness: ReturnType<typeof createReadiness>,
  choice: string | undefined,
  selection: string | undefined,
) {
  const offered = readiness.capabilities.filter(
    item => item.id === "dependency-graph" && (item.resolution === "missing" || item.resolution === "detected"),
  ).map(item => item.id);
  if (choice !== undefined && choice !== "approve" && choice !== "select" && choice !== "decline" && choice !== "pause") {
    throw new Error("Choose approve, select, decline or pause for --setup.");
  }
  const selected = selection?.split(",").map(item => item.trim()) ?? [];
  if (choice === "select" ? selected.length === 0 || selected.some(item => !offered.includes(item)) : selected.length > 0) {
    throw new Error("--select must name capabilities offered by preflight and requires --setup select.");
  }
  if (offered.length === 0 && choice) {
    throw new Error("Preflight has no material setup choices for this scope.");
  }
  const approved = choice === "approve" ? offered : choice === "select" ? [...new Set(selected)] : [];
  const declined = choice === "decline" || choice === "select"
    ? offered.filter(item => !approved.includes(item)) : [];
  return {
    schemaVersion: 1,
    repository: readiness.repository,
    revision: readiness.revision,
    focus: readiness.focus,
    offered,
    choice: choice ?? (offered.length ? "awaiting-choice" : "not-needed"),
    approved,
    declined,
  } as const;
}

export function coverageReport(
  readiness: ReturnType<typeof createReadiness>,
  setup: ReturnType<typeof decideSetup>,
) {
  const lines = ["# ManyEyes readiness and coverage", "", formatReadiness(readiness)];
  if (setup.offered.length) {
    lines.push(
      "",
      "## Dependency graph setup",
      "",
      "Planning uses local Git metadata. Installing dependency-cruiser may download pinned packages from the npm registry and write them to an isolated cache outside the audited repository. npm receives package requests and ordinary connection metadata. Source analysis stays local. There is no tool license fee. Download and verification take time and disk space. Installing packages, network access and executing an analyzer require separate grants. No setup is performed by this command.",
      "",
      "Choose one action for all listed gaps:",
      "",
      "- Approve all with `--setup approve`.",
      "- Choose specific capabilities with `--setup select --select dependency-graph`.",
      "- Continue with reduced coverage using `--setup decline`.",
      "- Save readiness and pause with `--setup pause`.",
    );
    const disposition = {
      "awaiting-choice": "Waiting for your choice before assessment.",
      approve: "Approved capabilities are pending verification. Approval does not establish coverage.",
      select: "Selected capabilities are pending verification. Other offered checks are excluded.",
      decline: "Setup declined. Dependency graph findings are excluded and architectural coverage is reduced.",
      pause: "Paused before assessment. No approval or refusal has been inferred.",
      "not-needed": "",
    }[setup.choice];
    lines.push("", disposition);
    if (readiness.focus === "architecture") {
      lines.push("Architecture assessment stopped after preflight. No graph-based findings were produced.");
    }
  }
  return lines.join("\n") + "\n";
}
