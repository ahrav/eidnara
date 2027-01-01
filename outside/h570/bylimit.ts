// Seat h570: the median time of a road by limit in a run.
import { readFileSync } from "node:fs";
import { HOME } from "./lib";
const med = (values: number[]) => [...values].sort((a, b) => a - b)[values.length >> 1];
for (const name of process.argv.slice(2)) {
    const rows = readFileSync(`${HOME}/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
    const cells: Record<string, number[]> = {};
    for (const row of rows) (cells[`${row.road}@${row.limit}`] ??= []).push(row.ms);
    console.log(`${name}: ${Object.entries(cells).map(([cell, ms]) => `${cell} ${med(ms).toFixed(2)} ms`).join(", ")}`);
}
