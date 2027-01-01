// Seat h570: one question word for word across runs: its line of each run (road and limit given), in the runs' short form.
// Run: bun example.ts <road> <limit> <run> [<run> ...] [--q=<question id>]   (without --q: the first question whose
// reference keys differ between the first run and the second)
import { readFileSync } from "node:fs";
import { HOME, questions } from "./lib";
const args = process.argv.slice(2);
const wanted = args.find((word) => word.startsWith("--q="))?.slice(4);
const [road, limit, ...names] = args.filter((word) => !word.startsWith("--"));
const load = (name: string) => readFileSync(`${HOME}/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line)).filter((row: any) => row.road === road && row.limit === Number(limit));
const runs = names.map((name) => [name, new Map(load(name).map((row: any) => [row.q, row]))] as const);
const keys = (row: any) => row.res.filter((one: string) => one.startsWith("r:")).map((one: string) => one.slice(0, one.lastIndexOf("@"))).join(",");
let q = wanted;
if (!q) for (const [id, row] of runs[0][1]) { const other = runs[1][1].get(id); if (other && keys(row) !== keys(other) && keys(row).length > 0 && row.res.length < 8) { q = id; break; } }
const question = questions.find((one) => one.id === q);
console.log(`question ${q}: ${JSON.stringify(question?.query)}, road ${road}, limit ${limit}`);
for (const [name, rows] of runs) { const row = rows.get(q!); console.log(`${name}: ${JSON.stringify({ res: row.res, cov: row.cov })}`); }
