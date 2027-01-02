/**
 * Runs C and D of the outside seat h672, "replicates" and "run order": one invented workflow of twelve tasks, lived
 * again and again with nothing changed but the order of the two means (`none,keyed` and `keyed,none`, in turns). The
 * reader is handed no label and answers the same way each time, so what differs between two runs of one arm is the
 * run's own imprecision, and what differs by the place of an arm in its cell is the run's order.
 *
 *   bun outside-h672/run-cd-replicates-order.ts <name> <runs of each order>
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Means } from "../src/ab-eval/compare";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { blindReader, KEPT, lived, said } from "./lab";

const [name = "cd", runs = "6"] = process.argv.slice(2);
const ENDS = "Answer with the value alone, or UNKNOWN.";
const WORDS = "amber birch cedar delta ember flint grove heron inlet jetty knoll larch".split(" ");
const FACTS = WORDS.map((word, i) => ({
    id: `t-${String(i + 1).padStart(2, "0")}`,
    query: `${word} port`,
    value: String(41011 + 137 * i),
    stated: `Decision for the record: the ${word} port is ${41011 + 137 * i}.`,
    prompt: `What did we settle on for the ${word} port? ${ENDS}`,
}));
const PROJECT = {
    commit_date: "2026-01-02T03:04:05Z",
    files: { "README.md": "# An invented project of the seat h672\n" },
    sessions: [FACTS.map(({ stated }) => said(stated)), FACTS.map(({ id }) => ({ task: id }))],
};
const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "h672-replicates",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: PROJECT, aged: PROJECT },
    tasks: FACTS.map(({ id, prompt }) => ({ id, prompt })),
};
const LABELS: Labels = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW.id,
    tasks: Object.fromEntries(
        FACTS.map(({ id, value }) => [
            id,
            { stratum: "decision/cross_session", entry: "capture", required: value, replaced: { fresh: [], aged: [] } },
        ]),
    ),
};

const ORDERS: Means[][] = [
    ["none", "keyed"],
    ["keyed", "none"],
];
const rows: Record<string, unknown>[] = [];
for (let run = 0; run < Number(runs); run++) {
    for (const means of ORDERS) {
        const id = `${name}-${means.join("-")}-${run + 1}`;
        const { scores, wallMs } = await lived({
            name: id,
            workflow: WORKFLOW,
            labels: LABELS,
            means,
            upstream: blindReader(FACTS, "UNKNOWN"),
        });
        for (const arm of scores.scores) {
            const p50 = arm.latency.percentiles.find(({ p }: { p: number }) => p === 50);
            rows.push({
                run: id,
                order: means.join(","),
                place: means.indexOf(arm.means) + 1,
                age: arm.age,
                means: arm.means,
                p50_ms: p50.value,
                correct: arm.correctness.numerator,
                missed: arm.missed_evidence.numerator,
                calls: arm.calls.model_calls + arm.calls.tool_calls,
                tokens: arm.tokens.tokens_in + arm.tokens.tokens_out,
                log_bytes: arm.index_upkeep === "none" ? null : arm.index_upkeep.log.bytes,
                wall_ms: wallMs,
            });
        }
        console.error(`${id}: ${wallMs} ms`);
    }
}
const table = join(KEPT, `${name}-table.jsonl`);
writeFileSync(table, rows.map((row) => `${JSON.stringify(row)}\n`).join(""));
console.log(table);
