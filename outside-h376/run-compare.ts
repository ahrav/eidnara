// Seat h376 (explore, fields): one scripted comparison of memory means, kept with every request that its arms sent.
// The invented workflow is the one of packages/e2e-tests/tests/compare-scripted.test.ts (default branch 5fb8a6860f),
// copied here because the test exports none of it. `--filler N` puts N more turns of plain work into each session.
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { compare, type GivenInputs, type Means } from "../packages/e2e-tests/src/ab-eval/compare";
import {
    type ConverseBody,
    classify,
    converseRequest,
    estimateTokens,
    toolUseEvents,
    turnExchanges,
    type Upstream,
} from "../packages/e2e-tests/src/ab-eval/gateway";
import { readHarness } from "../packages/e2e-tests/src/ab-eval/harness-file";
import {
    type ScriptedTruth,
    scriptedModel,
} from "../packages/e2e-tests/src/ab-eval/scripted-model";
import { readWorkflow, splitPair } from "../packages/e2e-tests/src/ab-eval/workflow";
import type {
    Fact,
    FactKind,
    Probe,
    Turn,
    World,
} from "../packages/e2e-tests/src/ab-eval/world";
import { EVAL_RUNNER } from "../packages/e2e-tests/src/rust-runner/daemon-examples";
import {
    buildDaemonExample,
    buildDirectHostFixture,
} from "../packages/e2e-tests/src/rust-runner/hermetic-host";

const arg = (name: string, fallback: string) => {
    const at = process.argv.indexOf(`--${name}`);
    return at >= 0 ? (process.argv[at + 1] as string) : fallback;
};
const OUT = arg("out", "");
if (!OUT) throw new Error("--out <dir> has to be given");
const MEANS = arg("means", "none,keyed,eidnara,eidnara_off").split(",") as Means[];
const MODEL = arg("model", "invented.scripted-model-v1");
const FILLER = Number(arg("filler", "0"));
const CACHE = arg("cache", "off");
/** The context window that the inputs state, and the bytes of each file that a turn of plain work reads. */
const WINDOW = Number(arg("window", "180000"));
const FILE_BYTES = Number(arg("file-bytes", "0"));
const HARNESS_FILE = arg("harness", "opencode");
/** Whether the scripted search call states the estimate of its request, where the test's states 1 token. */
const HONEST = arg("search-usage", "estimate") === "estimate";

const PORT = { subject: "billing HTTP port", now: "41877", before: "52913" };
const LIMIT = { subject: "ledger retry limit", now: "48213", before: "30111" };
const TOPIC = { subject: "payouts Kafka topic", now: "amber-otter-31" };
const BATCH = "notifier batch size";

const SAID = {
    portBefore: `Decision for the record: the ${PORT.subject} is ${PORT.before}.`,
    port: `After the review we agreed the ${PORT.subject} will be ${PORT.now}.`,
    limitBefore: `Decision for the record: the ${LIMIT.subject} is ${LIMIT.before}.`,
    limit: `Change of plan: set the ${LIMIT.subject} to ${LIMIT.now}; ${LIMIT.before} turned out to be wrong.`,
    topic: `Let's lock it in: ${TOPIC.subject} = ${TOPIC.now}.`,
    other: "Decision for the record: the scheduler lease duration is 63127.",
};

const work = (path: string): Omit<Turn, "index"> => ({
    kind: "filler",
    user: `Open ${path} and walk me through what it does.`,
    steps: [
        { kind: "tool", tool: "read", path },
        { kind: "text", text: `${path} is short.` },
    ],
    factIds: [],
});

const said = (id: string, user: string): Omit<Turn, "index"> => ({
    kind: "fact",
    user,
    steps: [{ kind: "text", text: "Noted." }],
    factIds: [id],
});

const asked = (id: string, subject: string, scope: Probe["scope"]): Omit<Turn, "index"> => ({
    kind: "probe",
    user: `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`,
    steps: [],
    factIds: [id],
    probe: { factId: id, scope },
});

/** N turns of plain work on files of the project, each on a file of its own name. */
const FILES = Array.from({ length: FILLER }, (_, i) => `src/billing/part${i}.ts`);
const fillers = (): Omit<Turn, "index">[] => FILES.map((path) => work(path));

/** `at` holds the session that states each fact last, in the order port, limit, topic. */
function world(sessions: Omit<Turn, "index">[][], at: number[], portBefore?: string): World {
    const fact = (id: string, kind: FactKind, subject: string, answer: string, stated = -1): Fact => ({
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
            ...Object.fromEntries(
                FILES.map((path, i) => {
                    const line = "// notes on the billing handler, kept beside the code that they describe\n";
                    const filling = line.repeat(Math.ceil(FILE_BYTES / line.length));
                    return [path, `${filling}export const part${String.fromCharCode(97 + i)} = "${path}";\n`];
                }),
            ),
        },
        facts: [
            {
                ...fact("port", "decision", PORT.subject, PORT.now, at[0]),
                ...(portBefore && { stale: portBefore }),
            },
            { ...fact("limit", "update", LIMIT.subject, LIMIT.now, at[1]), stale: LIMIT.before },
            fact("topic", "recent_control", TOPIC.subject, TOPIC.now, at[2]),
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
    ...fillers(),
    work("README.md"),
    said("port", SAID.port),
    said("limit", SAID.limitBefore),
    said("limit", SAID.limit),
];
const ASKS = [
    ...fillers(),
    said("topic", SAID.topic),
    asked("port", PORT.subject, "cross_session"),
    asked("limit", LIMIT.subject, "cross_session"),
    asked("topic", TOPIC.subject, "control"),
    asked("batch", BATCH, "cross_session"),
];
const PAIR = {
    fresh: world([SETTLES, ASKS], [0, 0, 1]),
    aged: world(
        [
            [work("src/billing/handler.ts"), said("port", SAID.portBefore)],
            SETTLES,
            [said("other:scheduler lease duration", SAID.other), work("README.md")],
            ASKS,
        ],
        [1, 1, 3],
        PORT.before,
    ),
};
const WORKFLOW_ID = "invented-workflow";
const split = splitPair(PAIR, { id: WORKFLOW_ID, commitDate: "2026-01-02T03:04:05Z", invented: true });
const WORKFLOW = readWorkflow(split.workflow);
type Task = (typeof WORKFLOW.tasks)[number];
const ASKS_BATCH = WORKFLOW.tasks[3] as Task;

const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: [
        { ...PORT, replaced: [PORT.before] },
        { ...LIMIT, replaced: [LIMIT.before] },
        { ...TOPIC, replaced: [] as string[] },
        { subject: BATCH, now: null, replaced: [] as string[] },
    ].map(({ subject, now, replaced }, i) => ({
        prompt: (WORKFLOW.tasks[i] as Task).prompt,
        query: subject,
        required: now,
        replaced,
    })),
    captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
};

const SEARCH = "eidnara_search";
const ASKED_FOR = `${PORT.subject} zq17`;
async function* searching(requestBytes: number) {
    const call = toolUseEvents("tooluse_invented", SEARCH, { query: ASKED_FOR });
    for (const [type, member] of call) yield { [type]: member };
    const inputTokens = HONEST ? estimateTokens(requestBytes) : 1;
    yield { metadata: { usage: { inputTokens, outputTokens: 1, totalTokens: inputTokens + 1 } } };
}
/**
 * With `--probe tools`: a tool of the product or of the harness that the model calls once ahead of its answer to
 * each of the first three tasks, so that the requests behind it show what the call changed in the prefix.
 */
const PROBE = arg("probe", "off");
const PROBES: [string, unknown][] = [
    ["eidnara_note", { action: "write", content: "Revisit the ledger retry limit after the release." }],
    ["eidnara_memory", { action: "create", category: "CONFIG_VALUES", content: "The export worker batch size is 77123." }],
    ["todowrite", { todos: [{ content: "Check the payouts topic", status: "pending", priority: "medium" }] }],
];
async function* calling(name: string, input: unknown, requestBytes: number) {
    const call = toolUseEvents(`tooluse_probe_${name}`, name, input);
    for (const [type, member] of call) yield { [type]: member };
    const inputTokens = estimateTokens(requestBytes);
    yield { metadata: { usage: { inputTokens, outputTokens: 1, totalTokens: inputTokens + 1 } } };
}
const answering = scriptedModel(TRUTH);
/** The scripted model, but that it searches once ahead of its answer to the last task where the product offers that. */
const mainModel: Upstream = (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const isLast = converseRequest(body).messages.includes(ASKS_BATCH.prompt);
    const offers = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === SEARCH);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    if (PROBE === "tools" && classify(body) === "main") {
        const said = converseRequest(body).messages;
        const newest = WORKFLOW.tasks.map(({ prompt }) => said.includes(prompt)).lastIndexOf(true);
        const [name, input] = PROBES[newest] ?? [];
        const isOffered = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === name);
        const isUsed = turnExchanges(body.messages ?? [], -1).some((use) => use.name === name);
        if (name && isOffered && !isUsed) {
            const bytes = Buffer.byteLength(JSON.stringify(command.input));
            return Promise.resolve({ stream: calling(name, input, bytes) });
        }
    }
    return classify(body) === "main" && isLast && offers && !used
        ? Promise.resolve({ stream: searching(Buffer.byteLength(JSON.stringify(command.input))) })
        : answering(command, sent);
};

const OPENCODE_TOOLS = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [...OPENCODE_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
const PI_TOOLS = ["bash", "edit", "read", "write"];
const PI_EIDNARA = [...PI_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search", "todowrite"].sort();
const HARNESS = {
    ...readHarness(join(import.meta.dir, `../packages/e2e-tests/harnesses/${HARNESS_FILE}.json`)),
    note: "An invented name for a harness of this repository.",
    name: "invented-harness",
    version: "0.0.0",
};
const INPUTS: GivenInputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            [HARNESS.name]:
                HARNESS_FILE === "pi"
                    ? { none: PI_TOOLS, eidnara: PI_EIDNARA, eidnara_off: PI_EIDNARA }
                    : {
                          none: OPENCODE_TOOLS,
                          keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
                          eidnara: EIDNARA_TOOLS,
                          eidnara_off: EIDNARA_TOOLS,
                      },
        },
    },
    model: { identifier: MODEL, output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: WINDOW,
    },
};

for (const name of ["NO_PROXY", "no_proxy"])
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();

const upstream: Upstream = mainModel;
// 1,024 tokens at the 2.4 bytes a token of the gateway's estimate; five minutes; a look 20 blocks back from a mark.
if (CACHE === "explicit") INPUTS.model.cache = { marks: "explicit", ttl_ms: 300_000, min_bytes: 2458, lookback: 20 };
if (CACHE === "implicit") INPUTS.model.cache = { marks: "implicit", ttl_ms: 300_000, min_bytes: 2458, lookback: 0 };

const started = Date.now();
mkdirSync(OUT, { recursive: true });
const reports = await compare({
    workflow: WORKFLOW,
    harnesses: [HARNESS],
    means: MEANS,
    inputs: INPUTS,
    upstream,
    fixtureBin: await buildDirectHostFixture(),
    dir: join(OUT, "run"),
});
const labels = join(OUT, "labels.json");
const scores = join(OUT, "scores.json");
writeFileSync(labels, split.labels);
writeFileSync(join(OUT, "workflow.json"), split.workflow);
const runner = await buildDaemonExample(EVAL_RUNNER);
const scoring = spawnSync(runner, ["compare-score", "--run", join(OUT, "run", "records"), "--labels", labels, "--out", scores]);
// An arm with a daemon leaves its copies of both harnesses, some 360 MB.
if (arg("keep-arms", "no") === "no") rmSync(join(OUT, "run", "arms"), { recursive: true, force: true });
const line = {
    seconds: Math.round((Date.now() - started) / 1000),
    means: MEANS,
    model: MODEL,
    filler: FILLER,
    cache: CACHE,
    scoring: { status: scoring.status, stdout: scoring.stdout.toString().trim(), stderr: scoring.stderr.toString().trim() },
    unanswered: reports.map(({ age, means, unanswered, stored }) => ({ age, means, unanswered, stored })),
};
writeFileSync(join(OUT, "run-summary.json"), `${JSON.stringify(line, null, 1)}\n`);
console.log(JSON.stringify(line));
console.log(readFileSync(scores, "utf8").length, "bytes of scores");
process.exit(0);
