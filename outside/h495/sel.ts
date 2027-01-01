// Seat h495: the time of the service's selection in a run's roads that measure it (`doc`: the driver's scan;
// `sqldoc`: the SQLite statement), by limit: the median and the 95th, and the road's whole time.
// Run: bun sel.ts <run> [<its repeat>]
import { readFileSync } from "node:fs";
const names = process.argv.slice(2);
const quantile = (values: number[], q: number) => [...values].sort((a, b) => a - b)[Math.min(values.length - 1, Math.floor(q * values.length))];
console.log("| run | road | limit | questions | selection ms, median | 95th | the road ms, median | 95th |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const name of names) {
    const lines = readFileSync(`/home/tsw/research/outside/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
    const cells = new Map<string, { sel: number[]; ms: number[] }>();
    for (const step of lines) {
        if (step.step !== "road" || step.sel === undefined) continue;
        const cell = cells.get(`${step.road} | ${step.limit}`) ?? { sel: [], ms: [] };
        cell.sel.push(step.sel);
        cell.ms.push(step.ms);
        cells.set(`${step.road} | ${step.limit}`, cell);
    }
    for (const [cell, { sel, ms }] of cells) console.log(`| ${name} | ${cell} | ${sel.length} | ${quantile(sel, 0.5).toFixed(2)} | ${quantile(sel, 0.95).toFixed(2)} | ${quantile(ms, 0.5).toFixed(2)} | ${quantile(ms, 0.95).toFixed(2)} |`);
}
