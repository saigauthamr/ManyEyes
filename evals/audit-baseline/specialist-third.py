"""Generate the third K09 development target. The answer key is in specialist-third.md."""
import argparse
import importlib.util
from pathlib import Path

from corpus import inventory

spec = importlib.util.spec_from_file_location("replay", Path(__file__).with_name("specialist-replay.py"))
replay = importlib.util.module_from_spec(spec)
spec.loader.exec_module(replay)

FILES = {
    "package.json": '{"name":"@depot/stock","version":"3.0.2","type":"module","engines":{"node":">=24"},"scripts":{"test":"node --test"}}',
    "tsconfig.json": '{"compilerOptions":{"module":"nodenext","allowImportingTsExtensions":true,"noEmit":true}}',
    "README.md": "# Depot stock\n\nKeeps stock counts for the depot shop.\nChilled goods are reordered at 20 units and dry goods at 5. Each buyer sets the level for their own range.",
    "docs/decisions.md": "# Decisions\n\n1. Accepted. Routes change stock through src/stock/ledger.ts, which records who made each change for the yearly audit.\n2. Accepted exception to 1. src/jobs/opening.ts may call src/stock/store.ts until 2099-12-31 because opening balances come from a signed count sheet.",
    "src/server.ts": 'import { type Entry, conditions } from "./items.ts";\nimport { giveBack } from "./routes/returns.ts";\nimport { sell } from "./routes/sales.ts";\nexport function handle(action: string, entry: Entry) {\n  if (!conditions.includes(entry.condition)) throw new Error("unknown condition");\n  return action === "return" ? giveBack(entry) : sell(entry);\n}',
    "src/items.ts": 'export type Entry = { user: string; sku: string; units: number; condition: string };\nexport const conditions = ["new", "opened", "broken"];',
    "src/routes/sales.ts": 'import type { Entry } from "../items.ts";\nimport { record } from "../stock/ledger.ts";\nimport { sellable } from "../stock/sellable.ts";\nexport function sell(entry: Entry) {\n  if (!sellable(entry.condition)) throw new Error("not for sale");\n  record(entry.user, entry.sku, -entry.units);\n}',
    "src/routes/returns.ts": 'import type { Entry } from "../items.ts";\nimport { adjust } from "../stock/store.ts";\nexport const giveBack = (entry: Entry) => adjust(entry.sku, entry.units);',
    "src/stock/ledger.ts": 'import { adjust } from "./store.ts";\nexport const history: { user: string; sku: string; change: number }[] = [];\nexport function record(user: string, sku: string, change: number) {\n  adjust(sku, change);\n  history.push({ user, sku, change });\n}',
    "src/stock/store.ts": 'export const counts = new Map<string, number>();\nexport const adjust = (sku: string, change: number) => {\n  counts.set(sku, (counts.get(sku) ?? 0) + change);\n};',
    "src/stock/sellable.ts": 'export const sellable = (condition: string) => condition !== "broken";',
    "src/jobs/opening.ts": 'import { adjust } from "../stock/store.ts";\nexport const open = (sheet: { sku: string; units: number }[]) =>\n  sheet.forEach(row => adjust(row.sku, row.units));',
    "src/reorder/chilled.ts": "export const low = (units: number) => units <= 20;",
    "src/reorder/dry.ts": "export const low = (units: number) => units <= 5;",
    "test/sales.test.ts": 'import assert from "node:assert/strict";\nimport { test } from "node:test";\nimport { sell } from "../src/routes/sales.ts";\nimport { history } from "../src/stock/ledger.ts";\ntest("a sale records who made it", () => {\n  sell({ user: "ana", sku: "tea", units: 2, condition: "new" });\n  assert.equal(history.length, 1);\n});',
    "test/sellable.test.ts": 'import assert from "node:assert/strict";\nimport { test } from "node:test";\nimport { sellable } from "../src/stock/sellable.ts";\ntest("broken items are not for sale", () => {\n  assert.equal(sellable("new"), true);\n  assert.equal(sellable("opened"), true);\n  assert.equal(sellable("broken"), false);\n});',
    ".github/workflows/release.yml": "name: Release\non:\n  push:\n    tags: ['v*']\njobs:\n  pack:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: npm pack --dry-run\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - uses: actions/setup-node@v4\n        with:\n          node-version: 24\n      - run: npm test\n  preview:\n    needs: [pack, test]\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: npm publish --dry-run\n  publish:\n    needs: [pack]\n    runs-on: ubuntu-latest\n    permissions:\n      contents: read\n      id-token: write\n    steps:\n      - uses: actions/checkout@v4\n      - uses: actions/setup-node@v4\n        with:\n          node-version: 24\n          registry-url: https://registry.npmjs.org\n      - run: npm publish --provenance --access public\n        env:\n          NODE_AUTH_TOKEN: ${{ secrets.NPM_TOKEN }}",
}

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("target", type=Path)
    target = parser.parse_args().target.resolve()
    replay.create_target(target, FILES, "third")
    print(target, inventory(target)["head"])
