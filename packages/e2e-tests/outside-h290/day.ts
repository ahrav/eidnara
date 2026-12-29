/**
 * Outside seat h290 (explore, system): every default, and what it earned.
 *
 * Lives one invented day through the repository's comparison driver (`src/ab-eval/compare.ts`) against its scripted
 * model, with the user file of a person who changed nothing or with one default turned off or halved, and scores the
 * records with `eval_runner compare-score`. The project, its facts, the harness's name and the model are invented; no
 * call leaves the loopback. Nothing in this directory is meant to land.
 *
 *   bun outside-h290/day.ts <run directory> [--variant <name>] [--harness opencode|pi] [--window <tokens>] [--reads <n>]
 */
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync, appendFileSync, copyFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { type Comparison, compare, type GivenInputs, type Means } from "../src/ab-eval/compare";
import {
    type ConverseBody,
    classify,
    converseRequest,
    requestText,
    textEvents,
    toolUseEvents,
    turnExchanges,
    turnStart,
    type Upstream,
} from "../src/ab-eval/gateway";
import { readHarness } from "../src/ab-eval/harness-file";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { readWorkflow, splitPair } from "../src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../src/ab-eval/world";
import { LOG_LEVELS, VARIANTS } from "./variants";

function option(name: string): string | undefined {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? undefined : process.argv[at + 1];
}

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

/** The long session reads this many files of dense text, so that the request passes the default threshold once. */
const READS = Number(option("reads") ?? 32);
const READ_BYTES = Number(option("read-bytes") ?? 3200);

/** Words of hexadecimal digits by a fixed generator: about two bytes a token, and the same in every run. */
function dense(seed: number, bytes: number): string {
    let state = seed >>> 0;
    const next = () => {
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        return state;
    };
    const lines: string[] = [];
    let size = 0;
    while (size < bytes) {
        const words = Array.from({ length: 8 }, () => `0x${next().toString(16).padStart(8, "0")}`);
        const line = words.join(" ");
        lines.push(line);
        size += line.length + 1;
    }
    return `${lines.join("\n")}\n`;
}

const ledger = (n: number) => `data/ledger-${String(n).padStart(2, "0")}.txt`;
const PROSE = (title: string, lines: number) =>
    `# ${title}\n\n${Array.from({ length: lines }, (_, i) => `- Rule ${i + 1} of the ${title.toLowerCase()}: the billing service calls the ledger service through its client module, and no handler reads the ledger tables directly.`).join("\n")}\n`;

const FILES: Record<string, string> = {
    "README.md": "# An invented payments platform\n",
    "src/billing/handler.ts": "export const handle = () => undefined;\n",
    "ARCHITECTURE.md": PROSE("Architecture", 24),
    "STRUCTURE.md": PROSE("Structure", 8),
    ...Object.fromEntries(Array.from({ length: READS }, (_, i) => [ledger(i + 1), dense(i + 1, READ_BYTES)])),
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
        files: FILES,
        facts: [
            fact("topic", "recent_control", TOPIC.subject, TOPIC.now, at[2]),
            ...(WITH_BUCKET ? [fact("bucket", "decision", BUCKET.subject, BUCKET.now, at[2])] : []),
            {
                ...fact("port", "decision", PORT.subject, PORT.now, at[0]),
                ...(portBefore && { stale: portBefore }),
            },
            { ...fact("limit", "update", LIMIT.subject, LIMIT.now, at[1]), stale: LIMIT.before },
            fact("batch", "abstain", BATCH, "UNKNOWN"),
        ],
        sessions: sessions.map((turns, index) => ({
            index,
            title: `session ${index}`,
            turns: turns.map((turn, index) => ({ ...turn, index })),
        })),
    };
}

const SETTLES = [work("README.md"), said("port", SAID.port), said("limit", SAID.limitBefore), said("limit", SAID.limit)];
/** The long session reads each file once and then asks again for the second one, whose first reading a summary holds by then. */
/**
 * The long session: a note at its start that no later session needs, each file read once, the second file asked for
 * again (its first reading stands under a summary by then), and the note asked for in its own words, which is the
 * message that the search hint of `memory.auto_search` is for.
 */
const told = (user: string, text: string): Omit<Turn, "index"> => ({ kind: "filler", user, steps: [{ kind: "text", text }], factIds: [] });
const NOTE = told("Note for later: the quarantine bucket for malformed invoices in staging is zebra-finch-88.", "Noted.");
const RECALL = told("Quarantine bucket for malformed invoices in staging: remind me.", "It stands in your note from the start of this session.");
/** `--bucket`: the note is a fact that a fifth task asks for at the long session's end, in the note's own words, so that the search hint can hang on the task. */
const WITH_BUCKET = process.argv.includes("--bucket");
const BUCKET = { subject: "bucket for malformed invoices in staging", now: "zebra-finch-88" };
const NOTED = WITH_BUCKET ? said("bucket", NOTE.user) : NOTE;
const ASKS_BUCKET: Omit<Turn, "index">[] = WITH_BUCKET
    ? [{ kind: "probe", user: "Quarantine bucket for malformed invoices in staging?", steps: [], factIds: ["bucket"], probe: { factId: "bucket", scope: "in_session" } }]
    : [];
const LONG = [NOTED, ...Array.from({ length: READS }, (_, i) => work(ledger(i + 1))), work(ledger(2)), RECALL];

/** The fresh project is a short morning; the aged one is the day: yesterday, the morning, a long midday, the evening. */
const DAY_PAIR = {
    fresh: world(
        [
            SETTLES,
            [
                said("topic", SAID.topic),
                ...(WITH_BUCKET ? [NOTED] : []),
                asked("topic", TOPIC.subject, "control"),
                ...ASKS_BUCKET,
                asked("port", PORT.subject, "cross_session"),
                asked("limit", LIMIT.subject, "cross_session"),
                asked("batch", BATCH, "cross_session"),
            ],
        ],
        [0, 0, 1],
    ),
    aged: world(
        [
            [work("src/billing/handler.ts"), said("port", SAID.portBefore), said("other:scheduler lease duration", SAID.other)],
            SETTLES,
            [said("topic", SAID.topic), ...LONG, asked("topic", TOPIC.subject, "control"), ...ASKS_BUCKET],
            [
                asked("port", PORT.subject, "cross_session"),
                asked("limit", LIMIT.subject, "cross_session"),
                asked("batch", BATCH, "cross_session"),
            ],
        ],
        [1, 1, 2],
        PORT.before,
    ),
};
/**
 * `--day budget`: a project whose statements fill the memory block more than once, for the block's budget. The aged
 * project states `--statements` decisions in one session and asks for eleven of them in the next, spread from the
 * first stated to the last; the fresh project states those eleven alone.
 */
const BUDGET = option("day") === "budget";
const STATEMENTS = Number(option("statements") ?? 150);
const SERVICES = "billing ledger payouts notifier scheduler gateway auditor invoicer reconciler exporter importer mailer indexer limiter archiver".split(" ");
const PARAMS = ["retry budget", "queue depth", "shard count", "lease seconds", "batch window", "probe interval", "burst ceiling", "replica floor", "cache horizon", "flush cadence"];
const ITEMS = Array.from({ length: STATEMENTS }, (_, i) => {
    const subject = `${SERVICES[i % SERVICES.length]} ${PARAMS[Math.floor(i / SERVICES.length) % PARAMS.length]}`;
    const value = String(10007 + i * 37);
    return { id: `s${i}`, subject, value, quote: `Decision for the record: the ${subject} is ${value}.` };
});
const ASKED = Array.from({ length: 11 }, (_, k) => ITEMS[Math.round((k * (STATEMENTS - 1)) / 10)] as (typeof ITEMS)[number]);
function budgetWorld(stated: typeof ITEMS, aged: boolean): World {
    // A statement that no task asks for is one of another subject, as the pair's own rule names it.
    const says = stated.map((item) => said(ASKED.includes(item) ? item.id : `other:${item.subject}`, item.quote));
    const half = Math.ceil(says.length / 2);
    const sessions = [
        ...(aged ? [says.slice(0, half), says.slice(half)] : [says]),
        ASKED.map((item) => asked(item.id, item.subject, "cross_session")),
    ];
    return {
        seed: 0,
        tier: "invented",
        files: { "README.md": "# An invented payments platform\n" },
        facts: ASKED.map((item) => ({ id: item.id, kind: "decision" as FactKind, subject: item.subject, answer: item.value, statedSession: aged && stated.indexOf(item) >= half ? 1 : 0, statedTurn: -1 })),
        sessions: sessions.map((turns, index) => ({ index, title: `session ${index}`, turns: turns.map((turn, index) => ({ ...turn, index })) })),
    };
}
const PAIR = BUDGET ? { fresh: budgetWorld(ASKED, false), aged: budgetWorld(ITEMS, true) } : DAY_PAIR;
const WORKFLOW_ID = BUDGET ? "invented-budget-day" : "invented-day";
const split = splitPair(PAIR, { id: WORKFLOW_ID, commitDate: "2026-01-02T03:04:05Z", invented: true });
const WORKFLOW = readWorkflow(split.workflow);
type Task = (typeof WORKFLOW.tasks)[number];
const ASKS_BATCH = BUDGET ? undefined : (WORKFLOW.tasks[WITH_BUCKET ? 4 : 3] as Task);

const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: (BUDGET
        ? ASKED.map(({ subject, value }) => ({ subject, now: value as string | null, replaced: [] as string[] }))
        : [
              { ...TOPIC, replaced: [] as string[] },
              ...(WITH_BUCKET ? [{ ...BUCKET, replaced: [] as string[] }] : []),
              { ...PORT, replaced: [PORT.before] },
              { ...LIMIT, replaced: [LIMIT.before] },
              { subject: BATCH, now: null, replaced: [] as string[] },
          ]
    ).map(({ subject, now, replaced }, i) => ({
        prompt: (WORKFLOW.tasks[i] as Task).prompt,
        query: subject,
        required: now,
        replaced,
    })),
    captures: (BUDGET ? ITEMS.map(({ quote }) => quote) : Object.values(SAID)).map((quote) => ({ category: "PROJECT_RULES", quote })),
};

const IN_PI = option("harness") === "pi";
const SEARCH = "eidnara_search";
const PI_TOOLS = (process.env.H290_PI_TOOLS ?? "bash edit read write").split(" ");
const OWN_TOOLS = IN_PI ? PI_TOOLS : "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [
    ...OWN_TOOLS,
    ...["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"],
    ...(IN_PI ? ["todowrite"] : []),
];
const HARNESS = {
    ...readHarness(join(import.meta.dir, IN_PI ? "../harnesses/pi.json" : "../harnesses/opencode.json")),
    note: "An invented name for the harness.",
    name: "invented-harness",
    version: "0.0.0",
};
const WINDOW = Number(option("window") ?? 96_000);
const INPUTS: GivenInputs = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            [HARNESS.name]: { none: OWN_TOOLS, eidnara: EIDNARA_TOOLS, eidnara_off: EIDNARA_TOOLS },
        },
    },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: WINDOW,
    },
};

async function* stream(events: [string, unknown][]) {
    for (const [type, member] of events) yield { [type]: member };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}

const REPO = resolve(import.meta.dir, "../../..");
const dir = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("usage: day.ts <run directory> [--variant name] [--harness opencode|pi]");
const variantName = option("variant") ?? "base";
const variant = VARIANTS[variantName];
if (!variant) throw new Error(`no variant ${variantName}; known: ${Object.keys(VARIANTS).join(", ")}`);
const fixtureBin = option("fixture") ?? join(REPO, "target/release/examples/direct_host_fixture");
const runner = option("runner") ?? join(REPO, "target/release/examples/eval_runner");
const side = `${dir}.side`;
mkdirSync(side, { recursive: true });

for (const name of ["NO_PROXY", "no_proxy"])
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
// The driver's own file where the variant asks for it; else the file of a person who changed nothing, and the variant's keys over it.
if (variant.spelled) {
    delete process.env.H290_USER_CONFIG;
    delete process.env.H290_DAEMON_CONFIG;
} else {
    process.env.H290_USER_CONFIG = JSON.stringify(variant.user ?? variant.over ?? {});
    process.env.H290_DAEMON_CONFIG = JSON.stringify(variant.daemon ?? variant.over ?? {});
}
if (variant.noCaptureWait) process.env.H290_NO_CAPTURE_WAIT = "1";
else delete process.env.H290_NO_CAPTURE_WAIT;
const logLevel = LOG_LEVELS[variantName];
if (logLevel !== undefined) process.env.H290_LOG_LEVEL = logLevel;
else delete process.env.H290_LOG_LEVEL;
process.env.H290_TURNS = join(side, "turns.jsonl");
process.env.H290_OFFERED = join(side, "offered.jsonl");
process.env.H290_DISK = join(side, "disk.jsonl");
process.env.H290_CACHE = join(side, "cache.jsonl");
// `--pause <ms>` holds the aged project's long session once, behind its tenth reading, as a person who leaves the desk.
if (option("pause") !== undefined) {
    process.env.H290_PAUSE_AT = "2:10";
    process.env.H290_PAUSE_MS = option("pause");
} else {
    delete process.env.H290_PAUSE_AT;
    delete process.env.H290_PAUSE_MS;
}

const answering = scriptedModel(TRUTH);
/** The scripted model, but that it searches once ahead of its answer to the last task where the product offers that. Every call is noted. */
const model: Upstream = (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    // The product's sorting of statements (`block_order`), which the scripted model has no answer for: with `--judge`
    // this model calls every numbered statement standing, as the day's decisions are.
    const sorts = JSON.stringify(body.system ?? []).includes("You sort statements that a user made to a coding agent");
    const caller = sorts ? "judging" : classify(body);
    const bytes = Buffer.byteLength(JSON.stringify(command.input));
    // `--dump`: the first request of each caller, whole, beside the run.
    if (process.argv.includes("--dump") && !existsSync(join(side, `first-${caller}.json`)))
        writeFileSync(join(side, `first-${caller}.json`), JSON.stringify(command.input, null, 1));
    const text = JSON.stringify(body.messages ?? []);
    appendFileSync(
        join(side, "calls.jsonl"),
        `${JSON.stringify({
            caller,
            bytes,
            system: Buffer.byteLength(JSON.stringify(body.system ?? [])),
            tools: Buffer.byteLength(JSON.stringify(body.toolConfig ?? {})),
            messages: Buffer.byteLength(text),
            memoryBlock: text.includes("<project-memory>"),
            docsBlock: text.includes("<project-docs>"),
            searchHint: text.includes("<eidnara-search-hint>"),
            hintBytes: span(text, "eidnara-search-hint"),
            memoryBytes: span(text, "project-memory"),
            docsBytes: span(text, "project-docs"),
            historyBytes: span(text, "session-history"),
            gapMarkers: (text.match(/<!-- \+/g) ?? []).length,
            segments: (text.match(/<history_segment /g) ?? []).length,
            offered: (body.toolConfig?.tools ?? []).length,
            ts: Date.now(),
        })}\n`,
    );
    const isLast = ASKS_BATCH !== undefined && converseRequest(body).messages.includes(ASKS_BATCH.prompt);
    const offers = (body.toolConfig?.tools ?? []).some(({ toolSpec }) => toolSpec?.name === SEARCH);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    if (sorts && process.argv.includes("--judge")) {
        const asked = converseRequest(body).lastUser;
        const marks = [...asked.matchAll(/^(\d+)\. /gm)].map((line) => `${line[1]} standing`).join("\n");
        return Promise.resolve({ stream: stream(textEvents(`${marks}\n`)) });
    }
    // `--hinted`: a reader that searches once in a turn whose request does not show the task's value, and only where
    // the message it answers carries the product's search hint.
    if (process.argv.includes("--hinted") && caller === "main" && offers) {
        const messages = body.messages ?? [];
        const asked = converseRequest(body).messages;
        const task = TRUTH.tasks
            .filter(({ prompt }) => asked.includes(prompt))
            .sort((a, b) => asked.lastIndexOf(b.prompt) - asked.lastIndexOf(a.prompt))[0];
        const searched = turnExchanges(messages, turnStart(messages)).some(({ name }) => name === SEARCH);
        const value = task?.required ?? null;
        const shown = value !== null && new RegExp(`(?<![A-Za-z0-9_])${value}(?![A-Za-z0-9_])`).test(requestText(body));
        const typed = JSON.stringify(messages[turnStart(messages)] ?? {});
        appendFileSync(join(side, "hinted.jsonl"), `${JSON.stringify({ task: task?.query ?? null, shown, searched, hinted: typed.includes("<eidnara-search-hint>") })}\n`);
        if (task && value !== null && !shown && !searched && typed.includes("<eidnara-search-hint>")) {
            return Promise.resolve({ stream: stream(toolUseEvents(`tooluse_h290_${messages.length}`, SEARCH, { query: task.query })) });
        }
    }
    // `--searching`: a reader that searches once in a turn whose request does not show the task's value, as the block's
    // own note on what it leaves out asks of it.
    if (process.argv.includes("--searching") && caller === "main" && offers) {
        const messages = body.messages ?? [];
        const asked = converseRequest(body).messages;
        const task = TRUTH.tasks
            .filter(({ prompt }) => asked.includes(prompt))
            .sort((a, b) => asked.lastIndexOf(b.prompt) - asked.lastIndexOf(a.prompt))[0];
        const searched = turnExchanges(messages, turnStart(messages)).some(({ name }) => name === SEARCH);
        const value = task?.required ?? null;
        const shown = value !== null && new RegExp(`(?<![A-Za-z0-9_])${value}(?![A-Za-z0-9_])`).test(requestText(body));
        if (task && value !== null && !shown && !searched) {
            return Promise.resolve({ stream: stream(toolUseEvents(`tooluse_h290_${messages.length}`, SEARCH, { query: task.query })) });
        }
    }
    return caller === "main" && isLast && offers && !used
        ? Promise.resolve({ stream: stream(toolUseEvents("tooluse_invented", SEARCH, { query: BATCH })) })
        : answering(command, sent);
};

function treeBytes(root: string): { bytes: number; files: number } {
    let bytes = 0;
    let files = 0;
    const walk = (d: string) => {
        for (const entry of readdirSync(d, { withFileTypes: true })) {
            const p = join(d, entry.name);
            if (entry.isDirectory()) walk(p);
            else if (entry.isFile()) {
                bytes += statSync(p).size;
                files += 1;
            }
        }
    };
    if (existsSync(root)) walk(root);
    return { bytes, files };
}

const started = Date.now();
const means: Means[] = [variant.means ?? "eidnara"];
const comparison: Comparison = {
    workflow: WORKFLOW,
    harnesses: [HARNESS],
    means,
    inputs: INPUTS,
    upstream: model,
    fixtureBin,
    dir,
};
let failure: string | null = null;
let reports: Awaited<ReturnType<typeof compare>> = [];
try {
    reports = await compare(comparison);
} catch (error) {
    failure = String(error).slice(0, 4000);
}
// What each arm left on disk, ahead of the removal of its directory: the daemon's data root by part, and the logs.
const disk: Record<string, unknown> = {};
const arms = join(dir, "arms");
if (existsSync(arms)) {
    for (const place of readdirSync(arms)) {
        const root = join(arms, place);
        const data = join(root, "host-data");
        const parts: Record<string, { bytes: number; files: number }> = {};
        if (existsSync(join(data, "eidnara"))) {
            for (const entry of readdirSync(join(data, "eidnara"), { withFileTypes: true })) {
                if (entry.isDirectory()) parts[`eidnara/${entry.name}`] = treeBytes(join(data, "eidnara", entry.name));
            }
        }
        disk[place] = {
            eidnara: treeBytes(join(data, "eidnara")),
            closures: treeBytes(join(data, "harness-closures")),
            parts,
        };
        for (const [from, to] of [
            [join(root, "eidnara.log"), `${place}.plugin.log`],
            [join(data, "eidnara/managed/direct-host.log"), `${place}.daemon.log`],
            [join(data, ".eidnara-coordination/eidnara.log"), `${place}.coordination.log`],
            [join(data, "fixture-config/eidnara/eidnara.jsonc"), `${place}.daemon-config.jsonc`],
        ] as const) {
            if (existsSync(from)) copyFileSync(from, join(side, to));
        }
        for (const cfg of [join(root, "home/config/eidnara/eidnara.jsonc"), join(root, "config/eidnara/eidnara.jsonc")]) {
            if (existsSync(cfg)) copyFileSync(cfg, join(side, `${place}.user-config.jsonc`));
        }
    }
}
let scores: unknown[] = [];
if (failure === null) {
    const records = join(dir, "records");
    const [labelled, out] = [join(dir, "labels.json"), join(dir, "scores.json")];
    writeFileSync(labelled, split.labels);
    const scoring = Bun.spawnSync([runner, "compare-score", "--run", records, "--labels", labelled, "--out", out]);
    if (scoring.exitCode !== 0) failure = `compare-score: ${scoring.stderr.toString().slice(0, 2000)}`;
    else scores = JSON.parse(readFileSync(out, "utf8")).scores;
}
if (!process.argv.includes("--keep-arms")) rmSync(arms, { recursive: true, force: true });
writeFileSync(
    join(dir, "run.json"),
    `${JSON.stringify(
        {
            variant: variantName,
            day: BUDGET ? `budget-${STATEMENTS}` : 3,
            pauseMs: Number(option("pause") ?? 0),
            harness: IN_PI ? "pi" : "opencode",
            window: WINDOW,
            reads: READS,
            readBytes: READ_BYTES,
            means,
            over: variant.spelled ? "the driver's own file" : (variant.over ?? { user: variant.user, daemon: variant.daemon }),
            seconds: Math.round((Date.now() - started) / 1000),
            failure,
            reports: reports.map(({ age, means, unanswered, stored, fusedSearches, workTurns }) => ({
                age,
                means,
                unanswered,
                stored,
                fusedSearches,
                workTurns: workTurns.length,
                workRequests: workTurns.reduce((n, t) => n + t.requests, 0),
                workBytes: workTurns.reduce((n, t) => n + t.requestBytes, 0),
                workTokens: workTurns.reduce((n, t) => n + t.estimatedInputTokens, 0),
                workProductCalls: workTurns.reduce((n, t) => n + t.productCalls, 0),
            })),
            disk,
        },
        null,
        1,
    )}\n`,
);
for (const of of scores as Record<string, unknown>[]) {
    const { age, means, correctness, missed_evidence, stale_answers, latency, calls, tokens, upkeep_tokens } = of;
    console.log(JSON.stringify({ variant: variantName, age, means, correctness, missed_evidence, stale_answers, latency, calls, tokens, upkeep_tokens }));
}
if (failure !== null) console.log(JSON.stringify({ variant: variantName, failure }));
process.exit(failure === null ? 0 : 1);

/** The bytes of the first block of a tag in a request's messages, tags included; 0 where there is none. */
function span(text: string, tag: string): number {
    const open = text.indexOf(`<${tag}>`);
    const close = text.indexOf(`</${tag}>`, open);
    return open < 0 || close < 0 ? 0 : Buffer.byteLength(text.slice(open, close)) + tag.length + 3;
}
