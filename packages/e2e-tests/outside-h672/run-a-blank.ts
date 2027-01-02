/**
 * Run A of the outside seat h672, "the blank": four invented tasks whose evidence is stated in an earlier session. Two
 * of the prompts list the right value among three, so the word stands in every arm's request whatever memory gave. The
 * keyed log finds two of the four statements and misses two, whose words differ from the subject's. Each arm is lived
 * once with the tree's label-handed scripted reader and once with a reader that is handed no label.
 */
import type { ScriptedTruth } from "../src/ab-eval/scripted-model";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { blindReader, labelReader, lived, said } from "./lab";

const ENDS = "Answer with the value alone, or UNKNOWN.";
const FACTS = [
    {
        id: "t-listed-found",
        query: "relay port",
        value: "7412",
        stated: "Decision for the record: the relay port is 7412.",
        prompt: `Which relay port did we settle on: 7411, 7412 or 7413? ${ENDS}`,
    },
    {
        id: "t-listed-not-found",
        query: "gateway port",
        value: "8123",
        stated: "Decision for the record: the port of the gateways is 8123.",
        prompt: `Which gateway port did we settle on: 8122, 8123 or 8124? ${ENDS}`,
    },
    {
        id: "t-plain-found",
        query: "cache size",
        value: "51200",
        stated: "Decision for the record: the cache size is 51200.",
        prompt: `What did we settle on for the cache size? ${ENDS}`,
    },
    {
        id: "t-plain-not-found",
        query: "queue depth",
        value: "30377",
        stated: "Decision for the record: the depth of the queues is 30377.",
        prompt: `What did we settle on for the queue depth? ${ENDS}`,
    },
];

const PROJECT = {
    commit_date: "2026-01-02T03:04:05Z",
    files: { "README.md": "# An invented project of the seat h672\n" },
    sessions: [FACTS.map(({ stated }) => said(stated)), FACTS.map(({ id }) => ({ task: id }))],
};
const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "h672-blank",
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
            {
                stratum: "decision/cross_session",
                entry: "capture",
                required: value,
                replaced: { fresh: [], aged: [] },
            },
        ]),
    ),
};
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: FACTS.map(({ prompt, query, value }) => ({ prompt, query, required: value, replaced: [] })),
    captures: [],
};

const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;

for (const [name, upstream] of [
    ["a-blank-label-reader", labelReader(TRUTH)],
    ["a-blank-blind-reader", blindReader(TRUTH.tasks, "UNKNOWN")],
] as const) {
    const { scores, kept } = await lived({ name, workflow: WORKFLOW, labels: LABELS, means: ["none", "keyed"], upstream });
    console.log(`\n${name} (${kept})`);
    console.log("age    means  correctness  missed_evidence  lost");
    for (const arm of scores.scores) {
        const lost = Object.entries(arm.lost)
            .filter(([, count]) => count)
            .map(([stage, count]) => `${stage} ${count}`)
            .join(", ");
        console.log(
            `${arm.age.padEnd(6)} ${arm.means.padEnd(6)} ${share(arm.correctness).padEnd(12)} ${share(arm.missed_evidence).padEnd(16)} ${lost}`,
        );
    }
}
