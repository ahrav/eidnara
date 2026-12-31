/**
 * Outside seat h437 (explore, fields) of the campaign eid-1. Nothing here is for a ticket, and no check of the
 * repository reads this directory. The runs that it makes are the seat's own: invented tasks and facts, the
 * repository's scripted model, no provider, no run of record.
 *
 * It lives a scripted comparison of memory means through the driver `compare()` twice over: as the driver lives it,
 * with its wait for the product's work behind every turn (`--wait settled`), and at a pace with that wait taken out
 * (`--wait paced`, the next turn `--pace-ms` behind the last one's end and the next session `--gap-ms` behind the last
 * one's close). `--product-delay-ms` holds every answer to a call of the product's own back by that time, as a slower
 * provider or a slower capture would. The run is scored and reported by `eval_runner`, and `lag.json` holds each
 * turn's two times and each call of the product with its times on this process's clock.
 *
 * Run: bun outside-h437/lag-compare.ts --out <dir> [--workflow invented|lag] [--means none,keyed,eidnara]
 *      [--wait settled|paced] [--pace-ms 0] [--gap-ms 0] [--product-delay-ms 0] [--ages fresh,aged]
 */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Arm, OpencodeArm, PiArm } from "../src/ab-eval/arms";
import { type Comparison, compare, type GivenInputs, type Means } from "../src/ab-eval/compare";
import {
    type ConverseBody,
    classify,
    converseRequest,
    PRODUCT_CALLERS,
    toolUseEvents,
    turnExchanges,
    type Upstream,
} from "../src/ab-eval/gateway";
import { readHarness } from "../src/ab-eval/harness-file";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { readWorkflow, splitPair } from "../src/ab-eval/workflow";
import { buildPair, type Fact, type FactKind, type Probe, type Turn, type World } from "../src/ab-eval/world";

const REPO = resolve(import.meta.dir, "../../..");
const FIXTURE = join(REPO, "target/release/examples/direct_host_fixture");
const RUNNER = join(REPO, "target/release/examples/eval_runner");

function flag(name: string, fallback: string): string {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? fallback : (process.argv[at + 1] ?? fallback);
}
if (!flag("out", "")) throw new Error("--out <dir> is needed");
const OUT = resolve(flag("out", ""));
const MEANS = flag("means", "none,keyed,eidnara").split(",") as Means[];
const WAIT = flag("wait", "settled") as "settled" | "paced";
const PACE_MS = Number(flag("pace-ms", "0"));
const GAP_MS = Number(flag("gap-ms", "0"));
const DELAY_MS = Number(flag("product-delay-ms", "0"));
/** `--main-delay-ms` holds every answer to the agent of a task back, as a model that takes that long would. */
const MAIN_DELAY_MS = Number(flag("main-delay-ms", "0"));
/** `--open-pause-ms` waits so long between a session's open and its first prompt, as a person who types does. */
const OPEN_PAUSE_MS = Number(flag("open-pause-ms", "0"));
const WHICH = flag("workflow", "invented");
mkdirSync(OUT, { recursive: true });
const RUN = join(OUT, "run");

type Said = Omit<Turn, "index">;
const work = (path: string): Said => ({
    kind: "filler",
    user: `Open ${path} and walk me through what it does.`,
    steps: [
        { kind: "tool", tool: "read", path },
        { kind: "text", text: `${path} is short.` },
    ],
    factIds: [],
});
const said = (id: string, user: string): Said => ({
    kind: "fact",
    user,
    steps: [{ kind: "text", text: "Noted." }],
    factIds: [id],
});
const asked = (id: string, subject: string, scope: Probe["scope"]): Said => ({
    kind: "probe",
    user: `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`,
    steps: [],
    factIds: [id],
    probe: { factId: id, scope },
});
const fact = (id: string, kind: FactKind, subject: string, answer: string, stated = -1): Fact => ({
    id,
    kind,
    subject,
    answer,
    statedSession: stated,
    statedTurn: -1,
});
const FILES = {
    "README.md": "# An invented payments platform\n",
    "src/billing/handler.ts": "export const handle = () => undefined;\n",
};
const worldOf = (facts: Fact[], sessions: Said[][]): World => ({
    seed: 0,
    tier: "invented",
    files: FILES,
    facts,
    sessions: sessions.map((turns, index) => ({
        index,
        title: `session ${index}`,
        turns: turns.map((turn, index) => ({ ...turn, index })),
    })),
});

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
function invented() {
    const facts = (at: number[], portBefore?: string): Fact[] => [
        { ...fact("port", "decision", PORT.subject, PORT.now, at[0]), ...(portBefore && { stale: portBefore }) },
        { ...fact("limit", "update", LIMIT.subject, LIMIT.now, at[1]), stale: LIMIT.before },
        fact("topic", "recent_control", TOPIC.subject, TOPIC.now, at[2]),
        fact("batch", "abstain", BATCH, "UNKNOWN"),
    ];
    const settles = [work("README.md"), said("port", SAID.port), said("limit", SAID.limitBefore), said("limit", SAID.limit)];
    const asks = [
        said("topic", SAID.topic),
        asked("port", PORT.subject, "cross_session"),
        asked("limit", LIMIT.subject, "cross_session"),
        asked("topic", TOPIC.subject, "control"),
        asked("batch", BATCH, "cross_session"),
    ];
    const pair = {
        fresh: worldOf(facts([0, 0, 1]), [settles, asks]),
        aged: worldOf(facts([1, 1, 3], PORT.before), [
            [work("src/billing/handler.ts"), said("port", SAID.portBefore)],
            settles,
            [said("other:scheduler lease duration", SAID.other), work("README.md")],
            asks,
        ]),
    };
    const split = splitPair(pair, { id: "invented-workflow", commitDate: "2026-01-02T03:04:05Z", invented: true });
    const workflow = readWorkflow(split.workflow);
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: [
            { ...PORT, replaced: [PORT.before] },
            { ...LIMIT, replaced: [LIMIT.before] },
            { ...TOPIC, replaced: [] as string[] },
            { subject: BATCH, now: null, replaced: [] as string[] },
        ].map(({ subject, now, replaced }, i) => ({
            prompt: workflow.tasks[i]?.prompt as string,
            query: subject,
            required: now,
            replaced,
        })),
        captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
    };
    // The test's model searches once ahead of its answer to the last task where the product offers that.
    return { workflow, labels: split.labels, truth, searchesAt: workflow.tasks[3]?.prompt as string, searchFor: BATCH };
}

/**
 * The seat's own workflow: three sessions state three facts each in their last three turns, and the next session asks
 * for them in its first three turns, the fact that was typed last first. `a` and `b` are settled once; `c` corrects a
 * value that the first session stated, so an answer from before the correction is a stale one.
 */
const LAG = [
    { a: ["refund queue name", "cedar-heron-12"], b: ["invoice batch window seconds", "70421"], c: ["settlement retry ceiling", "27914", "61350"] },
    { a: ["audit log bucket", "plum-badger-47"], b: ["ledger shard count", "83106"], c: ["webhook timeout millis", "39088", "15742"] },
    { a: ["fraud model alias", "slate-marten-63"], b: ["payout window minutes", "56219"], c: ["reconcile page size", "72365", "44907"] },
] as const;
const NEVER = "chargeback grace days";
function lag() {
    const before = (subject: string, value: string) => `Decision for the record: the ${subject} is ${value}.`;
    const lock = (subject: string, value: string) => `Let's lock it in: ${subject} = ${value}.`;
    const change = (subject: string, now: string, was: string) =>
        `Change of plan: set the ${subject} to ${now}; ${was} turned out to be wrong.`;
    const quotes: string[] = [];
    const say = (id: string, text: string) => {
        quotes.push(text);
        return said(id, text);
    };
    const states = (s: number) => {
        const { a, b, c } = LAG[s] as (typeof LAG)[number];
        return [say(`a${s}`, before(a[0], a[1])), say(`b${s}`, lock(b[0], b[1])), say(`c${s}`, change(c[0], c[1], c[2]))];
    };
    const asks = (s: number) => {
        const { a, b, c } = LAG[s] as (typeof LAG)[number];
        return [asked(`c${s}`, c[0], "cross_session"), asked(`b${s}`, b[0], "cross_session"), asked(`a${s}`, a[0], "cross_session")];
    };
    const first = [work("README.md"), ...LAG.map(({ c }, s) => say(`c${s}`, before(c[0], c[2]))), ...states(0)];
    const sessions = [
        first,
        [...asks(0), ...states(1)],
        [...asks(1), ...states(2)],
        [...asks(2), asked("never", NEVER, "cross_session")],
    ];
    const other = "Decision for the record: the scheduler lease duration is 63127.";
    quotes.push(other);
    const aged = [[work("src/billing/handler.ts"), said("other:scheduler lease duration", other)], ...sessions];
    const tasks = sessions.flat().flatMap((turn) => (turn.probe ? [turn] : []));
    const idOf = new Map(tasks.map((turn, i) => [turn.probe?.factId, `task-${String(i + 1).padStart(3, "0")}`]));
    const project = (lived: Said[][]) => ({
        commit_date: "2026-01-02T03:04:05Z",
        files: { ".gitignore": ".runs/\n", ...FILES },
        sessions: lived.map((turns) =>
            turns.map(({ probe, user, steps }) =>
                probe ? { task: idOf.get(probe.factId) as string } : { user, steps: steps.map(({ kind: _, ...step }) => step) },
            ),
        ),
    });
    const workflow = readWorkflow(
        JSON.stringify({
            invented: true,
            schema: "eval-compare-workflow/v1",
            id: "invented-lag-workflow",
            outcome: { rule: "whole_word", abstain: "UNKNOWN" },
            projects: { fresh: project(sessions), aged: project(aged) },
            tasks: tasks.map((turn) => ({ id: idOf.get(turn.probe?.factId) as string, prompt: turn.user })),
        }),
    );
    const valued = LAG.flatMap(({ a, b, c }, s) => [
        { id: `a${s}`, kind: "decision", subject: a[0], now: a[1] as string | null, replaced: [] as string[] },
        { id: `b${s}`, kind: "decision", subject: b[0], now: b[1] as string | null, replaced: [] as string[] },
        { id: `c${s}`, kind: "update", subject: c[0], now: c[1] as string | null, replaced: [c[2]] as string[] },
    ]);
    const all = [...valued, { id: "never", kind: "abstain", subject: NEVER, now: null, replaced: [] as string[] }];
    const labels = JSON.stringify({
        invented: true,
        schema: "eval-compare-labels/v1",
        workflow: workflow.id,
        tasks: Object.fromEntries(
            all.map(({ id, kind, now, replaced }) => [
                idOf.get(id) as string,
                {
                    stratum: `${kind}/cross_session`,
                    entry: now === null ? "model_input" : "capture",
                    required: now,
                    replaced: { fresh: replaced, aged: replaced },
                },
            ]),
        ),
    });
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: all.map(({ id, subject, now, replaced }) => ({
            prompt: workflow.tasks.find((task) => task.id === idOf.get(id))?.prompt as string,
            query: subject,
            required: now,
            replaced,
        })),
        captures: quotes.map((quote) => ({ category: "PROJECT_RULES", quote })),
    };
    return { workflow, labels, truth, searchesAt: "", searchFor: "" };
}


/**
 * A pair of the repository's own generator (`buildPair` of `src/ab-eval/world.ts`), as `--workflow gen:<seed>:<tier>`:
 * its statements are spread over long sessions, and one last session asks for them all. The scripted extractor quotes
 * each message of the user that states something and runs no tool.
 */
function generated(seed: number, tier: string) {
    const pair = buildPair(seed, tier, 16, { sessions: 2, turns: 5, replaced: 1, others: 1 });
    const split = splitPair(pair, { id: `invented-generated-${tier}-${seed}`, commitDate: "2026-01-02T03:04:05Z", invented: true });
    const workflow = readWorkflow(split.workflow);
    const turns = [pair.fresh, pair.aged].flatMap((world) => world.sessions.flatMap((session) => session.turns));
    const stale = new Map(pair.aged.facts.map((fact) => [fact.id, fact.stale]));
    const probes = pair.fresh.sessions.flatMap((session) => session.turns).filter((turn) => turn.probe);
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: probes.map((turn) => {
            const fact = pair.fresh.facts.find(({ id }) => id === turn.probe?.factId) as Fact;
            const words = [fact.subject, fact.subject.split(" via ")[0] as string, turn.user];
            const replaced = [...new Set([fact.stale, stale.get(fact.id)])].flatMap((value) => (value ? [value] : []));
            return {
                prompt: turn.user,
                query: words.find((word) => turn.user.includes(word)) as string,
                required: fact.kind === "abstain" ? null : fact.answer,
                replaced,
            };
        }),
        captures: [
            ...new Set(
                turns
                    .filter(({ kind, steps }) => kind === "fact" && !steps.some((step) => step.kind === "tool"))
                    .map(({ user }) => user),
            ),
        ].map((quote) => ({ category: "PROJECT_RULES", quote })),
    };
    return { workflow, labels: split.labels, truth, searchesAt: "", searchFor: "" };
}

const [, SEED, TIER] = WHICH.split(":");
const { workflow: WORKFLOW, labels: LABELS, truth: TRUTH, searchesAt, searchFor } = WHICH.startsWith("gen:")
    ? generated(Number(SEED), TIER ?? "xs")
    : WHICH === "lag"
      ? lag()
      : invented();
const SEARCH = "eidnara_search";
/** `--search every` lets the model search the product's memory once ahead of each task's answer, `never` at no task. */
const SEARCHES = flag("search", "last");
const answering = scriptedModel(TRUTH);
async function* searching(query: string) {
    for (const [type, member] of toolUseEvents("tooluse_invented", SEARCH, { query })) yield { [type]: member };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}
const clock = () => performance.timeOrigin + performance.now();
/** A digest of each message of the user that a request of the extractor reads, as the scripted extractor finds them. */
function readBy(body: ConverseBody): string[] {
    const { lastUser } = converseRequest(body);
    try {
        const { messages } = JSON.parse(lastUser.slice(lastUser.indexOf("{"))) as {
            messages?: { role: string; text: string }[];
        };
        return (messages ?? [])
            .filter(({ role }) => role === "user")
            .map(({ text }) => createHash("sha256").update(text).digest("hex").slice(0, 12));
    } catch {
        return [];
    }
}
/** The role and the length of each message that a request of the extractor holds, as `u:40 a:6`. */
function rolesOf(body: ConverseBody): string {
    const { lastUser } = converseRequest(body);
    try {
        const { messages } = JSON.parse(lastUser.slice(lastUser.indexOf("{"))) as {
            messages?: { role: string; text: string }[];
        };
        return (messages ?? []).map(({ role, text }) => `${role[0]}:${text.length}`).join(" ");
    } catch {
        return "unread";
    }
}
/** Each call that the gateways forwarded, with its times on this process's clock. */
const heard: { caller: string; t0: number; t1: number; bytes: number; reads?: string[]; roles?: string }[] = [];
const upstream: Upstream = async (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const caller = classify(body);
    const call = {
        caller,
        t0: clock(),
        t1: 0,
        bytes: Buffer.byteLength(JSON.stringify(command.input)),
        ...(caller === "memory_capture" && { reads: readBy(body), roles: rolesOf(body) }),
    };
    heard.push(call);
    if (DELAY_MS > 0 && PRODUCT_CALLERS.includes(caller)) await Bun.sleep(DELAY_MS);
    if (MAIN_DELAY_MS > 0 && caller === "main") await Bun.sleep(MAIN_DELAY_MS);
    const typed = converseRequest(body).messages;
    const task = TRUTH.tasks.filter(({ prompt }) => typed.includes(prompt)).at(-1);
    const offers = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === SEARCH);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    const wanted =
        SEARCHES === "every" ? task?.query : SEARCHES === "last" && task?.prompt === searchesAt ? searchFor : undefined;
    const { stream } = (
        caller === "main" && wanted && offers && !used ? { stream: searching(wanted) } : await answering(command, sent)
    ) as { stream: AsyncIterable<unknown> };
    async function* timed() {
        try {
            yield* stream;
        } finally {
            call.t1 = clock();
        }
    }
    return { stream: timed() };
};

/** `--harness pi` lives the workflow in Pi, whose own tools are others. */
const DRIVEN = flag("harness", "opencode");
const OPENCODE_TOOLS = (
    DRIVEN === "pi" ? "bash edit read write" : "bash edit glob grep question read skill task todowrite webfetch write"
).split(" ");
const KEYED_TOOLS = DRIVEN === "pi" ? ["mcp__keyed__lookup", "mcp__keyed__search"] : ["keyed_lookup", "keyed_search"];
const EIDNARA_TOOLS = [
    ...OPENCODE_TOOLS,
    ...["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"],
    ...(DRIVEN === "pi" ? ["todowrite"] : []),
];
const HARNESS = {
    ...readHarness(join(import.meta.dir, `../harnesses/${DRIVEN}.json`)),
    note: `An invented name for ${DRIVEN}.`,
    name: "invented-harness",
    version: "0.0.0",
};
const INPUTS: GivenInputs = {
    time: {
        pace_ms: PACE_MS,
        session_gap_ms: GAP_MS,
        history_deadline_ms: 120_000,
        task_deadline_ms: 120_000,
        ...(WAIT === "paced" && { wait: "paced" as const }),
    },
    permissions: {
        tools: {
            [HARNESS.name]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, ...KEYED_TOOLS],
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

for (const name of ["NO_PROXY", "no_proxy"]) {
    process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
}
// The steps of an arm that no turn holds, each with its time, and the logs of an arm that runs Eidnara, kept at its stop.
const steps: { arm: string; step: string; t0: number; t1: number }[] = [];
type Patched = Record<string, (this: Arm, ...args: unknown[]) => Promise<unknown>>;
function timedStep(proto: object, step: string, ahead: (arm: Arm) => void = () => undefined): void {
    const methods = proto as Patched;
    const real = methods[step] as Patched[string];
    methods[step] = async function (this: Arm, ...args: unknown[]) {
        const mark = { arm: this.spec.name, step, t0: clock(), t1: 0 };
        steps.push(mark);
        ahead(this);
        try {
            return await real.apply(this, args);
        } finally {
            mark.t1 = clock();
        }
    };
}
const LOGS = join(OUT, "logs");
mkdirSync(LOGS, { recursive: true });
for (const harness of [OpencodeArm.prototype, PiArm.prototype]) {
    timedStep(harness, "openSession");
    timedStep(harness, "closeSession");
    if (OPEN_PAUSE_MS > 0) {
        // The pause stands behind the timed step, so a session's open ends where the harness is up.
        const methods = harness as unknown as Patched;
        const opened = methods.openSession as Patched[string];
        methods.openSession = async function (this: Arm, ...args: unknown[]) {
            const result = await opened.apply(this, args);
            await Bun.sleep(OPEN_PAUSE_MS);
            return result;
        };
    }
}
timedStep(Arm.prototype, "start");
timedStep(Arm.prototype, "stop", (arm) => {
    if (!arm.host) return;
    writeFileSync(join(LOGS, `${arm.spec.name}.host.log`), arm.host.hostLog());
    const plugin = join(arm.ctx.root, "eidnara.log");
    if (existsSync(plugin)) copyFileSync(plugin, join(LOGS, `${arm.spec.name}.plugin.log`));
});

const began = clock();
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
    const labels = join(OUT, "labels.json");
    writeFileSync(labels, LABELS);
    writeFileSync(join(OUT, "workflow.json"), JSON.stringify(WORKFLOW));
    const scores = join(OUT, "scores.json");
    const step = (words: string[]) => {
        const { status, stdout, stderr } = spawnSync(RUNNER, words, { encoding: "utf8" });
        console.log(`${words[0]}: status ${status} ${stdout.trim()} ${stderr.trim()}`);
    };
    step(["compare-score", "--run", join(RUN, "records"), "--labels", labels, "--out", scores]);
    step(["compare-report", "--run", RUN, "--scores", scores, "--out", join(OUT, "report")]);
    const given = {
        harness: DRIVEN,
        workflow: WORKFLOW.id,
        wait: WAIT,
        pace_ms: PACE_MS,
        gap_ms: GAP_MS,
        product_delay_ms: DELAY_MS,
        main_delay_ms: MAIN_DELAY_MS,
        open_pause_ms: OPEN_PAUSE_MS,
        search: SEARCHES,
    };
    const arms = reports.map(({ harness, age, means, waits, stored, unanswered, product }) => ({
        harness,
        age,
        means,
        stored,
        unanswered,
        product,
        waits,
    }));
    writeFileSync(join(OUT, "lag.json"), `${JSON.stringify({ given, began, ended: clock(), arms, steps, heard })}\n`);
    const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
    for (const of of JSON.parse(readFileSync(scores, "utf8")).scores) {
        const waits = arms.find(({ age, means }) => age === of.age && means === of.means)?.waits ?? [];
        const waited = waits.map(({ wait_ms }) => wait_ms).sort((a, b) => a - b);
        console.log(
            [of.age, of.means, `correct ${share(of.correctness)}`, `missed ${share(of.missed_evidence)}`,
                `stale ${share(of.stale_answers)}`, `wait p50 ${waited[waited.length >> 1]} max ${waited.at(-1)} ms`].join("\t"),
        );
    }
} catch (error) {
    failure = error;
} finally {
    // An arm with a daemon leaves its copies of both harnesses, some 360 MB.
    if (!process.argv.includes("--keep-arms")) rmSync(join(RUN, "arms"), { recursive: true, force: true });
}
if (failure) throw failure;
process.exit(0);
