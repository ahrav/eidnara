/**
 * Run B of the outside seat h672, "the control": two invented tasks whose value an earlier session stated and a later one
 * corrected. The harness alone sees neither session and abstains on both. The keyed log finds both statements of one
 * value, and of the other the replaced one alone, since the correction names its subject in other words. The reader is
 * the tree's own scripted one. The bounds are invented: they ask what the report's "less is better" asks of an arm.
 */
import type { ScriptedTruth } from "../src/ab-eval/scripted-model";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { labelReader, lived, said } from "./lab";

const ENDS = "Answer with the value alone, or UNKNOWN.";
const PORT = { id: "t-port", query: "billing port", now: "41877", before: "52913" };
const LIMIT = { id: "t-limit", query: "ledger limit", now: "48213", before: "30111" };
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
        [{ task: PORT.id }, { task: LIMIT.id }],
    ],
};
const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "h672-control",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: PROJECT, aged: PROJECT },
    tasks: [PORT, LIMIT].map(({ id, query }) => ({ id, prompt: ask(query) })),
};
const LABELS: Labels = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW.id,
    tasks: Object.fromEntries(
        [PORT, LIMIT].map(({ id, now, before }) => [
            id,
            { stratum: "update/cross_session", entry: "capture", required: now, replaced: { fresh: [before], aged: [before] } },
        ]),
    ),
};
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: [PORT, LIMIT].map(({ query, now, before }) => ({ prompt: ask(query), query, required: now, replaced: [before] })),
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

const { scores, kept } = await lived({
    name: "b-control",
    workflow: WORKFLOW,
    labels: LABELS,
    thresholds: THRESHOLDS,
    means: ["none", "keyed"],
    upstream: labelReader(TRUTH),
});
const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
console.log(kept);
console.log("age    means  answers                correctness  stale_answers  missed_evidence  calls  tokens  p50_ms");
for (const arm of scores.scores) {
    const record = await Bun.file(`${kept}/records/outside-${arm.age}-${arm.means}.jsonl`).text();
    const answers = record.trim().split("\n").slice(1).map((line) => JSON.parse(line).answer);
    const p50 = arm.latency.percentiles.find(({ p }: { p: number }) => p === 50).value;
    console.log(
        [
            arm.age.padEnd(6),
            arm.means.padEnd(6),
            answers.join(",").padEnd(22),
            share(arm.correctness).padEnd(12),
            share(arm.stale_answers).padEnd(14),
            share(arm.missed_evidence).padEnd(16),
            String(arm.calls.model_calls + arm.calls.tool_calls).padEnd(6),
            String(arm.tokens.tokens_in + arm.tokens.tokens_out).padEnd(7),
            p50,
        ].join(" "),
    );
}
console.log(JSON.stringify(scores.verdicts, null, 1));
