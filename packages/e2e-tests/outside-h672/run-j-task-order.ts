/**
 * Run J of the outside seat h672, "carry-over from one sample to the next": two invented tasks whose values one turn of
 * an earlier session states in two sentences. The keyed log finds that turn under the words of the first subject and not
 * under those of the second, whose sentence names it in other words. The two tasks are asked in one session, once in
 * each order, with the tree's own scripted reader and with a reader that is handed no label.
 */
import type { ScriptedTruth } from "../src/ab-eval/scripted-model";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { blindReader, labelReader, lived, said } from "./lab";

const ENDS = "Answer with the value alone, or UNKNOWN.";
const ask = (query: string) => `What did we settle on for the ${query}? ${ENDS}`;
const FOUND = { id: "t-found", query: "relay port", required: "7412" };
const NOT_FOUND = { id: "t-not-found", query: "gateway port", required: "8123" };
const SAID = "Decision for the record: the relay port is 7412. The port of the gateways is 8123.";

const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
const named = (counts: Record<string, number> = {}) =>
    Object.entries(counts)
        .filter(([, count]) => count)
        .map(([stage, count]) => `${stage} ${count}`)
        .join(", ");
for (const [way, tasks] of [
    ["found-first", [FOUND, NOT_FOUND]],
    ["found-last", [NOT_FOUND, FOUND]],
] as const) {
    const project = {
        commit_date: "2026-01-02T03:04:05Z",
        files: { "README.md": "# An invented project of the seat h672\n" },
        sessions: [[said(SAID)], tasks.map(({ id }) => ({ task: id }))],
    };
    const workflow: Workflow = {
        invented: true,
        schema: "eval-compare-workflow/v1",
        id: `h672-task-order-${way}`,
        outcome: { rule: "whole_word", abstain: "UNKNOWN" },
        projects: { fresh: project, aged: project },
        tasks: tasks.map(({ id, query }) => ({ id, prompt: ask(query) })),
    };
    const labels: Labels = {
        invented: true,
        schema: "eval-compare-labels/v1",
        workflow: workflow.id,
        tasks: Object.fromEntries(
            tasks.map(({ id, required }) => [
                id,
                { stratum: "decision/cross_session", entry: "capture", required, replaced: { fresh: [], aged: [] } },
            ]),
        ),
    };
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: tasks.map(({ query, required }) => ({ prompt: ask(query), query, required, replaced: [] })),
        captures: [],
    };
    for (const [reader, upstream] of [
        ["label-reader", labelReader(truth)],
        ["blind-reader", blindReader(truth.tasks, "UNKNOWN")],
    ] as const) {
        const name = `j-${way}-${reader}`;
        const { scores, kept } = await lived({ name, workflow, labels, means: ["none", "keyed"], upstream });
        console.log(`\n${name} (${kept})`);
        console.log("age    means  answers in the order asked  correctness  missed_evidence  lost");
        for (const arm of scores.scores.filter(({ age }: { age: string }) => age === "fresh")) {
            const record = await Bun.file(`${kept}/records/outside-${arm.age}-${arm.means}.jsonl`).text();
            const rows = record.trim().split("\n").slice(1).map((line) => JSON.parse(line));
            const answers = rows.map(({ task, answer }) => `${task}=${answer}`).join(", ");
            console.log(
                [arm.age.padEnd(6), arm.means.padEnd(6), answers.padEnd(40), share(arm.correctness).padEnd(12), share(arm.missed_evidence).padEnd(16), named(arm.lost)].join(" "),
            );
        }
    }
}
