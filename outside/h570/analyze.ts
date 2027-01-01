// Seat h570: the table of a set of runs. Each run's Finds, road by road, held against the answers that the level index
// gave to the same question at the same limit on the tip (the oracle run, road `plain`): the words of the index's
// report, the answers whose references are the oracle's, those that lack a reference the oracle gives, those that hold
// a reference the oracle does not give (another key, or the key at an earlier revision), what the probe read, and the
// times.
// Run: bun analyze.ts <oracle run> <run> [<run> ...]      (names of runs/<name>.jsonl; `name:label` gives a label)
import { readFileSync } from "node:fs";
import { HOME, MARK_KEY } from "./lib";

type Row = { q: string; road: string; limit: number; bytes: number; ms: number; res: string[]; cov: string[] };
function load(name: string): { head: any; rows: Row[] } {
    const lines = readFileSync(`${HOME}/runs/${name}.jsonl`, "utf8").trim().split("\n");
    return { head: JSON.parse(lines[0]), rows: lines.slice(1).map((line) => JSON.parse(line)) };
}
// The references of an answer, the mark aside: it is the host's word on its index and no record of its system.
const isMark = (one: string) => one.startsWith(`r:${MARK_KEY}@`);
const refs = (row: Row) => row.res.filter((one) => one.startsWith("r:") && !isMark(one));
const [oracleSpec, ...names] = process.argv.slice(2);
const [oracleName, oracleRoad = "plain"] = oracleSpec.split("/");
const oracle = new Map<string, Row>();
for (const row of load(oracleName).rows) if (row.road === oracleRoad) oracle.set(`${row.q}|${row.limit}`, row);
const quant = (values: number[], at: number) => [...values].sort((a, b) => a - b)[Math.min(values.length - 1, Math.floor(values.length * at))];
console.log(`The oracle: run \`${oracleName}\`, road \`${oracleRoad}\`, ${oracle.size} Finds; the mark itself is left out of every comparison and counted by itself.\n`);
console.log("| run | road | Finds | the index's report | the same records as the level index gives, in its order | of these, a record at another revision | lack one that it gives | hold one that it does not give | with a reference in the level answer | the mark is a result | the probe read | median ms | 95th ms | bytes a Find |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const entry of names) {
    const [name, label] = entry.split(":");
    const { rows } = load(name);
    const roads = [...new Set(rows.map((row) => row.road))];
    for (const road of roads) {
        const mine = rows.filter((row) => row.road === road);
        const words: Record<string, number> = {};
        const read: Record<string, number> = {};
        let equal = 0, lack = 0, extra = 0, compared = 0, withRefs = 0, marks = 0, older = 0;
        for (const row of mine) {
            const report = row.cov.find((one) => one.startsWith("host_references:")) ?? "host_references:(none)";
            const word = report.split(":").slice(1).filter((part) => part !== "").join(", ");
            words[word] = (words[word] ?? 0) + 1;
            if (road === "probe" || road === "read") {
                const mark = row.res.find((one) => one.startsWith(`r:${MARK_KEY}@`));
                const at = mark ? mark.slice(mark.lastIndexOf("@") + 1) : "no mark";
                read[at] = (read[at] ?? 0) + 1;
                continue;
            }
            if (row.res.some(isMark)) marks += 1;
            const want = oracle.get(`${row.q}|${row.limit}`);
            if (!want) continue;
            compared += 1;
            // A record is compared by its key: the contract asks for no new hand-in where a revision alone is new.
            const key = (one: string) => one.slice(0, one.lastIndexOf("@"));
            const a = refs(row).map(key), b = refs(want).map(key);
            if (b.length > 0) withRefs += 1;
            const same = a.length === b.length && a.every((one, at) => one === b[at]);
            if (same) equal += 1;
            if (same && refs(row).some((one, at) => one !== refs(want)[at])) older += 1;
            if (b.some((one) => !a.includes(one))) lack += 1;
            if (a.some((one) => !b.includes(one))) extra += 1;
        }
        const times = mine.map((row) => row.ms);
        const bytes = Math.round(mine.reduce((sum, row) => sum + row.bytes, 0) / mine.length);
        const list = (counts: Record<string, number>) => Object.entries(counts).sort((x, y) => y[1] - x[1]).map(([word, n]) => `${word}: ${n}`).join("; ");
        const cmp = road === "probe" || road === "read" ? ["-", "-", "-", "-", "-", "-"] : [`${equal} of ${compared}`, `${older}`, `${lack}`, `${extra}`, `${withRefs}`, `${marks}`];
        console.log(`| ${label ?? name} | ${road} | ${mine.length} | ${list(words)} | ${cmp.join(" | ")} | ${road === "probe" || road === "read" ? list(read) : "-"} | ${quant(times, 0.5).toFixed(2)} | ${quant(times, 0.95).toFixed(2)} | ${bytes} |`);
    }
}
