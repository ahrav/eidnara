/**
 * Reads what the runs of `run-e-opencode.ts` kept and prints three tables: how far the runs of one arm in one order
 * differ (replicates), what the place of an arm in its cell moves (run order), and the time that each arm was given
 * between two tasks and in all (time as lived).
 *
 *   bun outside-h672/analyze-e.ts <name>
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { KEPT } from "./lab";

const [name = "e"] = process.argv.slice(2);
type Row = Record<string, any>;
const rows: Row[] = readFileSync(join(KEPT, `${name}-table.jsonl`), "utf8").trim().split("\n").map((line) => JSON.parse(line));
const MEANS = ["none", "keyed", "eidnara", "eidnara_off"];
const AGES = ["fresh", "aged"];
const direction = (row: Row) => (row.order.startsWith("none") ? "forward" : "backward");
const of = (age: string, means: string, way?: string) =>
    rows.filter((row) => row.age === age && row.means === means && (!way || direction(row) === way));
const FIGURES = ["p50_ms", "p95_ms", "correct", "missed", "stale", "duplicates", "calls", "tokens", "upkeep_tokens", "store_bytes", "processor_ms", "product_calls", "arm_ms"];
const span = (values: any[]) => {
    const distinct = [...new Set(values.map((value) => JSON.stringify(value)))];
    if (distinct.length === 1) return String(values[0]);
    if (values.every((value) => typeof value === "number")) return `${Math.min(...values)}..${Math.max(...values)}`;
    return distinct.join(" | ");
};
const median = (values: number[]) => {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted.length % 2 ? sorted[(sorted.length - 1) / 2] : ((sorted[sorted.length / 2 - 1] as number) + (sorted[sorted.length / 2] as number)) / 2;
};

console.log(`## Replicates: each figure over the runs of one arm (${rows.length / 8} runs, both orders together)\n`);
console.log(`| age | means | ${FIGURES.join(" | ")} |`);
console.log(`| --- | --- | ${FIGURES.map(() => "---").join(" | ")} |`);
for (const age of AGES)
    for (const means of MEANS) {
        const arm = of(age, means);
        console.log(`| ${age} | ${means} | ${FIGURES.map((figure) => span(arm.map((row) => row[figure]))).join(" | ")} |`);
    }

console.log("\n## Run order: the median over the runs of each order, and the spread inside each order\n");
console.log("| age | means | place forward / backward | p50_ms forward (spread) | p50_ms backward (spread) | arm_ms forward | arm_ms backward | processor_ms forward | processor_ms backward |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const age of AGES)
    for (const means of MEANS) {
        const [forward, backward] = ["forward", "backward"].map((way) => of(age, means, way)) as [Row[], Row[]];
        if (!forward.length || !backward.length) continue;
        const cell = (arm: Row[], figure: string) => {
            const values = arm.map((row) => row[figure]).filter((value) => typeof value === "number");
            return values.length ? `${median(values)} (${span(values)})` : "none";
        };
        console.log(
            `| ${age} | ${means} | ${forward[0]?.place} / ${backward[0]?.place} | ${cell(forward, "p50_ms")} | ${cell(backward, "p50_ms")} | ${cell(forward, "arm_ms")} | ${cell(backward, "arm_ms")} | ${cell(forward, "processor_ms")} | ${cell(backward, "processor_ms")} |`,
        );
    }

console.log("\n## Differences inside a cell, run by run: the figure of the first means less that of the second\n");
const PAIRS = [
    ["eidnara", "eidnara_off"],
    ["eidnara_off", "none"],
    ["eidnara", "none"],
    ["eidnara", "keyed"],
];
console.log("| age | difference | p50_ms by run | sign changes | store_bytes by run | tokens by run |");
console.log("| --- | --- | --- | --- | --- | --- |");
const runs = [...new Set(rows.map((row) => row.run))];
for (const age of AGES)
    for (const [a, b] of PAIRS) {
        const diff = (figure: string) =>
            runs.map((run) => {
                const at = (means: string) => rows.find((row) => row.run === run && row.age === age && row.means === means)?.[figure];
                return typeof at(a as string) === "number" && typeof at(b as string) === "number" ? at(a as string) - at(b as string) : null;
            });
        const p50 = diff("p50_ms") as number[];
        const signs = new Set(p50.map((value) => Math.sign(value)));
        console.log(`| ${age} | ${a} less ${b} | ${p50.join(", ")} | ${signs.size > 1 ? "yes" : "no"} | ${diff("store_bytes").join(", ")} | ${diff("tokens").join(", ")} |`);
    }

console.log("\n## Time as lived: milliseconds from one task's first request to the next task's, and the arm's whole time\n");
console.log("| age | means | between tasks, by run (median of the gaps) | arm_ms by run |");
console.log("| --- | --- | --- | --- |");
for (const age of AGES)
    for (const means of MEANS) {
        const gaps: number[] = [];
        for (const run of runs) {
            const times: { arm: string; place: number; ended_ms: number; lasted_ms: number }[] = JSON.parse(readFileSync(join(KEPT, run, "arm-times.json"), "utf8"));
            const arm = times.find((at) => at.arm.endsWith(`-${age}-${means}`));
            if (!arm) continue;
            const calls: { t_ms: number; caller: string; offers: string }[] = readFileSync(join(KEPT, run, "timeline.jsonl"), "utf8")
                .trim()
                .split("\n")
                .map((line) => JSON.parse(line));
            // The timeline counts from the driver's start and the arms' ends from the manifest; the first call of the run stands between them.
            const inArm = calls.filter((call) => call.caller === "main" && call.offers === means);
            // The arm of this age is the first or the second block of such calls in the run.
            const blocks: (typeof inArm)[] = [];
            for (const call of inArm) {
                const last = blocks.at(-1);
                if (last && call.t_ms - (last.at(-1)?.t_ms ?? 0) < 5_000) last.push(call);
                else blocks.push([call]);
            }
            const block = blocks[AGES.indexOf(age)] ?? [];
            const per = means === "keyed" ? 2 : 1;
            const starts = block.filter((_, i) => i % per === 0).map((call) => call.t_ms);
            const between = starts.slice(1).map((start, i) => start - (starts[i] as number));
            if (between.length) gaps.push(median(between) as number);
        }
        console.log(`| ${age} | ${means} | ${gaps.join(", ")} | ${of(age, means).map((row) => row.arm_ms).join(", ")} |`);
    }
