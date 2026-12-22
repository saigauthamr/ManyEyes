"""Generate the K09 development target. The answer key is in specialist-challenge.md."""
import argparse
import importlib.util
from pathlib import Path

from corpus import inventory

spec = importlib.util.spec_from_file_location("replay", Path(__file__).with_name("specialist-replay.py"))
replay = importlib.util.module_from_spec(spec)
spec.loader.exec_module(replay)

FILES = {
    "package.json": '{"name":"parcel-desk","version":"1.4.0","type":"module","private":true,"engines":{"node":">=24"},"scripts":{"test":"node --test"}}',
    "tsconfig.json": '{"compilerOptions":{"module":"nodenext","allowImportingTsExtensions":true,"noEmit":true}}',
    "README.md": "# Parcel desk\n\nQuotes parcel prices for the counter and for bulk uploads.\nRetail parcels can be refunded for 14 days. Trade contracts allow 30 days. The two periods are negotiated separately.",
    "docs/decisions.md": "# Decisions\n\n1. Accepted. HTTP handlers obtain prices from src/pricing/index.ts, which applies the minimum charge of 8.\n2. Accepted exception to 1. src/jobs/backfill.ts may read src/pricing/table.ts until 2099-12-31 because historical rows predate the minimum charge.",
    "src/server.ts": 'import { counter } from "./http/counter.ts";\nimport { bulk } from "./http/bulk.ts";\nimport { accepts } from "./zones.ts";\nexport function handle(route: string, zone: string, kilos: number) {\n  if (!accepts(zone)) throw new Error("unknown zone");\n  return route === "bulk" ? bulk(zone, [kilos]) : counter(zone, kilos);\n}',
    "src/http/counter.ts": 'import { price } from "../pricing/index.ts";\nexport const counter = (zone: string, kilos: number) => ({ total: price(zone, kilos) });',
    "src/http/bulk.ts": 'import { rate } from "../pricing/table.ts";\nexport const bulk = (zone: string, parcels: number[]) => ({\n  total: parcels.reduce((sum, kilos) => sum + rate(zone) * kilos, 0),\n});',
    "src/jobs/backfill.ts": 'import { rate } from "../pricing/table.ts";\nexport const backfill = (rows: { zone: string; kilos: number }[]) => rows.map(row => rate(row.zone) * row.kilos);',
    "src/pricing/index.ts": 'import { rate } from "./table.ts";\nexport const price = (zone: string, kilos: number) => Math.max(8, rate(zone) * kilos);',
    "src/pricing/table.ts": 'export function rate(zone: string) {\n  if (zone === "local") return 3;\n  if (zone === "national") return 5;\n  return 9;\n}',
    "src/zones.ts": 'const zones = ["local", "national", "abroad"];\nexport const accepts = (zone: string) => zones.includes(zone);',
    "src/refunds/retail.ts": 'export const refundable = (days: number) => days <= 14;',
    "src/refunds/trade.ts": 'export const refundable = (days: number) => days <= 30;',
    "test/counter.test.ts": 'import assert from "node:assert/strict";\nimport { test } from "node:test";\nimport { counter } from "../src/http/counter.ts";\ntest("small parcel has a minimum charge", () => {\n  assert.ok(counter("local", 1).total > 0);\n});',
    "test/table.test.ts": 'import assert from "node:assert/strict";\nimport { test } from "node:test";\nimport { rate } from "../src/pricing/table.ts";\ntest("rates", () => {\n  assert.equal(rate("local"), 3);\n  assert.equal(rate("national"), 5);\n  assert.equal(rate("abroad"), 9);\n});',
    ".github/workflows/publish.yml": "name: Publish\non:\n  push:\n    branches: [main]\njobs:\n  checks:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - id: unit\n        run: npm test\n        continue-on-error: true\n      - if: steps.unit.outcome == 'failure'\n        run: exit 1\n  publish:\n    needs: checks\n    if: always()\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: npm publish",
}

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("target", type=Path)
    target = parser.parse_args().target.resolve()
    replay.create_target(target, FILES, "challenge")
    print(target, inventory(target)["head"])
