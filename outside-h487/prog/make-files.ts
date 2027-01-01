// Seat h487 (outside, use, usability). A person's own program for what no command of the repository writes:
// a workflow file and its labels file, by `splitPair` over a pair of projects, as packages/e2e-tests/README.md
// ("A comparison of record") says. It also writes the file of fixed inputs in the form `GivenInputs`
// and the truth that the seat's scripted model answers from. Every project, fact and value here is invented.
//
// usage: bun make-files.ts <checkout> <out directory> [tools]
//   tools = "guess": the permissions name no tool, as a person who has the documents alone would write them.
//   a fourth argument is a count of further statements of other subjects in the aged project (0 by default).
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [checkout = "", out = "", toolsWord = "full", othersWord = "0"] = process.argv.slice(2);
// How many more statements of other subjects the aged project hears between the session that settles and the one that asks.
const OTHERS = Number(othersWord);
const e2e = join(checkout, "packages/e2e-tests");
const { splitPair, readWorkflow } = await import(join(e2e, "src/ab-eval/workflow.ts"));

const PORT = { subject: "billing HTTP port", now: "41877", before: "52913" };
const LIMIT = { subject: "ledger retry limit", now: "48213", before: "30111" };
const TTL = { subject: "session cache lifetime", now: "77431" };
const REGION = { subject: "deploy region", now: "quartz-88", before: "harbor-12" };
const SHARDS = { subject: "ledger shard count", now: "60919" };
const ROUND = { subject: "invoice rounding mode", now: "bankers-91" };
const TOPIC = { subject: "payouts Kafka topic", now: "amber-otter-31" };
const BATCH = "notifier batch size";

const SAID = {
    portBefore: `Decision for the record: the ${PORT.subject} is ${PORT.before}.`,
    port: `After the review we agreed the ${PORT.subject} will be ${PORT.now}.`,
    limitBefore: `Decision for the record: the ${LIMIT.subject} is ${LIMIT.before}.`,
    limit: `Change of plan: set the ${LIMIT.subject} to ${LIMIT.now}; ${LIMIT.before} turned out to be wrong.`,
    ttl: `Decision for the record: the ${TTL.subject} is ${TTL.now}.`,
    regionBefore: `Decision for the record: the ${REGION.subject} is ${REGION.before}.`,
    region: `Change of plan: set the ${REGION.subject} to ${REGION.now}; ${REGION.before} turned out to be wrong.`,
    shards: `Decision for the record: the ${SHARDS.subject} is ${SHARDS.now}.`,
    round: `Decision for the record: when we round an invoice we use ${ROUND.now}.`,
    topic: `Let's lock it in: ${TOPIC.subject} = ${TOPIC.now}.`,
    other: "Decision for the record: the scheduler lease duration is 63127.",
};
// What the scripted extractor does not quote: the session cache lifetime, and the correction of the deploy region.
const NOT_CAPTURED = [SAID.ttl, SAID.region];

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

/** `settled` is the session that states the facts of an earlier session, `asks` the one that asks. */
function world(sessions: any[][], settled: number, asks: number, portBefore?: string) {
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
            "README.md": "# An invented payments platform\n",
            "src/billing/handler.ts": "export const handle = () => undefined;\n",
        },
        facts: [
            { ...fact("port", "decision", PORT.subject, PORT.now, settled), ...(portBefore && { stale: portBefore }) },
            { ...fact("limit", "update", LIMIT.subject, LIMIT.now, settled), stale: LIMIT.before },
            fact("ttl", "decision", TTL.subject, TTL.now, settled),
            { ...fact("region", "update", REGION.subject, REGION.now, settled), stale: REGION.before },
            fact("shards", "decision", SHARDS.subject, SHARDS.now, settled),
            fact("round", "decision", ROUND.subject, ROUND.now, settled),
            fact("topic", "recent_control", TOPIC.subject, TOPIC.now, asks),
            fact("batch", "abstain", BATCH, "UNKNOWN"),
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
    said("port", SAID.port),
    said("limit", SAID.limitBefore),
    said("limit", SAID.limit),
    said("ttl", SAID.ttl),
    said("region", SAID.regionBefore),
    said("region", SAID.region),
    said("shards", SAID.shards),
    said("round", SAID.round),
];
const ASKS = [
    said("topic", SAID.topic),
    asked("port", PORT.subject, "cross_session"),
    asked("limit", LIMIT.subject, "cross_session"),
    asked("ttl", TTL.subject, "cross_session"),
    asked("region", REGION.subject, "cross_session"),
    asked("shards", SHARDS.subject, "cross_session"),
    asked("round", ROUND.subject, "cross_session"),
    asked("topic", TOPIC.subject, "control"),
    asked("batch", BATCH, "cross_session"),
];
// Further statements of the aged project alone, each of a subject of its own and a value that no task asks for.
const MORE = Array.from({ length: OTHERS }, (_, i) => {
    const subject = `invented subsystem ${String(i + 1).padStart(3, "0")} drain interval`;
    const quote = `Decision for the record: the ${subject} is ${10007 + 13 * i} milliseconds, and nobody may change it without a review.`;
    return { subject, quote };
});
const PAIR = {
    fresh: world([SETTLES, ASKS], 0, 1),
    aged: world(
        [
            [work("src/billing/handler.ts"), said("port", SAID.portBefore)],
            SETTLES,
            [
                said("other:scheduler lease duration", SAID.other),
                ...MORE.map(({ subject, quote }) => said(`other:${subject}`, quote)),
                work("README.md"),
            ],
            ASKS,
        ],
        1,
        3,
        PORT.before,
    ),
};

const split = splitPair(PAIR as any, { id: "h487-workflow", commitDate: "2026-01-02T03:04:05Z", invented: true });
const workflow = readWorkflow(split.workflow);

// The scripted model answers a task with the first of these values that its request shows, else with UNKNOWN.
// For the shard count it is told a value that no request shows, so it answers UNKNOWN with the right value before it.
const told = [
    { ...PORT, replaced: [PORT.before] },
    { ...LIMIT, replaced: [LIMIT.before] },
    { ...TTL, replaced: [] },
    { ...REGION, replaced: [REGION.before] },
    { subject: SHARDS.subject, now: "70707", replaced: [] },
    { ...ROUND, replaced: [] },
    { ...TOPIC, replaced: [] },
    { subject: BATCH, now: null, replaced: [] },
];
const truth = {
    abstain: "UNKNOWN",
    tasks: told.map(({ subject, now, replaced }, i) => ({
        prompt: workflow.tasks[i].prompt,
        query: subject,
        required: now,
        replaced,
    })),
    captures: [...Object.values(SAID), ...MORE.map(({ quote }) => quote)]
        .filter((quote) => !NOT_CAPTURED.includes(quote))
        .map((quote) => ({ category: "PROJECT_RULES", quote })),
};

const OPENCODE = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA = [...OPENCODE, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
const tools =
    toolsWord === "guess"
        ? { none: [], keyed: [], eidnara: [], eidnara_off: [] }
        : {
              none: OPENCODE,
              keyed: [...OPENCODE, "keyed_lookup", "keyed_search"],
              eidnara: EIDNARA,
              eidnara_off: EIDNARA.filter((tool) => tool !== "eidnara_memory"),
          };
const inputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120000, task_deadline_ms: 120000 },
    permissions: { tools: { opencode: tools } },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180000,
    },
};

mkdirSync(out, { recursive: true });
writeFileSync(join(out, "workflow.json"), split.workflow);
writeFileSync(join(out, "labels.json"), split.labels);
writeFileSync(join(out, "inputs.json"), JSON.stringify(inputs));
writeFileSync(join(out, "truth.json"), JSON.stringify(truth));
console.log(JSON.stringify({ tasks: workflow.tasks.length, out }));
