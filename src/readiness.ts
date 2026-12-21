import { accessSync, constants, readFileSync, statSync } from "node:fs";
import { delimiter, isAbsolute, join } from "node:path";

export type Focus = "standard" | "testing" | "architecture";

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
  if (focus !== "architecture") {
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
  return { schemaVersion: 1, revision, focus, savedTestingEvidence: evidenceState, capabilities };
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
    ...(readiness.focus === "architecture" ? [] : [evidenceMessage[readiness.savedTestingEvidence]]),
    ...readiness.capabilities.map(
      ({ id, requirement, resolution, detail }) => `- ${id} (${requirement}, ${resolution}). ${detail}`,
    ),
  ].join("\n");
}
