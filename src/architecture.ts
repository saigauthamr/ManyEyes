import { readFileSync, statSync } from "node:fs";
import { posix } from "node:path";
import ts from "typescript";

type ReadBlob = (path: string) => string | undefined;
type Json = Record<string, unknown>;

function record(value: unknown): Json {
  return value !== null && typeof value === "object" && !Array.isArray(value) ? value as Json : {};
}

function localPath(value: unknown): value is string {
  return typeof value === "string" && /^[\w@.-]+(?:\/[\w@.-]+)*$/.test(value)
    && value.split("/").every(part => part !== "." && part !== "..");
}

function policy(read: ReadBlob) {
  const source = read("manyeyes.architecture.json");
  if (source === undefined) return null;
  const parsed = record(JSON.parse(source));
  if (!Array.isArray(parsed.rules) || parsed.rules.length === 0) throw new Error("Invalid architecture rulebook.");
  return parsed.rules.map(item => {
    const { id, from, to, decision } = record(item);
    if (typeof id !== "string" || !/^[\w.-]+$/.test(id) || !localPath(from) || !localPath(to)
      || (decision !== "allow" && decision !== "deny")) {
      throw new Error("Each architecture rule needs an id, from and to paths, and allow or deny.");
    }
    return { id, from, to, decision };
  });
}

const matches = (path: string, prefix: string) => path === prefix || path.startsWith(prefix + "/");

function sourceLine(text: string, source: string, target: string, specifier: string) {
  if (!specifier.startsWith("./") && !specifier.startsWith("../")) return undefined;
  const resolved = posix.normalize(posix.join(posix.dirname(source), specifier));
  if (resolved !== target && ![".ts", ".tsx", ".js", ".mjs"].some(ext => resolved + ext === target)) {
    return undefined;
  }
  const parsed = ts.createSourceFile(source, text, ts.ScriptTarget.Latest, true);
  for (const statement of parsed.statements) {
    if (!ts.isImportDeclaration(statement) && !ts.isExportDeclaration(statement)) continue;
    const literal = statement.moduleSpecifier;
    if (literal && ts.isStringLiteral(literal) && literal.text === specifier) {
      return parsed.getLineAndCharacterOfPosition(literal.getStart(parsed)).line + 1;
    }
  }
  return undefined;
}

export function assessArchitecture(path: string, revision: string, read: ReadBlob) {
  if (!statSync(path).isFile() || statSync(path).size > 4 * 1024 * 1024) {
    throw new Error("Supply a regular saved graph under 4 MiB.");
  }
  const saved = record(JSON.parse(readFileSync(path, "utf8")));
  const graph = record(saved.graph);
  if (saved.schemaVersion !== 1 || saved.revision !== revision || saved.analyzer !== "dependency-cruiser"
    || !Array.isArray(graph.modules)) {
    throw new Error("Saved graph must identify dependency-cruiser, schema version 1 and this committed revision.");
  }
  const rules = policy(read);
  const observations: {
    source: string; target: string; line?: number; graphPointer: string;
    disposition: string; ruleIds: string[];
  }[] = [];
  const blobs = new Map<string, string | undefined>();
  const readOnce = (path: string) => {
    if (!blobs.has(path)) blobs.set(path, read(path));
    return blobs.get(path);
  };
  let skipped = 0;
  const seen = new Set<string>();
  for (const [i, module] of graph.modules.entries()) {
    const { source, dependencies } = record(module);
    if (!localPath(source) || !Array.isArray(dependencies)) { skipped++; continue; }
    for (const [j, edge] of dependencies.entries()) {
      const { resolved: target, module: specifier, couldNotResolve } = record(edge);
      if (!localPath(target) || typeof specifier !== "string" || couldNotResolve === true
        || target.startsWith("node_modules/")) { skipped++; continue; }
      const key = JSON.stringify([source, target, specifier]);
      if (seen.has(key)) continue;
      seen.add(key);
      const text = readOnce(source);
      const line = text !== undefined && readOnce(target) !== undefined
        ? sourceLine(text, source, target, specifier) : undefined;
      const applicable = rules?.filter(rule => matches(source, rule.from) && matches(target, rule.to)) ?? [];
      const denies = applicable.filter(rule => rule.decision === "deny");
      const allows = applicable.filter(rule => rule.decision === "allow");
      const explicitException = allows.some(rule => rule.from === source && rule.to === target)
        && !denies.some(rule => rule.from === source && rule.to === target);
      const disposition = line === undefined ? "unverified edge"
        : allows.length && denies.length && !explicitException ? "conflicting policy"
        : allows.length ? "permitted" : denies.length ? "confirmed violation" : "unknown intent";
      observations.push({
        source, target, line, disposition,
        graphPointer: `/graph/modules/${i}/dependencies/${j}`,
        ruleIds: applicable.map(rule => rule.id),
      });
    }
  }
  const assessment = { schemaVersion: 1, revision, criterion: "architecture.dependency.direction", observations, skipped };
  const report = [
    "# ManyEyes architecture assessment", "", `Revision ${revision}`, "",
    "Scope covers edges in the supplied graph. Confirmed violations require a matching committed static import and a deny rule.",
    "Graph completeness and analyzer settings were not independently verified. Missing edges cannot establish conformance.", "",
    ...observations.map(item =>
      `- **${item.disposition}** · ${item.source}${item.line === undefined ? "" : ":" + item.line} → ${item.target}. `
      + `Rules: ${item.ruleIds.join(", ") || "none"} · Saved graph: ${item.graphPointer}`),
    "", `Skipped ${skipped} unsupported or unresolved entries.`,
    "Policy location is the committed manyeyes.architecture.json.", "",
  ].join("\n");
  return { assessment, report };
}
