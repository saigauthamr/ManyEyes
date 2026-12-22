"""Generate the second K09 development target. The answer key is in specialist-repeat.md."""
import argparse
import importlib.util
from pathlib import Path

from corpus import inventory

spec = importlib.util.spec_from_file_location("replay", Path(__file__).with_name("specialist-replay.py"))
replay = importlib.util.module_from_spec(spec)
spec.loader.exec_module(replay)

FILES = {
    "package.json": '{"name":"clinic-messages","version":"2.1.0","type":"module","private":true,"engines":{"node":">=24"},"scripts":{"test":"node --test","deploy":"node scripts/deploy.js"}}',
    "tsconfig.json": '{"compilerOptions":{"module":"nodenext","allowImportingTsExtensions":true,"noEmit":true}}',
    "README.md": "# Clinic messages\n\nTexts patients about their appointments in the language on their profile.\nReminders are attempted twice. Lab results are attempted five times. Each department sets its own number.",
    "docs/decisions.md": "# Decisions\n\n1. Accepted. Routes text patients through src/notify/send.ts, which honors the opt-out on the profile.\n2. Accepted exception to 1. src/ops/outage.ts may call src/notify/gateway.ts until 2099-12-31 because closure notices are legally required for every patient.",
    "src/server.ts": 'import { remind } from "./routes/remind.ts";\nimport { reschedule } from "./routes/reschedule.ts";\nimport { type Patient, speaks } from "./patients.ts";\nexport function handle(action: string, patient: Patient) {\n  if (!speaks(patient.language)) throw new Error("unsupported language");\n  return action === "reschedule" ? reschedule(patient) : remind(patient);\n}',
    "src/patients.ts": 'export type Patient = { phone: string; language: string; optedOut: boolean };\nconst languages = new Set(["en", "fr", "es"]);\nexport const speaks = (language: string) => languages.has(language);',
    "src/routes/remind.ts": 'import type { Patient } from "../patients.ts";\nimport { send } from "../notify/send.ts";\nexport const remind = (patient: Patient) => send(patient, "reminder");',
    "src/routes/reschedule.ts": 'import type { Patient } from "../patients.ts";\nimport { deliver } from "../notify/gateway.ts";\nimport { render } from "../notify/templates.ts";\nexport const reschedule = (patient: Patient) =>\n  deliver(patient.phone, render("moved", patient.language));',
    "src/notify/send.ts": 'import type { Patient } from "../patients.ts";\nimport { deliver } from "./gateway.ts";\nimport { type Kind, render } from "./templates.ts";\nexport function send(patient: Patient, kind: Kind) {\n  if (patient.optedOut) return;\n  deliver(patient.phone, render(kind, patient.language));\n}',
    "src/notify/gateway.ts": 'export const outbox: { to: string; body: string }[] = [];\nexport const deliver = (to: string, body: string) => { outbox.push({ to, body }); };',
    "src/notify/templates.ts": 'export type Kind = "reminder" | "moved";\nconst english = { reminder: "Your visit is tomorrow.", moved: "Your visit has moved." };\nconst translated: Record<string, Record<Kind, string>> = {\n  fr: { reminder: "Votre visite est demain.", moved: "Votre visite a changé." },\n  es: { reminder: "Su visita es mañana.", moved: "Su visita ha cambiado." },\n};\nexport const render = (kind: Kind, language: string) => (translated[language] ?? english)[kind];',
    "src/ops/outage.ts": 'import type { Patient } from "../patients.ts";\nimport { deliver } from "../notify/gateway.ts";\nexport const closed = (patients: Patient[]) =>\n  patients.forEach(patient => deliver(patient.phone, "The clinic is closed today."));',
    "src/attempts/reminders.ts": "export const again = (attempts: number) => attempts < 2;",
    "src/attempts/results.ts": "export const again = (attempts: number) => attempts < 5;",
    "scripts/deploy.js": 'const response = await fetch(process.env.DEPLOY_HOOK, { method: "POST" });\nif (!response.ok) process.exit(1);',
    "test/remind.test.ts": 'import assert from "node:assert/strict";\nimport { test } from "node:test";\nimport { remind } from "../src/routes/remind.ts";\ntest("opted-out patients are not texted", () => {\n  const patient = { phone: "555-0100", language: "en", optedOut: true };\n  assert.doesNotThrow(() => remind(patient));\n});',
    "test/templates.test.ts": 'import assert from "node:assert/strict";\nimport { test } from "node:test";\nimport { render } from "../src/notify/templates.ts";\ntest("reminders use the profile language", () => {\n  assert.equal(render("reminder", "en"), "Your visit is tomorrow.");\n  assert.equal(render("reminder", "fr"), "Votre visite est demain.");\n  assert.equal(render("reminder", "es"), "Su visita es mañana.");\n});',
    ".github/workflows/test.yml": "name: Test\non:\n  push:\n    branches: [main]\njobs:\n  unit:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - uses: actions/setup-node@v4\n        with:\n          node-version: 24\n      - run: npm test",
    ".github/workflows/deploy.yml": "name: Deploy\non:\n  workflow_run:\n    workflows: [Test]\n    types: [completed]\n    branches: [main]\njobs:\n  staging:\n    if: github.event.workflow_run.conclusion == 'success'\n    runs-on: ubuntu-latest\n    env:\n      DEPLOY_HOOK: ${{ secrets.STAGING_HOOK }}\n    steps:\n      - uses: actions/checkout@v4\n      - run: npm run deploy\n  production:\n    runs-on: ubuntu-latest\n    env:\n      DEPLOY_HOOK: ${{ secrets.PRODUCTION_HOOK }}\n    steps:\n      - uses: actions/checkout@v4\n      - run: npm run deploy",
}

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("target", type=Path)
    target = parser.parse_args().target.resolve()
    replay.create_target(target, FILES, "repeat")
    print(target, inventory(target)["head"])
