// Seat h525: the times of the runs of series-time.sh, by limit: the median and the 95th of each run, the spread of
// the tip's gateway against itself (its two runs of a round), and the prototype's runs against the tip's of the round.
// Run: bun times.ts <rounds>
import { readFileSync } from "node:fs";
import { HOME } from "./lib";
const rounds = Number(process.argv[2] ?? "3");
const load = (run: string) => readFileSync(`${HOME}/runs/${run}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
const quantile = (values: number[], q: number) => { const sorted = [...values].sort((a, b) => a - b); return sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))]; };
const pct = (a: number, b: number) => `${(((a - b) / b) * 100).toFixed(1)}%`;
console.log("| round | limit | tip a median | tip b median | tip a against b | prototype a median | prototype b median | prototype against the tip's mean | tip a 95th | tip b 95th | prototype a 95th | prototype b 95th |");
console.log("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
for (let r = 1; r <= rounds; r++) {
    const runs = Object.fromEntries(["tip-a", "proto-a", "proto-b", "tip-b"].map((name) => [name, load(`time-${r}-${name}`)]));
    for (const limit of [10, 32]) {
        const of = (name: string, q: number) => quantile(runs[name].filter((line: any) => line.limit === limit).map((line: any) => line.ms), q);
        const tip = (of("tip-a", 0.5) + of("tip-b", 0.5)) / 2, proto = (of("proto-a", 0.5) + of("proto-b", 0.5)) / 2;
        console.log(`| ${r} | ${limit} | ${of("tip-a", 0.5).toFixed(2)} | ${of("tip-b", 0.5).toFixed(2)} | ${pct(of("tip-a", 0.5), of("tip-b", 0.5))} | ${of("proto-a", 0.5).toFixed(2)} | ${of("proto-b", 0.5).toFixed(2)} | ${pct(proto, tip)} | ${of("tip-a", 0.95).toFixed(2)} | ${of("tip-b", 0.95).toFixed(2)} | ${of("proto-a", 0.95).toFixed(2)} | ${of("proto-b", 0.95).toFixed(2)} |`);
    }
}
