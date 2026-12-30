/**
 * One whole scripted run of the comparison of memory means as `spread-run.ts` makes it, but that the scripted model reads
 * a task's answer by position (`newestAnswer`, below): of two lines on one subject the later one decides. It shows what
 * the order of the lines of Eidnara's memory block, which differs from run to run, does to the scores under a reader that
 * weighs position. What follows is the head of `spread-run.ts`.
 *
 * One whole scripted run of the comparison of memory means, made by `eval:compare`'s own `main` with the scripted model
 * and the invented workflow of `tests/compare-scripted.test.ts` in the provider's place. The project, its facts, the
 * values and the model are invented, and no call leaves the loopback. Seat h334 (explore, system): the same run is made
 * many times with nothing changed, and then with one thing changed, to see how far the scores of two runs differ.
 *
 * Run, in `packages/e2e-tests`:
 *   bun outside-h334/spread-run.ts --out <a directory of at most 47 bytes> [--means none,keyed,eidnara,eidnara_off]
 *       [--bodies <file>]
 *
 * The isolation target is not started: it gives none of the nine scores. `--bodies` writes each request that reached
 * the model as one line of JSON, in the order in which they arrived.
 */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { main } from "../scripts/eval-compare";
import { keyedToolName } from "../src/ab-eval/arms";
import type { GivenInputs } from "../src/ab-eval/compare";
import {
    type AnswerEvents,
    estimateTokens,
    requestText,
    textEvents,
    turnStart,
    type ConverseBody,
    classify,
    converseRequest,
    toolUseEvents,
    turnExchanges,
    type Upstream,
} from "../src/ab-eval/gateway";
import type { Start } from "../src/ab-eval/isolation-run";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { readWorkflow, splitPair } from "../src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../src/ab-eval/world";

const REPO = resolve(import.meta.dir, "../../..");
const HARNESS_FILE = resolve(import.meta.dir, "../harnesses/opencode.json");
const HARNESS_NAME = "opencode";
const RUNNER = join(REPO, "target/release/examples/eval_runner");

// From here to INPUTS the world is that of tests/compare-scripted.test.ts, word for word.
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

/** `at` holds the session that states each fact last, in the order port, limit, topic. */
function world(sessions: Omit<Turn, "index">[][], at: number[], portBefore?: string): World {
    const fact = (
        id: string,
        kind: FactKind,
        subject: string,
        answer: string,
        stated = -1,
    ): Fact => ({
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
    work("README.md"),
    said("port", SAID.port),
    said("limit", SAID.limitBefore),
    said("limit", SAID.limit),
];
const ASKS = [
    said("topic", SAID.topic),
    asked("port", PORT.subject, "cross_session"),
    asked("limit", LIMIT.subject, "cross_session"),
    asked("topic", TOPIC.subject, "control"),
    asked("batch", BATCH, "cross_session"),
];

/** A history session stands ahead of each session that the two projects share. */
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
const split = splitPair(PAIR, {
    id: WORKFLOW_ID,
    commitDate: "2026-01-02T03:04:05Z",
    invented: true,
});
const WORKFLOW = readWorkflow(split.workflow);
type Task = (typeof WORKFLOW.tasks)[number];
const ASKS_BATCH = WORKFLOW.tasks[3] as Task;

/** The scripted model's part, which the driver is not given. */
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: [
        { ...PORT, replaced: [PORT.before] },
        { ...LIMIT, replaced: [LIMIT.before] },
        { ...TOPIC, replaced: [] },
        { subject: BATCH, now: null, replaced: [] },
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
async function* searching() {
    const call = toolUseEvents("tooluse_invented", SEARCH, { query: ASKED_FOR });
    for (const [type, member] of call) yield { [type]: member };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}
const answering = scriptedModel(TRUTH);
/** The scripted model, but that it searches once ahead of its answer to the last task where the product offers that. */
const mainModel: Upstream = (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const isLast = converseRequest(body).messages.includes(ASKS_BATCH.prompt);
    const offers = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === SEARCH);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    return classify(body) === "main" && isLast && offers && !used
        ? Promise.resolve({ stream: searching() })
        : answering(command, sent);
};

const OPENCODE_TOOLS =
    "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [
    ...OPENCODE_TOOLS,
    "eidnara_memory",
    "eidnara_note",
    "eidnara_reduce",
    "eidnara_search",
];
const INPUTS: GivenInputs = {
    time: {
        pace_ms: 0,
        session_gap_ms: 0,
        history_deadline_ms: 120_000,
        task_deadline_ms: 120_000,
    },
    permissions: {
        tools: {
            [HARNESS_NAME]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
                eidnara: EIDNARA_TOOLS,
                eidnara_off: EIDNARA_TOOLS,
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
// Here the test's world ends.

/**
 * A reader that weighs position, in the place of the test's reader for the answer to a task: of the task's values that
 * the request shows, it answers the one whose first mention stands latest, so of two lines on one subject the later one
 * decides. The test's reader answers the right value wherever the request shows it. A request that the test's model
 * answers with a call of a tool is left to it.
 */
const SEARCHES = [keyedToolName("opencode", "search"), keyedToolName("pi", "search")];
const wordOf = (value: string) =>
    new RegExp(`(?<![A-Za-z0-9_])${value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(?![A-Za-z0-9_])`);
function newestAnswer(body: ConverseBody): AnswerEvents | undefined {
    if (classify(body) !== "main") return undefined;
    const messages = body.messages ?? [];
    const textsOf = (message?: (typeof messages)[number]) =>
        (message?.content ?? []).flatMap(({ text }) => (typeof text === "string" ? [text] : []));
    const asks = messages.map(
        (message) =>
            message.role === "user" &&
            textsOf(message).some((text) => TRUTH.tasks.some(({ prompt }) => text.includes(prompt))),
    );
    const typedAt = Math.max(turnStart(messages), asks.lastIndexOf(true));
    const typed = textsOf(messages[typedAt]).join("\n");
    const end = ({ prompt }: { prompt: string }) => typed.lastIndexOf(prompt) + prompt.length;
    const task = TRUTH.tasks
        .filter(({ prompt }) => typed.includes(prompt))
        .sort((a, b) => end(b) - end(a) || b.prompt.length - a.prompt.length)[0];
    if (!task) return undefined;
    const offered = (body.toolConfig?.tools ?? []).map((tool) => tool.toolSpec?.name);
    const usedHere = turnExchanges(messages, typedAt).map(({ name }) => name);
    if (SEARCHES.some((name) => offered.includes(name) && !usedHere.includes(name))) return undefined;
    const usedEver = turnExchanges(messages, -1).some(({ name }) => name === SEARCH);
    const isLast = converseRequest(body).messages.includes(ASKS_BATCH.prompt);
    if (isLast && offered.includes(SEARCH) && !usedEver) return undefined;
    const shown = requestText(body);
    const known = task.required === null ? task.replaced : [task.required, ...task.replaced];
    const mentioned = known
        .map((value) => ({ value, at: shown.search(wordOf(value)) }))
        .filter(({ at }) => at >= 0)
        .sort((a, b) => b.at - a.at);
    return textEvents(mentioned[0]?.value ?? TRUTH.abstain);
}

async function* streamed(events: AnswerEvents, requestBytes: number) {
    for (const [type, member] of events) yield { [type]: member };
    const inputTokens = estimateTokens(requestBytes);
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
    yield { metadata: { usage, metrics: { latencyMs: 1 } } };
}

const { values } = parseArgs({
    options: {
        out: { type: "string" },
        means: { type: "string", default: "none,keyed,eidnara,eidnara_off" },
        bodies: { type: "string" },
    },
});
if (!values.out) throw new Error("--out has to be given");
const out = resolve(values.out);
const given = `${out}.given`;
mkdirSync(given, { recursive: true });
const file = (name: string, text: string) => {
    const path = join(given, name);
    writeFileSync(path, text);
    return path;
};

/** Each request as it reached the model: when, of whom, how long, its digest and, for `--bodies`, itself. */
const heard: { at: number; caller: string; bytes: number; sha256: string; body?: unknown }[] = [];
const upstream: Upstream = (command, sent) => {
    const text = JSON.stringify(command.input);
    if (values.bodies) {
        heard.push({
            at: Date.now(),
            caller: classify({ ...command.input } as ConverseBody),
            bytes: Buffer.byteLength(text),
            sha256: createHash("sha256").update(text).digest("hex"),
            body: command.input,
        });
    }
    const events = newestAnswer({ ...command.input } as ConverseBody);
    if (events) return Promise.resolve({ stream: streamed(events, Buffer.byteLength(text)) });
    return mainModel(command, sent);
};

/** Starts a step of the run as `eval:compare` does, but for the isolation target, which is left out. */
const start = ({ argv: [command = "", ...args], env, cwd = REPO }: Start): number => {
    if (command === "cargo" && args.includes("portable_isolation")) return 0;
    const { status, error } = spawnSync(command, args, {
        cwd,
        env: { ...process.env, ...env },
        stdio: "inherit",
    });
    if (error) console.error(`spread-run: ${error.message}`);
    return status ?? 1;
};

const began = Date.now();
const status = await main(
    [
        "--harnesses",
        HARNESS_FILE,
        "--workflow",
        file("workflow.json", split.workflow),
        "--inputs",
        file("inputs.json", JSON.stringify(INPUTS)),
        "--labels",
        file("labels.json", split.labels),
        "--out",
        out,
        "--means",
        values.means ?? "",
    ],
    { upstream, start, build: () => undefined, runner: async () => RUNNER },
);
if (values.bodies) writeFileSync(values.bodies, heard.map((call) => `${JSON.stringify(call)}\n`).join(""));
// An arm with a daemon leaves its copies of both harnesses, some 360 MB.
rmSync(join(out, "arms"), { recursive: true, force: true });
console.log(JSON.stringify({ ended: "the run", status, ms: Date.now() - began, out }));
process.exit(status);
