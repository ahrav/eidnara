/**
 * A prototype of the outside seat h672 for replicates: scores several runs of one comparison with the tree's own
 * `eval_runner compare-score` under one thresholds file, and gives each bound the word that all of the runs prove: `met`
 * where every run keeps it, `not_met` where every run is past it, and `not_measured` where two runs of the same arms
 * say two things. It prints each run's word beside that, and for each arm the span of each cost figure over the runs.
 *
 *   bun outside-h672/spread.ts <labels> <thresholds> <kept run directory>...
 */
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { RUNNER, room } from "./lab";

const [labels = "", thresholds = "", ...runs] = process.argv.slice(2);
if (runs.length < 2) throw new Error("usage: spread.ts <labels> <thresholds> <run directory> <run directory>...");
const scratch = mkdtempSync(join(room(), "spread-"));
const scored = runs.map((run, i) => {
    const out = join(scratch, `scores-${i}.json`);
    const words = ["compare-score", "--run", join(run, "records"), "--labels", labels, "--thresholds", thresholds, "--out", out];
    const done = spawnSync(RUNNER, words, { encoding: "utf8" });
    if (done.status !== 0) throw new Error(`${run}: ${done.stderr}`);
    return JSON.parse(readFileSync(out, "utf8"));
});

console.log(`| bound | ${runs.map((_, i) => `run ${i + 1}`).join(" | ")} | all runs together |`);
console.log(`| --- | ${runs.map(() => "---").join(" | ")} | --- |`);
for (const section of ["quality", "cost"]) {
    for (const key of Object.keys(scored[0].verdicts[section])) {
        const words: string[] = scored.map((scores) => scores.verdicts[section][key]);
        const together = words.every((word) => word === words[0]) ? words[0] : "not_measured (the runs disagree)";
        console.log(`| ${key} | ${words.join(" | ")} | ${together} |`);
    }
}

const span = (values: number[]) => (Math.min(...values) === Math.max(...values) ? String(values[0]) : `${Math.min(...values)}..${Math.max(...values)}`);
console.log("\n| age | means | latency p50, ms | tokens | calls | store bytes, three files | store bytes, file alone |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const first of scored[0].scores) {
    const arms = scored.map((scores) => scores.scores.find((arm: any) => arm.age === first.age && arm.means === first.means));
    const p50 = arms.map((arm) => arm.latency.percentiles.find((at: { p: number }) => at.p === 50).value);
    const tokens = arms.map((arm) => arm.tokens.tokens_in + arm.tokens.tokens_out);
    const calls = arms.map((arm) => arm.calls.model_calls + arm.calls.tool_calls);
    const store = arms.map((arm) => arm.index_upkeep?.index?.store).filter(Boolean);
    const three = store.map(({ file, wal, shm }) => file + wal + shm);
    const file = store.map(({ file }) => file);
    console.log(
        `| ${first.age} | ${first.means} | ${span(p50)} | ${span(tokens)} | ${span(calls)} | ${three.length ? span(three) : "none"} | ${file.length ? span(file) : "none"} |`,
    );
}
