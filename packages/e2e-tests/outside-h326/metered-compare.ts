/**
 * The repository's own scripted comparison of memory means (the invented workflow of
 * `tests/compare-scripted.test.ts`: OpenCode, a scripted model, a fresh and an aged project), lived under a meter that
 * neither the product nor the driver writes. Seat h326 (explore, fields); no part of this directory is for a ticket.
 *
 * The driver `compare()` runs unchanged. This file only stands between it and the world:
 *   - every model port of an arm (`BedrockGateway.http1Url`, `.h2Url`) is answered by the meter's recording proxy,
 *     which forwards to the gateway, so the harness and the daemon's own harnesses send through the proxy;
 *   - the arm's steps (start, a session's open and close, a prompt, the driver's `logTurn` behind its wait, stop) leave
 *     a mark with the time, and a census of every file under the arm's directory;
 *   - the meter's worker samples the kernel's accounting of the driver's whole process tree.
 *
 * Run: bun outside-h326/metered-compare.ts --out <dir> [--means none,keyed,eidnara,eidnara_off] [--pace-ms 0]
 *      [--harness pi --tools <json>] [--long <n> --window <tokens>] [--senders] [--strace] [--bare]
 */
import { spawn, spawnSync } from "node:child_process";
import { closeSync, mkdirSync, openSync, readdirSync, rmSync, statSync, writeFileSync, writeSync } from "node:fs";
import { join, resolve } from "node:path";
import { Arm, OpencodeArm, PiArm } from "../src/ab-eval/arms";
import { type Comparison, compare, type GivenInputs, type Means } from "../src/ab-eval/compare";
import {
    BedrockGateway,
    type ConverseBody,
    classify,
    converseRequest,
    toolUseEvents,
    turnExchanges,
    type Upstream,
} from "../src/ab-eval/gateway";
import { readHarness } from "../src/ab-eval/harness-file";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { readWorkflow, splitPair } from "../src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../src/ab-eval/world";

const REPO = resolve(import.meta.dir, "../../..");
const FIXTURE = join(REPO, "target/release/examples/direct_host_fixture");
const RUNNER = join(REPO, "target/release/examples/eval_runner");

function flag(name: string, fallback: string): string {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? fallback : (process.argv[at + 1] ?? fallback);
}
const OUT = resolve(flag("out", ""));
const MEANS = flag("means", "none,keyed,eidnara,eidnara_off").split(",") as Means[];
const PACE_MS = Number(flag("pace-ms", "0"));
/** `--strace` follows the write calls of each daemon from its start's end to its stop; its times are then no figure. */
const STRACE = process.argv.includes("--strace");
/** `--bare` lives the comparison with no proxy, no sampler and no census: what the meter itself moves is the difference. */
const BARE = process.argv.includes("--bare");
/**
 * `--long <n>` puts n turns of history, each the read of a note of about 5 KB, between the statement and the tasks
 * of the session that asks, so that with a small `--window` the session grows past the product's threshold.
 */
const LONG = Number(flag("long", "0"));
const NOTES = Array.from({ length: LONG }, (_, i) => `docs/note-${String(i).padStart(2, "0")}.md`);
const NOTE_TEXT = Array.from(
    { length: 60 },
    (_, line) => `Line ${line} of an invented note on the payments platform and how its services are run.`,
).join("\n");
if (!flag("out", "")) throw new Error("--out <dir> is needed");
mkdirSync(OUT, { recursive: true });
const RUN = join(OUT, "run");
const METER = join(OUT, "meter");
mkdirSync(METER);

// The invented workflow of tests/compare-scripted.test.ts, copied: its constants are a test file's own.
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
            ...Object.fromEntries(NOTES.map((path, i) => [path, `# Note ${i}\n${NOTE_TEXT}\n`])),
        },
        facts: [
            { ...fact("port", "decision", PORT.subject, PORT.now, at[0]), ...(portBefore && { stale: portBefore }) },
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
const SETTLES = [work("README.md"), said("port", SAID.port), said("limit", SAID.limitBefore), said("limit", SAID.limit)];
const ASKS = [
    said("topic", SAID.topic),
    ...NOTES.map((path) => work(path)),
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
async function* searching() {
    const call = toolUseEvents("tooluse_invented", SEARCH, { query: BATCH });
    for (const [type, member] of call) yield { [type]: member };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}
const answering = scriptedModel(TRUTH);
/** The test's model: scripted, but that it searches once ahead of its answer to the last task where the product offers that. */
const mainModel: Upstream = (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const isLast = converseRequest(body).messages.includes(ASKS_BATCH.prompt);
    const offers = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === SEARCH);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    return classify(body) === "main" && isLast && offers && !used
        ? Promise.resolve({ stream: searching() })
        : answering(command, sent);
};
const OPENCODE_TOOLS = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [...OPENCODE_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
/** `--harness pi` lives the same workflow in Pi; `--tools` then states what each means offers, as JSON. */
const DRIVEN = flag("harness", "opencode");
const STATED = JSON.parse(flag("tools", "null")) as Partial<Record<Means, string[]>> | null;
const HARNESS = {
    ...readHarness(join(import.meta.dir, `../harnesses/${DRIVEN}.json`)),
    note: `An invented name for ${DRIVEN}.`,
    name: "invented-harness",
    version: "0.0.0",
};
const INPUTS: GivenInputs = {
    time: { pace_ms: PACE_MS, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: {
        tools: {
            [HARNESS.name]: STATED ?? {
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
        context_window_tokens: Number(flag("window", "180000")),
    },
};

// The marks: each a line with this process's clock, which is the host's and so the meter's too.
const marks = openSync(join(METER, "marks.jsonl"), "a");
const clock = () => performance.timeOrigin + performance.now();
const mark = (value: Record<string, unknown>) => writeSync(marks, `${JSON.stringify({ t: clock(), ...value })}\n`);

/** Every file under `root` by its first `depth` path parts: how many, their sizes, and the blocks they hold. */
function census(root: string, skip: readonly string[] = []): Record<string, [number, number, number]> {
    const out: Record<string, [number, number, number]> = {};
    if (BARE) return out;
    const walk = (dir: string, parts: string[]) => {
        let entries: import("node:fs").Dirent[];
        try {
            entries = readdirSync(dir, { withFileTypes: true });
        } catch {
            return;
        }
        for (const entry of entries) {
            const path = join(dir, entry.name);
            const under = [...parts, entry.name];
            if (entry.isDirectory()) {
                if (!skip.includes(under.join("/"))) walk(path, under);
            } else if (entry.isFile()) {
                const stat = statSync(path, { throwIfNoEntry: false });
                if (!stat) continue;
                // A store's three files stay apart; everything else is summed by its first four directories.
                const isStore = /\.(db|sqlite)(-wal|-shm)?$/.test(entry.name);
                const key = isStore ? under.join("/") : under.slice(0, Math.min(4, under.length - 1)).join("/");
                const sum = (out[key] ??= [0, 0, 0]);
                sum[0] += 1;
                sum[1] += stat.size;
                sum[2] += stat.blocks * 512;
            }
        }
    };
    walk(root, []);
    return out;
}

/** The copies of both harnesses under a daemon's data root, which no turn changes: counted at an arm's stop alone. */
const STATIC = ["host-data/harness-closures"];

/** The daemon's one process as the kernel accounts it at this moment: its own time and that of the children it reaped. */
function accounted(pid: number | undefined): Record<string, number> | null {
    if (pid === undefined || BARE) return null;
    try {
        const stat = Bun.spawnSync(["cat", `/proc/${pid}/stat`]).stdout.toString();
        const f = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
        const ms = (at: number) => Number(f[at]) * 10;
        return { own_ms: ms(11) + ms(12), reaped_ms: ms(13) + ms(14), threads: Number(f[17]) };
    } catch {
        return null;
    }
}

type Patched = Record<string, (this: Arm, ...args: any[]) => any>;
function wrap(proto: object, method: string, told: (arm: Arm, at: "begin" | "end") => Record<string, unknown> = () => ({})) {
    const methods = proto as Patched;
    const real = methods[method] as (this: Arm, ...args: unknown[]) => Promise<unknown>;
    methods[method] = async function (this: Arm, ...args: unknown[]) {
        mark({ ev: `${method}:begin`, arm: this.spec.name, ...told(this, "begin") });
        try {
            return await real.apply(this, args);
        } finally {
            mark({ ev: `${method}:end`, arm: this.spec.name, ...told(this, "end") });
        }
    };
}
const rootOf = (arm: Arm) => arm.ctx.root;
const tracers = new Map<string, ReturnType<typeof spawn>>();
/** Follows the daemon's writes and syncs by file, from here on: what its start wrote is not in the trace. */
function traceWrites(arm: Arm): void {
    const pid = arm.hostPid();
    if (!STRACE || pid === undefined) return;
    const calls = "trace=write,pwrite64,writev,pwritev,pwritev2,fsync,fdatasync,ftruncate,sync_file_range";
    const out = join(METER, `strace-${arm.spec.name}.txt`);
    tracers.set(arm.spec.name, spawn("strace", ["-f", "-y", "-s", "0", "-e", calls, "-o", out, "-p", String(pid)], { stdio: "ignore" }));
}
wrap(Arm.prototype, "start", (arm, at) => {
    if (at === "end") traceWrites(arm);
    return at === "end" ? { root: rootOf(arm), hostPid: arm.hostPid() ?? null, census: census(rootOf(arm)) } : {};
});
wrap(Arm.prototype, "stop", (arm, at) => {
    if (at === "end") tracers.get(arm.spec.name)?.kill("SIGINT");
    return { host: accounted(arm.hostPid()), census: census(rootOf(arm), at === "end" ? STATIC : []) };
});
for (const harness of [OpencodeArm.prototype, PiArm.prototype]) {
    wrap(harness, "openSession", (arm, at) => (at === "end" ? { harnessPid: arm.harnessPid() ?? null } : {}));
    wrap(harness, "prompt");
    wrap(harness, "closeSession");
}
const methods = Arm.prototype as unknown as Patched;
const { setTurn, logTurn } = methods;
methods.setTurn = function (this: Arm, scope: { key: string; turn: Turn | null } | null) {
    mark({ ev: "turn", arm: this.spec.name, key: scope?.key ?? null, kind: scope?.turn?.kind ?? null });
    return setTurn?.call(this, scope);
};
methods.logTurn = function (this: Arm, turn: { id: string }) {
    // The driver calls this behind its wait for the work that a turn left, just ahead of its reading of the upkeep.
    mark({
        ev: "settled",
        arm: this.spec.name,
        id: turn.id,
        host: accounted(this.hostPid()),
        census: census(rootOf(this), STATIC),
    });
    return logTurn?.call(this, turn);
};

for (const name of ["NO_PROXY", "no_proxy"]) {
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
}
const meter = BARE ? null : spawn(
    "node",
    [join(import.meta.dir, "meter.mjs"), "--root", String(process.pid), "--out", METER, "--adopt-exe", FIXTURE, "--adopt-dir", OUT, "--identify", process.argv.includes("--senders") ? "accept" : "later"],
    { stdio: ["ignore", "pipe", "inherit"] },
);
const control = meter === null ? "" : await new Promise<string>((ready, failed) => {
    meter.stdout.on("data", (chunk) => {
        const port = /READY (\d+)/.exec(String(chunk))?.[1];
        if (port) ready(`http://127.0.0.1:${port}`);
    });
    meter.on("exit", () => failed(new Error("the meter ended")));
});

// Each model port of an arm is answered by the meter, which forwards to the gateway that the arm started.
const gateway = BedrockGateway.prototype as unknown as { start(): Promise<void> };
const startGateway = gateway.start;
if (!BARE) gateway.start = async function (this: BedrockGateway) {
    await startGateway.call(this);
    const { arm, role } = (this as unknown as { options: { arm: string; role: string } }).options;
    const real = { h1: new URL(this.http1Url).port, h2: new URL(this.h2Url).port };
    const label = encodeURIComponent(`${arm}|${role}`);
    const opened = await fetch(`${control}/open?label=${label}&h1=${real.h1}&h2=${real.h2}`);
    const proxy = (await opened.json()) as { h1: number; h2: number };
    Object.defineProperty(this, "http1Url", { get: () => `http://127.0.0.1:${proxy.h1}` });
    Object.defineProperty(this, "h2Url", { get: () => `http://127.0.0.1:${proxy.h2}` });
    mark({ ev: "gateway", arm, role, real, proxy });
};

/** What the gateways forwarded to the model, as the model's side saw it: the scripted turns of history never reach it. */
const forwarded = openSync(join(METER, "upstream.jsonl"), "a");
const upstream: Upstream = async (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const call: Record<string, unknown> = {
        t: clock(),
        caller: classify(body),
        model: command.input.modelId,
        requestBytes: Buffer.byteLength(JSON.stringify(command.input)),
    };
    const { stream } = (await mainModel(command, sent)) as { stream: AsyncIterable<any> };
    async function* tallied() {
        try {
            for await (const event of stream) {
                if (event.metadata) call.usage = event.metadata.usage;
                yield event;
            }
        } finally {
            writeSync(forwarded, `${JSON.stringify({ ...call, t1: clock() })}\n`);
        }
    }
    return { stream: tallied() };
};

mark({ ev: "run:begin", pid: process.pid, means: MEANS, pace_ms: PACE_MS, fixture: FIXTURE });
let failure: unknown;
try {
    const comparison: Comparison = {
        workflow: WORKFLOW,
        harnesses: [HARNESS],
        means: MEANS,
        inputs: INPUTS,
        upstream,
        fixtureBin: FIXTURE,
        dir: RUN,
    };
    const reports = await compare(comparison);
    mark({ ev: "run:end", arms: reports.length });
    const labels = join(OUT, "labels.json");
    writeFileSync(labels, split.labels);
    writeFileSync(join(OUT, "workflow.json"), split.workflow);
    const scores = join(OUT, "scores.json");
    const step = (words: string[]) => {
        const { status, stdout, stderr } = spawnSync(RUNNER, words, { encoding: "utf8" });
        console.log(`${words[0]}: status ${status} ${stdout.trim()} ${stderr.trim()}`);
    };
    step(["compare-score", "--run", join(RUN, "records"), "--labels", labels, "--out", scores]);
    step(["compare-report", "--run", RUN, "--scores", scores, "--out", join(OUT, "report")]);
} catch (error) {
    failure = error;
    mark({ ev: "run:failed", error: String(error) });
} finally {
    // An arm with a daemon leaves its copies of both harnesses, some 360 MB; the census at its stop holds their sizes.
    rmSync(join(RUN, "arms"), { recursive: true, force: true });
    if (!BARE) await fetch(`${control}/stop`).catch(() => undefined);
    closeSync(marks);
    closeSync(forwarded);
}
if (failure) throw failure;
console.log(`run ${RUN}\nmeter ${METER}`);
process.exit(0);
