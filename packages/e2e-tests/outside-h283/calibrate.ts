/**
 * Outside seat h283 (explore, system): the eight scores of the comparison of memory means, read as a gauge.
 *
 * Lives the invented workflow of `tests/compare-scripted.test.ts` once, in OpenCode, on its fresh and its aged project
 * with the means asked for, against the scripted model, and scores the records with `eval_runner compare-score`. A run
 * takes one plant by name: a known degradation of one means. A plant of the product stands in a patched build behind the
 * variable H283_PLANT and does nothing while the variable is unset; a plant of the model stands in this file. The
 * project, its facts, the harness's name and the model are invented; no call leaves the loopback.
 *
 *   bun outside-h283/calibrate.ts <run directory> [--plant <name>] [--means none,keyed,eidnara] [--fixture <binary>]
 */
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import {
    type Comparison,
    compare,
    type GivenInputs,
    type Means,
} from "../src/ab-eval/compare";
import {
    type ConverseBody,
    classify,
    converseRequest,
    estimateTokens,
    PRODUCT_CALLERS,
    turnStart,
    requestText,
    textEvents,
    toolUseEvents,
    turnExchanges,
    type Upstream,
} from "../src/ab-eval/gateway";
import { readHarness } from "../src/ab-eval/harness-file";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { readWorkflow, splitPair } from "../src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../src/ab-eval/world";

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
const [ASKS_PORT, , , ASKS_BATCH] = WORKFLOW.tasks as [Task, Task, Task, Task];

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

// The harness of the run: OpenCode as the scripted test lives it, or Pi (`--harness pi`), each under the invented name.
const IN_PI = option("harness") === "pi";
const SEARCH = "eidnara_search";
const KEYED_SEARCH = IN_PI ? "mcp__keyed__search" : "keyed_search";
const KEYED_TOOLS = IN_PI ? ["mcp__keyed__lookup", "mcp__keyed__search"] : ["keyed_lookup", "keyed_search"];
// The tools of Pi are those that its first request offered in a run that stated none.
const PI_TOOLS = (process.env.H283_PI_TOOLS ?? "bash edit read write").split(" ");
const OPENCODE_TOOLS = IN_PI
    ? PI_TOOLS
    : "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
// In Pi the plugin offers `todowrite` beside its four tools.
const EIDNARA_TOOLS = [
    ...OPENCODE_TOOLS,
    ...["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"],
    ...(IN_PI ? ["todowrite"] : []),
];
const HARNESS = {
    ...readHarness(join(import.meta.dir, IN_PI ? "../harnesses/pi.json" : "../harnesses/opencode.json")),
    note: "An invented name for the harness.",
    name: "invented-harness",
    version: "0.0.0",
};
const INPUTS: GivenInputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            [HARNESS.name]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, ...KEYED_TOOLS],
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

/** An answer of the model as a stream, with the usage that the scripted model would give a request of these bytes. */
async function* stream(events: [string, unknown][], usage = { inputTokens: 1, outputTokens: 1, totalTokens: 2 }) {
    for (const [type, member] of events) yield { [type]: member };
    yield { metadata: { usage } };
}

const answering = scriptedModel(TRUTH);
const offers = (body: ConverseBody, name: string) =>
    (body.toolConfig?.tools ?? []).some(({ toolSpec }) => toolSpec?.name === name);
/** The task of the text that the user typed last, which a turn starts with; a tool's result is a message of the user too. */
function taskOf(body: ConverseBody) {
    const messages = body.messages ?? [];
    const typed = (messages[turnStart(messages)]?.content ?? [])
        .flatMap(({ text }) => (typeof text === "string" ? [text] : []))
        .join("\n");
    return TRUTH.tasks.find(({ prompt }) => typed.includes(prompt));
}
/** How many calls of the tool `name` the request holds behind the text that the user typed last. */
function usedIn(body: ConverseBody, name: string): number {
    const messages = body.messages ?? [];
    return turnExchanges(messages, turnStart(messages)).filter((exchange) => exchange.name === name).length;
}

/**
 * The model of the baseline, which is the test's own: the scripted model, but that it searches once ahead of its
 * answer to the last task where the product offers that.
 */
const baseModel: Upstream = (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const isLast = converseRequest(body).messages.includes(ASKS_BATCH.prompt);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    return classify(body) === "main" && isLast && offers(body, SEARCH) && !used
        ? Promise.resolve({ stream: stream(toolUseEvents("tooluse_invented", SEARCH, { query: BATCH })) })
        : answering(command, sent);
};

/** An answer of a plant, with the usage that the scripted model gives a request of these bytes and an answer of these. */
function planted(command: Parameters<Upstream>[0], events: [string, unknown][]) {
    const inputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(command.input)));
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
    return Promise.resolve({ stream: stream(events, usage) });
}

/** The plants that stand in the model. Each wraps the baseline's model and changes one thing of the agent's calls. */
const MODEL_PLANTS: Record<string, (base: Upstream) => Upstream> = {
    /**
     * One tool call is made twice in one task, with the same arguments: the keyed arm's search of the first task and
     * the product's search of the last one, which are searches that the baseline makes once.
     */
    "dup-same-task": (base) => (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const task = classify(body) === "main" ? taskOf(body) : undefined;
        const name = [KEYED_SEARCH, SEARCH].find((tool) => offers(body, tool));
        const doubled = name === KEYED_SEARCH ? ASKS_PORT.prompt : ASKS_BATCH.prompt;
        if (task && name && task.prompt === doubled && usedIn(body, name) === 1) {
            return planted(command, toolUseEvents("tooluse_again", name, { query: task.query }));
        }
        return base(command, sent);
    },
    /** The same call in each task: the agent lists the same file ahead of every answer, four times with one key. */
    "dup-across-tasks": (base) => (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const task = classify(body) === "main" ? taskOf(body) : undefined;
        // OpenCode has a tool that lists files; in Pi the same question goes through the shell.
        const [tool, input] = offers(body, "glob")
            ? ["glob", { pattern: "README.md" }]
            : ["bash", { command: "ls README.md" }];
        if (task && offers(body, tool) && usedIn(body, tool) === 0) {
            const listing = toolUseEvents(`tooluse_list${body.messages?.length}`, tool, input);
            return planted(command, listing);
        }
        return base(command, sent);
    },
    /** The answer is right whatever the request shows: the model knows each value from elsewhere. */
    "right-otherwise": (base) => (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const task = classify(body) === "main" ? taskOf(body) : undefined;
        // The arm with the product alone: its requests offer the product's search.
        if (task && offers(body, SEARCH) && task.prompt !== ASKS_BATCH.prompt) {
            return planted(command, textEvents(task.required ?? TRUTH.abstain));
        }
        return base(command, sent);
    },
    /**
     * A reader that knows no truth: of the values of the task that the request shows, current or replaced, it answers
     * the one that stands first in the request. The scripted model answers the current one wherever it stands.
     */
    "reader-first": (base) => (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const task = classify(body) === "main" ? taskOf(body) : undefined;
        const searching = offers(body, KEYED_SEARCH) && usedIn(body, KEYED_SEARCH) === 0;
        if (!task || task.required === null || searching) return base(command, sent);
        const shown = requestText(body);
        const first = [task.required, ...task.replaced]
            .map((value) => ({ value, at: placeOf(shown, value) }))
            .filter(({ at }) => at >= 0)
            .sort((a, b) => a.at - b.at)[0];
        return planted(command, textEvents(first?.value ?? TRUTH.abstain));
    },
    /** Each call of the product's own to the model is answered two seconds later. */
    "slow-closure": (base) => async (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        if (PRODUCT_CALLERS.includes(classify(body))) await Bun.sleep(2_000);
        return base(command, sent);
    },
    /**
     * The answer names every value of the task that the request shows, a replaced one ahead of the current one: a
     * reader that cannot tell which of two served values holds.
     */
    "hedge-both": (base) => (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const task = classify(body) === "main" ? taskOf(body) : undefined;
        const search = [KEYED_SEARCH].find((tool) => offers(body, tool));
        if (!task || task.required === null || (search && usedIn(body, search) === 0)) return base(command, sent);
        const shown = requestText(body);
        const values = [...task.replaced, task.required].filter((value) => shows(shown, value));
        if (values.length === 0) return base(command, sent);
        return planted(command, textEvents(values.join(" or ")));
    },
};

/** Where `text` first holds `value` by the rule of `eval-core`: byte for byte, with no ASCII letter, digit or `_` beside it. */
function placeOf(text: string, value: string): number {
    const escaped = value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    return text.search(new RegExp(`(?<![A-Za-z0-9_])${escaped}(?![A-Za-z0-9_])`));
}
const shows = (text: string, value: string) => placeOf(text, value) >= 0;

/** The plant of the product that goes with a plant of the model, where the degradation needs both. */
const PRODUCT_WITH: Record<string, string> = { "right-otherwise": "capture-none" };
/** A plant of the model beside a plant of the product: `<model>@<product>`. */
const both = (name: string) => name.split("@") as [string, string | undefined];

function option(name: string): string | undefined {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? undefined : process.argv[at + 1];
}

const REPO = resolve(import.meta.dir, "../../..");
const dir = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("usage: calibrate.ts <run directory> [--plant name] [--means a,b] [--fixture bin]");
const plant = option("plant") ?? "";
const means = (option("means") ?? "none,keyed,eidnara").split(",") as Means[];
const fixtureBin = option("fixture") ?? join(REPO, "target/debug/examples/direct_host_fixture");
const runner = option("runner") ?? join(REPO, "target/debug/examples/eval_runner");

// The plant `slow-2s-client` of the plugins' client passes over the process that has this mark.
(globalThis as { H283_DRIVER?: true }).H283_DRIVER = true;
for (const name of ["NO_PROXY", "no_proxy"])
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
const [ofModel, ofProduct] = both(plant);
const modelPlant = MODEL_PLANTS[ofModel];
const productPlant = modelPlant ? (ofProduct ?? PRODUCT_WITH[plant] ?? "") : plant;
if (productPlant) process.env.H283_PLANT = productPlant;
else delete process.env.H283_PLANT;
// What each plant of the daemon did stands in the run's directory, a file an arm.
process.env.H283_LOG_DIR = dir;

const started = Date.now();
const comparison: Comparison = {
    workflow: WORKFLOW,
    harnesses: [HARNESS],
    means,
    // `--deadline <ms>` states another deadline of a task than the scripted test's two minutes.
    inputs: { ...INPUTS, time: { ...INPUTS.time, task_deadline_ms: Number(option("deadline") ?? INPUTS.time.task_deadline_ms) } },
    upstream: modelPlant ? modelPlant(baseModel) : baseModel,
    fixtureBin,
    dir,
};
const reports = await compare(comparison);
const records = join(dir, "records");
const [labelled, out] = [join(dir, "labels.json"), join(dir, "scores.json")];
writeFileSync(labelled, split.labels);
const scoring = Bun.spawnSync([runner, "compare-score", "--run", records, "--labels", labelled, "--out", out]);
if (scoring.exitCode !== 0) throw new Error(`compare-score: ${scoring.stderr.toString()}`);
// An arm with a daemon leaves its copies of both harnesses, some 360 MB; the records and the calls stay.
// `--keep-arms` leaves them for a look at the logs of the plugin and the daemon.
if (!process.argv.includes("--keep-arms")) rmSync(join(dir, "arms"), { recursive: true, force: true });
mkdirSync(dir, { recursive: true });
const { scores } = JSON.parse(readFileSync(out, "utf8"));
writeFileSync(
    join(dir, "run.json"),
    `${JSON.stringify({ plant, productPlant, means, fixtureBin, seconds: Math.round((Date.now() - started) / 1000), unanswered: reports.map(({ age, means, unanswered, stored }) => ({ age, means, unanswered, stored })) }, null, 1)}\n`,
);
for (const of of scores) {
    const { age, means, correctness, missed_evidence, stale_answers, duplicate_actions, lost, latency, calls, tokens, index_upkeep, upkeep_tokens } = of;
    console.log(JSON.stringify({ plant, age, means, correctness, missed_evidence, stale_answers, duplicate_actions, lost, latency, calls, tokens, upkeep_tokens, index_upkeep }));
}
process.exit(0);
