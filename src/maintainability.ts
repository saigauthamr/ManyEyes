import { isDeepStrictEqual } from "node:util";

type RecordValue = Record<string, unknown>;
const safePath = /^(?:[\w-]+\/)*[\w-][\w.-]*\.json$/;

function object(value: unknown): RecordValue {
  return value && typeof value === "object" && !Array.isArray(value) ? value as RecordValue : {};
}

function lookup(value: unknown, pointer: string): unknown {
  for (const raw of pointer.slice(1).split("/")) {
    const key = raw.replaceAll("~1", "/").replaceAll("~0", "~");
    if (value === null || typeof value !== "object" || !Object.hasOwn(value, key)) return undefined;
    value = (value as RecordValue)[key];
  }
  return value;
}

export function assessMaintainability(revision: string, read: (path: string) => string | undefined) {
  const source = read("manyeyes.maintainability.json");
  const criteria: unknown = source === undefined ? [] : object(JSON.parse(source)).comparisons;
  if (!Array.isArray(criteria) || criteria.length > 100) throw new Error("Expected up to 100 maintainability comparisons.");
  const findings = criteria.map((item, index) => {
    const { id, relationship, left, right } = object(item);
    if (typeof id !== "string" || !/^[\w.-]+$/.test(id)
      || !["shared", "independent", "unknown"].includes(String(relationship))) {
      throw new Error("A comparison needs a rule ID and a shared, independent or unknown relationship.");
    }
    const locations = [left, right].map(endpoint => {
      const { path, pointer } = object(endpoint);
      if (typeof path !== "string" || !safePath.test(path) || typeof pointer !== "string"
        || !/^\/(?:[^\x00-\x20~#]|~[01])+$/.test(pointer)) {
        throw new Error("Each policy location needs a tracked JSON path and JSON pointer.");
      }
      return { path, pointer };
    });
    if (isDeepStrictEqual(locations[0], locations[1])) throw new Error("Choose two distinct policy locations.");
    const values = locations.map(({ path, pointer }) => {
      const blob = read(path);
      if (blob === undefined) return undefined;
      try { return lookup(JSON.parse(blob), pointer); } catch { return undefined; }
    });
    const status = relationship === "independent" ? "not applicable"
      : relationship !== "shared" || values.includes(undefined) ? "unknown"
      : isDeepStrictEqual(values[0], values[1]) ? "satisfied" : "confirmed divergence";
    return { id, status, locations, intent: `manyeyes.maintainability.json#/comparisons/${index}/relationship` };
  });
  const assessment = { schemaVersion: 1, revision, criterion: "maintainability.shared-policy", findings };
  const report = [
    "# ManyEyes maintainability assessment", "", `Revision ${revision}`, "",
    "Scope covers declared comparisons of committed JSON policy values.", "",
    ...(findings.length === 0 ? ["**Unknown.** No policy relationships were supplied."] : []),
    ...findings.flatMap(item => [
      `- **${item.status}** · ${item.id}. Sources: ${item.locations.map(location => location.path + "#" + location.pointer).join(" and ")}. Intent: ${item.intent}.`,
      ...(item.status === "confirmed divergence" ? [
        "  Two values governed by a shared policy differ. Review the current intended value with the owner and add a comparison test or align the copies. A shared configuration costs more to coordinate and may couple consumers. Estimated effort is small for aligning values, with integration effort dependent on owners and rollout.",
      ] : []),
    ]), "",
  ].join("\n");
  return { assessment, report };
}
