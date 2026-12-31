#!/usr/bin/env bun
// Prints one row for each sequence of the records of h468-repeat.ts (the files <sequence>.json of the directories given):
// for each run, who was first and where, the two values, and what the four readers held. A cell reads
// `<first> <place> <decision>><correction>: <second harness's block> / <first harness's block behind the correction> /
// <tool mode's Read> / <task's second start>`; `met` stands where all four are as the statement asks.
//
//     bun table.ts <records directory>...
import { readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

interface Start { did: string; status: number | null; told?: string; summary?: string }
interface Reading {
    run: { first: string; place: string; noun: string; decision: string; correction: string; state: string };
    begun: Start; resumed: Start;
}
interface Verdict { met: boolean; unmet: string[]; notes: string[]; given: string[]; behind: string[]; found: string[] }
const value = (text: string) => text.split(" ").at(-1)?.replace(/\.$/, "") ?? "";
const start = ({ did, status, told, summary }: Start) =>
    did === "result" ? `${value(summary ?? "")} \`${told}\`` : did === "half way" ? "half way" : `failed (${status})`;
let runs = 0;
let met = 0;
console.log("| sequence | records | run 1 | run 2 | run 3 | run 4 | met |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const dir of process.argv.slice(2))
    for (const name of readdirSync(dir).filter((file) => file.endsWith(".json")).sort()) {
        const { sequence, readings, verdicts, fault } = JSON.parse(readFileSync(join(dir, name), "utf8")) as {
            sequence: string; readings: Reading[]; verdicts: Verdict[]; fault?: string;
        };
        const cells = readings.map(({ run, begun, resumed }, at) => {
            const verdict = verdicts[at] as Verdict;
            runs += 1;
            if (verdict.met) met += 1;
            const who = `${run.first === "Pi" ? "Pi" : "OC"} ${run.place} ${value(run.decision)}>${value(run.correction)}`;
            const first = begun.did === "half way" ? "" : `; first start: ${start(begun)}`;
            const held = `${verdict.given} / ${verdict.behind} / ${verdict.found} / ${start(resumed)}`;
            return verdict.met ? `${who}: met${first}` : `${who}: NOT MET: ${held}${first}`;
        });
        while (cells.length < 4) cells.push(fault ? "ended with a fault" : "");
        const count = verdicts.filter((verdict) => verdict.met).length;
        console.log(`| ${sequence} | ${basename(dir)} | ${cells.join(" | ")} | ${count} of ${readings.length} |`);
    }
console.log(`\n${met} of ${runs} runs met`);
