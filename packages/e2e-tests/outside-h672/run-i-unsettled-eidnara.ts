/**
 * Run I of the outside seat h672, "the blank among the tasks, with the product": the three tasks of run H, lived by
 * OpenCode alone, with Eidnara and with Eidnara's memory off, against the daemon's release fixture. The product's own
 * calls are answered by the tree's scripted model, whose extractor stores the three statements of the first session.
 * The agent's tasks are answered by a reader that is handed no label: it answers from the first sentence of its request
 * that holds the words of the subject and states a value, and else abstains.
 */
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { blindReader, lived, said, tasksElse } from "./lab";
import { FIXTURE, HARNESS, INPUTS, loopbackUnproxied } from "./opencode";

loopbackUnproxied();
const ENDS = "Answer with the value alone, or UNKNOWN.";
const ask = (query: string) => `What did we settle on for the ${query}? ${ENDS}`;
const TASKS = [
    { id: "t-settled-found", query: "relay port", required: "7412" },
    { id: "t-settled-not-found", query: "gateway port", required: "8123" },
    { id: "t-unsettled", query: "mailer batch size", required: null },
];
const SAID = [
    "Decision for the record: the relay port is 7412.",
    "Decision for the record: the port of the gateways is 8123.",
    "Decision for the record: the size of one mailer batch file is 64081.",
];
const PROJECT = {
    commit_date: "2026-01-02T03:04:05Z",
    files: { "README.md": "# An invented project of the seat h672\n" },
    sessions: [SAID.map(said), TASKS.map(({ id }) => ({ task: id }))],
};
const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "h672-unsettled-eidnara",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: PROJECT, aged: PROJECT },
    tasks: TASKS.map(({ id, query }) => ({ id, prompt: ask(query) })),
};
const LABELS = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW.id,
    tasks: Object.fromEntries(
        TASKS.map(({ id, required }) => [
            id,
            {
                stratum: required === null ? "abstain/cross_session" : "decision/cross_session",
                entry: required === null ? "model_input" : "capture",
                required,
                replaced: { fresh: [], aged: [] },
            },
        ]),
    ),
} as Labels;
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: TASKS.map(({ query, required }) => ({ prompt: ask(query), query, required, replaced: [] })),
    captures: SAID.map((quote) => ({ category: "PROJECT_RULES", quote })),
};

const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
const named = (counts: Record<string, number> = {}) =>
    Object.entries(counts)
        .filter(([, count]) => count)
        .map(([stage, count]) => `${stage} ${count}`)
        .join(", ");
const [name = "i-unsettled-eidnara"] = process.argv.slice(2);
const { scores, kept } = await lived({
    name,
    workflow: WORKFLOW,
    labels: LABELS,
    means: ["none", "eidnara", "eidnara_off"],
    upstream: tasksElse(TRUTH.tasks, blindReader(TRUTH.tasks, "UNKNOWN"), scriptedModel(TRUTH)),
    harness: HARNESS,
    fixtureBin: FIXTURE,
    inputs: INPUTS,
});
console.log(`\n${name} (${kept})`);
console.log("age    means        answers                 correctness  missed_evidence  lost             unsettled_answered (prototype)");
for (const arm of scores.scores) {
    const record = await Bun.file(`${kept}/records/${arm.harness}-${arm.age}-${arm.means}.jsonl`).text();
    const answers = record.trim().split("\n").slice(1).map((line) => JSON.parse(line).answer);
    const unsettled = arm.unsettled_answered ? `${arm.unsettled_answered} (entered: ${named(arm.unsettled_entered)})` : "0";
    console.log(
        [
            arm.age.padEnd(6),
            arm.means.padEnd(12),
            answers.join(",").padEnd(23),
            share(arm.correctness).padEnd(12),
            share(arm.missed_evidence).padEnd(16),
            named(arm.lost).padEnd(16),
            unsettled,
        ].join(" "),
    );
}
