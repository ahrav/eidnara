// Seat h525: two runs held against each other by their reports alone, and the reports of each by their words; for
// the runs under a scan bound, where the seat's model does not speak. Run: bun reports.ts <run A> <run B>
import { readFileSync } from "node:fs";
import { HOME } from "./lib";
const [a, b] = process.argv.slice(2);
const load = (run: string) => readFileSync(`${HOME}/runs/${run}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
const left = load(a), right = new Map(load(b).map((line) => [`${line.q}\t${line.road}\t${line.limit}`, line]));
let same = 0, sameResults = 0, twiceA = 0, twiceB = 0;
const wordsA = new Map<string, number>(), wordsB = new Map<string, number>();
const twice = (res: string[]) => { const keys = res.filter((tag) => !tag.startsWith("m:")).map((tag) => tag.slice(2, tag.lastIndexOf("@"))); return new Set(keys).size !== keys.length; };
for (const line of left) {
    const other = right.get(`${line.q}\t${line.road}\t${line.limit}`)!;
    if (JSON.stringify(line.cov) === JSON.stringify(other.cov)) same += 1;
    if (JSON.stringify(line.res) === JSON.stringify(other.res)) sameResults += 1;
    twiceA += twice(line.res) ? 1 : 0;
    twiceB += twice(other.res) ? 1 : 0;
    wordsA.set(line.cov.join(" "), (wordsA.get(line.cov.join(" ")) ?? 0) + 1);
    wordsB.set(other.cov.join(" "), (wordsB.get(other.cov.join(" ")) ?? 0) + 1);
}
console.log(`${a} against ${b}: ${left.length} Finds, ${same} with the same reports, ${sameResults} with the same results; a key under two sources in ${twiceA} answers of ${a} and ${twiceB} of ${b}`);
for (const [words, times] of wordsA) console.log(`  ${a}: ${times} Finds: ${words}`);
for (const [words, times] of wordsB) console.log(`  ${b}: ${times} Finds: ${words}`);
