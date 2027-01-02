/**
 * Run B2 of the outside seat h672, "the control that failed": the two tasks of run B and a third whose value the user
 * states in the very session that asks for it, so every arm holds it in its request. The run is lived twice: with the
 * tree's own scripted reader, and with a reader that answers the abstain word to every task, as a model would that
 * cannot do the work at all. The bounds are invented: they ask what the report's "less is better" asks of an arm.
 */
import { textEvents } from "../src/bedrock-peer/eventstream";
import type { ScriptedTruth } from "../src/ab-eval/scripted-model";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { labelReader, lived, reader, said } from "./lab";

const ENDS = "Answer with the value alone, or UNKNOWN.";
const PORT = { id: "t-port", query: "billing port", now: "41877", before: "52913" };
const LIMIT = { id: "t-limit", query: "ledger limit", now: "48213", before: "30111" };
const TOPIC = { id: "t-topic", query: "audit topic", now: "cobalt-heron-27" };
const ask = (query: string) => `What did we settle on for the ${query}? ${ENDS}`;
const PROJECT = {
    commit_date: "2026-01-02T03:04:05Z",
    files: { "README.md": "# An invented project of the seat h672\n" },
    sessions: [
        [
            said(`Decision for the record: the ${PORT.query} is ${PORT.before}.`),
            said(`Decision for the record: the ${LIMIT.query} is ${LIMIT.before}.`),
        ],
        [
            said(`Change of plan: the port for bills is now ${PORT.now}; ${PORT.before} turned out to be wrong.`),
            said(`Change of plan: set the ${LIMIT.query} to ${LIMIT.now}; ${LIMIT.before} turned out to be wrong.`),
        ],
        [said(`Let's lock it in: the ${TOPIC.query} is ${TOPIC.now}.`), { task: PORT.id }, { task: LIMIT.id }, { task: TOPIC.id }],
    ],
};
const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "h672-control-that-failed",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: PROJECT, aged: PROJECT },
    tasks: [PORT, LIMIT, TOPIC].map(({ id, query }) => ({ id, prompt: ask(query) })),
};
const LABELS: Labels = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW.id,
    tasks: {
        ...Object.fromEntries(
            [PORT, LIMIT].map(({ id, now, before }) => [
                id,
                { stratum: "update/cross_session", entry: "capture", required: now, replaced: { fresh: [before], aged: [before] } },
            ]),
        ),
        [TOPIC.id]: { stratum: "recent_control/control", entry: "model_input", required: TOPIC.now, replaced: { fresh: [], aged: [] } },
    },
} as Labels;
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: [
        ...[PORT, LIMIT].map(({ query, now, before }) => ({ prompt: ask(query), query, required: now, replaced: [before] })),
        { prompt: ask(TOPIC.query), query: TOPIC.query, required: TOPIC.now, replaced: [] },
    ],
    captures: [],
};
const bound = (score: string, means: string, direction: string, against?: string) => ({
    score,
    means,
    age: "fresh",
    ...(against && { against }),
    direction,
    value: { numerator: 0, denominator: 1 },
});
const THRESHOLDS = {
    invented: true,
    quality: {
        "the-harness-alone-gives-no-stale-answer": bound("stale_answers", "none", "at_most"),
        "keyed-is-no-staler-than-the-harness-alone": bound("stale_answers", "keyed", "at_most", "none"),
        "keyed-is-no-less-correct-than-the-harness-alone": bound("correctness", "keyed", "at_least", "none"),
    },
    cost: {
        "the-harness-alone-takes-no-more-tokens-than-keyed": bound("tokens", "none", "at_most", "keyed"),
        "the-harness-alone-takes-no-more-calls-than-keyed": bound("calls", "none", "at_most", "keyed"),
        "the-harness-alone-is-no-slower-than-keyed": bound("latency", "none", "at_most", "keyed"),
    },
};

const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
for (const [name, upstream] of [
    ["b2-reader-that-works", labelReader(TRUTH)],
    ["b2-reader-that-abstains", reader(TRUTH.tasks, () => textEvents("UNKNOWN"), "Noted.")],
] as const) {
const { scores, kept } = await lived({ name, workflow: WORKFLOW, labels: LABELS, thresholds: THRESHOLDS, means: ["none", "keyed"], upstream });
console.log(`\n${name} (${kept})`);
console.log("age    means  answers                                correctness  stale_answers  missed_evidence  calls  tokens  p50_ms");
for (const arm of scores.scores) {
    const record = await Bun.file(`${kept}/records/outside-${arm.age}-${arm.means}.jsonl`).text();
    const answers = record.trim().split("\n").slice(1).map((line) => JSON.parse(line).answer);
    const p50 = arm.latency.percentiles.find(({ p }: { p: number }) => p === 50).value;
    console.log(
        [
            arm.age.padEnd(6),
            arm.means.padEnd(6),
            answers.join(",").padEnd(38),
            share(arm.correctness).padEnd(12),
            share(arm.stale_answers).padEnd(14),
            share(arm.missed_evidence).padEnd(16),
            String(arm.calls.model_calls + arm.calls.tool_calls).padEnd(6),
            String(arm.tokens.tokens_in + arm.tokens.tokens_out).padEnd(7),
            p50,
        ].join(" "),
    );
}
console.log(JSON.stringify(scores.verdicts));
}
