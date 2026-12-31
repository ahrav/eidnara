#!/usr/bin/env bun
// Prints one row for each sequence of the records of h468-repeat.ts (the files given, each a <sequence>.json): how many
// of its runs met the statement, each run that did not with what the four readers held (the second harness's block /
// the first harness's block behind the correction / the tool mode's Read / the task's second start), and each run whose
// task printed a result at its first start.
//
//     bun table.ts <record file>...
import { readFileSync } from "node:fs";
import { basename, dirname } from "node:path";

interface Start { did: string; status: number | null; told?: string; summary?: string; said?: string[] }
interface Reading {
    run: { first: string; place: string; noun: string; decision: string; correction: string; state: string };
    begun: Start; resumed: Start;
}
interface Verdict { met: boolean; given: string[]; behind: string[]; found: string[] }
const value = (text: string) => text.split(" ").at(-1)?.replace(/\.$/, "") ?? "";
const start = ({ did, status, told, summary }: Start) =>
    did === "result" ? `${value(summary ?? "")} \`${told}\`` : did === "half way" ? "half way" : `ended with ${status}`;
let runs = 0;
let met = 0;
console.log("| sequence | records | met | runs not met: second harness / first harness behind the correction / Read / task's second start | first start of the task, where it was not stopped half way |");
console.log("| --- | --- | --- | --- | --- |");
for (const file of process.argv.slice(2)) {
    const { sequence, readings, verdicts, fault } = JSON.parse(readFileSync(file, "utf8")) as {
        sequence: string; readings: Reading[]; verdicts: Verdict[]; fault?: string;
    };
    const unmet: string[] = [];
    const firsts: string[] = [];
    readings.forEach(({ run, begun, resumed }, at) => {
        const verdict = verdicts[at] as Verdict;
        runs += 1;
        if (verdict.met) met += 1;
        const who = `run ${at + 1} (${run.first === "Pi" ? "Pi" : "OC"} ${run.place} ${value(run.decision)}>${value(run.correction)})`;
        if (!verdict.met)
            unmet.push(`${who}: [${verdict.given}] / [${verdict.behind}] / [${verdict.found}] / ${start(resumed)}`);
        if (begun.did !== "half way") firsts.push(`run ${at + 1}: ${start(begun)}`);
    });
    if (fault) unmet.push(`ended at run ${readings.length + 1} with a fault`);
    const count = verdicts.filter((verdict) => verdict.met).length;
    console.log(
        `| ${sequence} | ${basename(dirname(file))} | ${count} of ${readings.length} | ${unmet.join("; ") || "none"} | ${firsts.join("; ") || "none"} |`,
    );
}
console.log(`\n${met} of ${runs} runs met`);
