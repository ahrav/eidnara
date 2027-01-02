// How long a run of words do two unrelated memories share? The repository's own list of made-up project memories
// (the MEMORIES of packages/e2e-tests/tests/fixture-production-search.test.ts) is taken pair by pair, and the
// longest run of words that a pair has in common is counted (words as the lookback reads them).
// usage: bun shared-runs.ts <checkout>
import { readFileSync } from "node:fs";
import { words } from "../stores.ts";

const source = readFileSync(`${process.argv[2]}/packages/e2e-tests/tests/fixture-production-search.test.ts`, "utf8");
const start = source.indexOf("const MEMORIES");
const end = source.indexOf("];", start);
const memories = [...source.slice(start, end).matchAll(/^\s+"((?:[^"\\]|\\.)*)",?$/gm)].map((match) => JSON.parse(`"${match[1]}"`) as string);

function longestRun(a: string[], b: string[]): number {
    let best = 0;
    let previous = new Array<number>(b.length + 1).fill(0);
    for (let i = 1; i <= a.length; i++) {
        const row = new Array<number>(b.length + 1).fill(0);
        for (let j = 1; j <= b.length; j++) {
            if (a[i - 1] === b[j - 1]) { row[j] = previous[j - 1] + 1; if (row[j] > best) best = row[j]; }
        }
        previous = row;
    }
    return best;
}

const lists = memories.map(words);
const lengths = lists.map((list) => list.length).sort((a, b) => a - b);
const byRun = new Map<number, number>();
let pairs = 0;
let longest: [number, string, string] = [0, "", ""];
for (let i = 0; i < lists.length; i++) {
    for (let j = i + 1; j < lists.length; j++) {
        const run = longestRun(lists[i], lists[j]);
        byRun.set(run, (byRun.get(run) ?? 0) + 1);
        pairs += 1;
        if (run > longest[0]) longest = [run, memories[i], memories[j]];
    }
}
console.log(`${memories.length} memories, ${lengths[0]} to ${lengths.at(-1)} words each (median ${lengths[Math.floor(lengths.length / 2)]}); ${pairs} pairs`);
for (const run of [...byRun.keys()].sort((a, b) => a - b)) console.log(`   longest shared run of ${run} words: ${byRun.get(run)} pairs`);
let atLeast = 0;
const cumulative: string[] = [];
for (const run of [...byRun.keys()].sort((a, b) => b - a)) { atLeast += byRun.get(run)!; cumulative.unshift(`${run}+: ${atLeast}`); }
console.log(`   pairs that share a run of at least N words: ${cumulative.join(", ")}`);
console.log(`   the longest: ${longest[0]} words, between "${longest[1]}" and "${longest[2]}"`);
