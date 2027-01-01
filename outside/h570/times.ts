// Seat h570: the times of the series, run by run and road by road: the median and the 95th of a Find's milliseconds.
// Run: bun times.ts <run> [<run> ...]
import { readFileSync } from "node:fs";
import { HOME } from "./lib";
const quant = (values: number[], at: number) => [...values].sort((a, b) => a - b)[Math.min(values.length - 1, Math.floor(values.length * at))];
console.log("| run | road | Finds | median ms | 95th ms | mean ms | bytes a Find |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const name of process.argv.slice(2)) {
    const rows = readFileSync(`${HOME}/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
    for (const road of [...new Set(rows.map((row: any) => row.road))]) {
        const mine = rows.filter((row: any) => row.road === road);
        const ms = mine.map((row: any) => row.ms);
        const mean = ms.reduce((sum: number, one: number) => sum + one, 0) / ms.length;
        const bytes = Math.round(mine.reduce((sum: number, row: any) => sum + row.bytes, 0) / mine.length);
        console.log(`| ${name} | ${road} | ${mine.length} | ${quant(ms, 0.5).toFixed(3)} | ${quant(ms, 0.95).toFixed(3)} | ${mean.toFixed(3)} | ${bytes} |`);
    }
}
