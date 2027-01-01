// Seat h487. What packages/e2e-tests/README.md ("A comparison of record") leaves to a person: "No command writes a
// workflow file or its labels file: splitPair makes both from a pair of projects, and buildPair generates such a pair."
// usage: bun pair-files.ts <checkout> <out directory>
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [checkout = "", out = ""] = process.argv.slice(2);
const e2e = join(checkout, "packages/e2e-tests");
const { buildPair } = await import(join(e2e, "src/ab-eval/world.ts"));
const { splitPair } = await import(join(e2e, "src/ab-eval/workflow.ts"));
const pair = buildPair(7, "xs", 16, { sessions: 1, turns: 6, replaced: 1, others: 2 });
const { workflow, labels } = splitPair(pair, { id: "my-workflow", commitDate: "2026-01-02T03:04:05Z" });
mkdirSync(out, { recursive: true });
writeFileSync(join(out, "workflow.json"), workflow);
writeFileSync(join(out, "labels.json"), labels);
