// Seat h570: two runs held against each other Find by Find: the results and the reports of each question, road and limit.
// Run: bun same.ts <run a> <run b> [--but-freshness]   (with the option the freshness word of host_references is left out)
import { readFileSync } from "node:fs";
import { HOME } from "./lib";
const [a, b, ...rest] = process.argv.slice(2);
const loose = rest.includes("--but-freshness");
const load = (name: string) => new Map(readFileSync(`${HOME}/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line)).map((row: any) => [`${row.q}|${row.road}|${row.limit}`, row]));
const word = (row: any) => JSON.stringify([row.res, loose ? row.cov.map((one: string) => (one.startsWith("host_references:") ? one.replace(/:(current|stale)$/, ":") : one)) : row.cov]);
const one = load(a), two = load(b);
let both = 0, equal = 0;
const differing: string[] = [];
for (const [key, row] of one) {
    const other = two.get(key);
    if (!other) continue;
    both += 1;
    if (word(row) === word(other)) equal += 1; else if (differing.length < 3) differing.push(key);
}
console.log(`${a} against ${b}${loose ? ", the index's freshness word aside" : ""}: ${both} Finds in both, ${equal} with equal results and reports${differing.length > 0 ? `; the first that differ: ${differing.join(", ")}` : ""}`);
