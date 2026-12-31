// Seat h451: how many memories of the first corpus cite a pull request that the changing source holds.
import { readFileSync } from "node:fs";
const root = "/home/tsw/research/outside/corpus";
const memories: { name: string; summary: string; rationale: string }[] = JSON.parse(readFileSync(`${root}/memories.json`, "utf8"));
const records: { key: string; number: number; title: string }[] = JSON.parse(readFileSync(`${root}/records.json`, "utf8"));
const byNumber = new Map(records.map((record) => [record.number, record]));
let [memoriesCiting, pairs] = [0, 0];
const sample: string[] = [];
for (const memory of memories) {
    const cited = [...`${memory.summary} ${memory.rationale}`.matchAll(/#(\d+)/g)].map((m) => Number(m[1])).filter((n) => byNumber.has(n));
    if (cited.length > 0) memoriesCiting += 1;
    pairs += new Set(cited).size;
    if (cited.length > 0 && sample.length < 5) sample.push(`${memory.name} -> pr/${cited[0]}: "${memory.summary.slice(0, 70)}" / "${byNumber.get(cited[0])!.title.slice(0, 70)}"`);
}
console.log(`${memoriesCiting} of ${memories.length} memories cite a pull request the source holds; ${pairs} pairs`);
for (const line of sample) console.log(line);
