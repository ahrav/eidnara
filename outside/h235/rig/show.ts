// Seat h235: prints a cell's record in short: bun show.ts <cell> [from]
import { readFileSync } from "node:fs";
const [cell, from = "0"] = process.argv.slice(2);
const o = JSON.parse(readFileSync(`/data/tsw/tmp/h235.Wg71PQ/out/${cell}.json`, "utf8")) as { steps: Array<Record<string, unknown>> };
for (const s of o.steps.slice(Number(from))) {
    console.log(`## ${s.step} | ${s.at} | ${String(s.answered ?? s.said ?? s.forked ?? "").slice(0, 260).replace(/\n/g, " ")}`);
    if (s.toldAtOpen) console.log(`   told at open: ${JSON.stringify(s.toldAtOpen).slice(0, 500)}`);
    for (const c of (s.calls as string[] | undefined) ?? []) console.log(`     ${String(c).slice(0, 210)}`);
    for (const c of (s.summarizerCalls as string[] | undefined) ?? []) console.log(`     SUM ${String(c).slice(0, 700)}`);
    if (s.foldedAtTurn !== undefined) console.log(`   folded at turn ${s.foldedAtTurn}`);
    if (Array.isArray(s.toldUnasked) && s.toldUnasked.length > 0) console.log(`   told: ${JSON.stringify(s.toldUnasked).slice(0, 700)}`);
}
console.log(`steps: ${o.steps.length}`);
