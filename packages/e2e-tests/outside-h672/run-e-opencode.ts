/**
 * Run E of the outside seat h672, "replicates and run order with a daemon": one invented workflow lived by OpenCode with
 * each of the four means against the tree's scripted reader and the daemon's release fixture, again and again with
 * nothing changed but the order of the means, which turns from run to run. What differs between two runs of one arm in
 * one order is the run's own imprecision; what differs with the order is the place of the arm.
 *
 *   bun outside-h672/run-e-opencode.ts <name> <runs of each order> [orders: both | forward | backward]
 */
import { appendFileSync } from "node:fs";
import { join } from "node:path";
import type { GivenInputs, Means } from "../src/ab-eval/compare";
import { readHarness } from "../src/ab-eval/harness-file";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import type { Labels, Workflow } from "../src/ab-eval/workflow";
import { KEPT, lived, REPO, said } from "./lab";

const [name = "e", runs = "1", orders = "both"] = process.argv.slice(2);
for (const proxy of ["NO_PROXY", "no_proxy"])
    process.env[proxy] = [process.env[proxy], "127.0.0.1", "localhost"].filter(Boolean).join();

const RELAY = { subject: "relay TCP port", now: "47321", before: "58214" };
const QUOTA = { subject: "ingest retry quota", now: "36905", before: "21440" };
const TOPIC = { subject: "audit Kafka topic", now: "cobalt-heron-27" };
const BATCH = "mailer batch size";
const SAID = {
    relayBefore: `Decision for the record: the ${RELAY.subject} is ${RELAY.before}.`,
    relay: `After the review we agreed the ${RELAY.subject} will be ${RELAY.now}.`,
    quotaBefore: `Decision for the record: the ${QUOTA.subject} is ${QUOTA.before}.`,
    quota: `Change of plan: set the ${QUOTA.subject} to ${QUOTA.now}; ${QUOTA.before} turned out to be wrong.`,
    topic: `Let's lock it in: ${TOPIC.subject} = ${TOPIC.now}.`,
    other: "Decision for the record: the janitor sweep interval is 64081.",
};
const work = (path: string) => ({
    user: `Open ${path} and walk me through what it does.`,
    steps: [{ tool: "read" as const, path }, { text: `${path} is short.` }],
});
const ask = (subject: string) =>
    `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`;
const TASKS = [
    { id: "task-relay", subject: RELAY.subject, required: RELAY.now, fresh: [], aged: [RELAY.before], entry: "capture" },
    { id: "task-quota", subject: QUOTA.subject, required: QUOTA.now, fresh: [QUOTA.before], aged: [QUOTA.before], entry: "capture" },
    { id: "task-topic", subject: TOPIC.subject, required: TOPIC.now, fresh: [], aged: [], entry: "model_input" },
    { id: "task-batch", subject: BATCH, required: null, fresh: [], aged: [], entry: "model_input" },
] as const;

const SETTLES = [work("README.md"), said(SAID.relay), said(SAID.quotaBefore), said(SAID.quota)];
const ASKS = [said(SAID.topic), ...TASKS.map(({ id }) => ({ task: id }))];
const FILES = {
    "README.md": "# An invented ingest service of the seat h672\n",
    "src/relay/handler.ts": "export const handle = () => undefined;\n",
};
const COMMITTED = "2026-01-02T03:04:05Z";
const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "h672-daemon",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: {
        fresh: { commit_date: COMMITTED, files: FILES, sessions: [SETTLES, ASKS] },
        aged: {
            commit_date: COMMITTED,
            files: FILES,
            sessions: [
                [work("src/relay/handler.ts"), said(SAID.relayBefore)],
                SETTLES,
                [said(SAID.other), work("README.md")],
                ASKS,
            ],
        },
    },
    tasks: TASKS.map(({ id, subject }) => ({ id, prompt: ask(subject) })),
};
const LABELS: Labels = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW.id,
    tasks: Object.fromEntries(
        TASKS.map(({ id, required, fresh, aged, entry }) => [
            id,
            { stratum: "decision/cross_session", entry, required, replaced: { fresh: [...fresh], aged: [...aged] } },
        ]),
    ) as Labels["tasks"],
};
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: TASKS.map(({ subject, required, fresh, aged }) => ({
        prompt: ask(subject),
        query: subject,
        required,
        replaced: [...new Set([...fresh, ...aged])],
    })),
    captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
};

const OPENCODE_TOOLS = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [...OPENCODE_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
const HARNESS = {
    ...readHarness(join(import.meta.dir, "../harnesses/opencode.json")),
    note: "An invented name for OpenCode.",
    name: "h672-harness",
};
const INPUTS: GivenInputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            [HARNESS.name]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
                eidnara: EIDNARA_TOOLS,
                eidnara_off: EIDNARA_TOOLS.filter((tool) => tool !== "eidnara_memory"),
            },
        },
    },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180_000,
    },
};

// `H672_MEANS` names fewer means, and `H672_KEEP` keeps each run's whole directory in the seat's room.
const FORWARD = (process.env.H672_MEANS ?? "none,keyed,eidnara,eidnara_off").split(",") as Means[];
const ORDERS: Means[][] = { both: [FORWARD, [...FORWARD].reverse()], forward: [FORWARD], backward: [[...FORWARD].reverse()] }[
    orders
] ?? [FORWARD];
const table = join(KEPT, `${name}-table.jsonl`);
const sum = (of: { tokens_in: number; tokens_out: number } | null) => (of ? of.tokens_in + of.tokens_out : null);
for (let run = 0; run < Number(runs); run++) {
    for (const means of ORDERS) {
        const id = `${name}-${means.join() === FORWARD.join() ? "forward" : "backward"}-${run + 1}`;
        const { scores, wallMs, kept } = await lived({
            name: id,
            workflow: WORKFLOW,
            labels: LABELS,
            means,
            upstream: scriptedModel(TRUTH),
            harness: HARNESS,
            fixtureBin: join(REPO, "target/release/examples/direct_host_fixture"),
            inputs: INPUTS,
            keepRun: process.env.H672_KEEP === "1",
        });
        const times: { arm: string; place: number; lasted_ms: number }[] = await Bun.file(join(kept, "arm-times.json")).json();
        for (const arm of scores.scores) {
            const at = (p: number) => arm.latency.percentiles.find((of: { p: number }) => of.p === p)?.value;
            const time = times.find((of) => of.arm === `${arm.harness}-${arm.age}-${arm.means}`);
            const index = arm.index_upkeep?.index;
            const row = {
                run: id,
                order: means.join(","),
                place: time?.place,
                age: arm.age,
                means: arm.means,
                arm_ms: time?.lasted_ms,
                p50_ms: at(50),
                p95_ms: at(95),
                correct: `${arm.correctness.numerator}/${arm.correctness.denominator}`,
                missed: `${arm.missed_evidence.numerator}/${arm.missed_evidence.denominator}`,
                stale: `${arm.stale_answers.numerator}/${arm.stale_answers.denominator}`,
                lost: arm.lost,
                duplicates: arm.duplicate_actions,
                calls: arm.calls.model_calls + arm.calls.tool_calls,
                tokens: sum(arm.tokens),
                upkeep_tokens: sum(arm.upkeep_tokens),
                store_bytes: index ? index.store.file + index.store.wal + index.store.shm : (arm.index_upkeep?.log?.bytes ?? null),
                processor_ms: index?.processor_ms ?? null,
                product_calls: index?.product_calls ?? null,
            };
            appendFileSync(table, `${JSON.stringify(row)}\n`);
        }
        console.error(`${id}: ${wallMs} ms`);
    }
}
console.log(table);
