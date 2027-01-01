// Seat h525: holds two runs against each other Find by Find: the same question, road and limit must have the same
// results and the same reports. Run: bun same.ts <run A> <run B> [road,road,...]
import { readFileSync } from "node:fs";
import { HOME } from "./lib";
const [a, b, only] = process.argv.slice(2);
const load = (run: string) => readFileSync(`${HOME}/runs/${run}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
const roads = only?.split(",");
const left = load(a).filter((line) => !roads || roads.includes(line.road));
const right = new Map(load(b).map((line) => [`${line.q}\t${line.road}\t${line.limit}`, line]));
let equal = 0, differ = 0, missing = 0;
const first: string[] = [];
for (const line of left) {
    const other = right.get(`${line.q}\t${line.road}\t${line.limit}`);
    if (!other) { missing += 1; continue; }
    if (JSON.stringify(line.res) === JSON.stringify(other.res) && JSON.stringify(line.cov) === JSON.stringify(other.cov)) equal += 1;
    else { differ += 1; if (first.length < 2) first.push(`${line.q} ${line.road} ${line.limit}: ${line.res.join(" ")} | ${other.res.join(" ")}`); }
}
console.log(`${a} against ${b}${roads ? ` (${roads.join(", ")})` : ""}: ${left.length} Finds, ${equal} with the same results and reports, ${differ} with others, ${missing} not in ${b}`);
for (const line of first) console.log(`  first: ${line.slice(0, 400)}`);
