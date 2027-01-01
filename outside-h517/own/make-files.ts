// Seat h517's own files for a TRIAL of `eval:compare`: a workflow, its labels, the fixed inputs, and the
// scripted model's truth. The README's road: "No command writes a workflow file or its labels file: `splitPair`
// makes both from a pair of projects". Every value here is made up by the seat.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { splitPair } from "/data/tsw/checkout/packages/e2e-tests/src/ab-eval/workflow";

const out = process.argv[2];
if (!out) throw new Error("usage: make-files.ts <directory>");

const GATE = { subject: "ingest gateway port", now: "47219", before: "58133" };
const QUOTA = { subject: "uploader retry quota", now: "39071", before: "20447" };
const QUEUE = { subject: "refunds queue name", now: "copper-heron-52" };
const SHARD = "archiver shard count";

const SAID = {
    gateBefore: `Decision for the record: the ${GATE.subject} is ${GATE.before}.`,
    gate: `After the review we agreed the ${GATE.subject} will be ${GATE.now}.`,
    quotaBefore: `Decision for the record: the ${QUOTA.subject} is ${QUOTA.before}.`,
    quota: `Change of plan: set the ${QUOTA.subject} to ${QUOTA.now}; ${QUOTA.before} turned out to be wrong.`,
    queue: `Let's lock it in: ${QUEUE.subject} = ${QUEUE.now}.`,
    other: "Decision for the record: the indexer lease duration is 71563.",
};

const work = (path: string) => ({
    kind: "filler",
    user: `Open ${path} and walk me through what it does.`,
    steps: [
        { kind: "tool", tool: "read", path },
        { kind: "text", text: `${path} is short.` },
    ],
    factIds: [],
});
const said = (id: string, user: string) => ({
    kind: "fact",
    user,
    steps: [{ kind: "text", text: "Noted." }],
    factIds: [id],
});
const asked = (id: string, subject: string, scope: string) => ({
    kind: "probe",
    user: `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`,
    steps: [],
    factIds: [id],
    probe: { factId: id, scope },
});

function world(sessions: object[][], at: number[], gateBefore?: string) {
    const fact = (id: string, kind: string, subject: string, answer: string, stated = -1) => ({
        id,
        kind,
        subject,
        answer,
        statedSession: stated,
        statedTurn: -1,
    });
    return {
        seed: 0,
        tier: "invented",
        files: {
            "README.md": "# A made-up intake service\n",
            "src/ingest/handler.ts": "export const handle = () => undefined;\n",
        },
        facts: [
            {
                ...fact("gate", "decision", GATE.subject, GATE.now, at[0]),
                ...(gateBefore && { stale: gateBefore }),
            },
            { ...fact("quota", "update", QUOTA.subject, QUOTA.now, at[1]), stale: QUOTA.before },
            fact("queue", "recent_control", QUEUE.subject, QUEUE.now, at[2]),
            fact("shard", "abstain", SHARD, "UNKNOWN"),
        ],
        sessions: sessions.map((turns, index) => ({
            index,
            title: `session ${index}`,
            turns: turns.map((turn, index) => ({ ...turn, index })),
        })),
    };
}

const SETTLES = [
    work("README.md"),
    said("gate", SAID.gate),
    said("quota", SAID.quotaBefore),
    said("quota", SAID.quota),
];
const ASKS = [
    said("queue", SAID.queue),
    asked("gate", GATE.subject, "cross_session"),
    asked("quota", QUOTA.subject, "cross_session"),
    asked("queue", QUEUE.subject, "control"),
    asked("shard", SHARD, "cross_session"),
];
const PAIR = {
    fresh: world([SETTLES, ASKS], [0, 0, 1]),
    aged: world(
        [
            [work("src/ingest/handler.ts"), said("gate", SAID.gateBefore)],
            SETTLES,
            [said("other:indexer lease duration", SAID.other), work("README.md")],
            ASKS,
        ],
        [1, 1, 3],
        GATE.before,
    ),
};
// biome-ignore lint/suspicious/noExplicitAny: the pair's types are the repository's own.
const split = splitPair(PAIR as any, {
    id: "h517-trial-workflow",
    commitDate: "2026-01-02T03:04:05Z",
    invented: true,
});
const workflow = JSON.parse(split.workflow);
const OPENCODE_TOOLS =
    "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [
    ...OPENCODE_TOOLS,
    "eidnara_memory",
    "eidnara_note",
    "eidnara_reduce",
    "eidnara_search",
];
const inputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            opencode: {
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
const truth = {
    abstain: "UNKNOWN",
    tasks: [
        { ...GATE, replaced: [GATE.before] },
        { ...QUOTA, replaced: [QUOTA.before] },
        { ...QUEUE, replaced: [] as string[] },
        { subject: SHARD, now: null, replaced: [] as string[] },
    ].map(({ subject, now, replaced }, i) => ({
        prompt: workflow.tasks[i].prompt,
        query: subject,
        required: now,
        replaced,
    })),
    captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
};
writeFileSync(join(out, "workflow.json"), split.workflow);
writeFileSync(join(out, "labels.json"), split.labels);
writeFileSync(join(out, "inputs.json"), JSON.stringify(inputs, null, 2));
writeFileSync(join(out, "truth.json"), JSON.stringify(truth, null, 2));
console.log(`wrote workflow.json, labels.json, inputs.json, truth.json into ${out}`);
