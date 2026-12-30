/**
 * Seat h332: the driver. For each case it starts a daemon of its own on a fresh data root, writes a Pi session file,
 * runs the harness as a child process, restarts a child that ended itself, and keeps what each side held at each turn.
 * It then lays each case beside the run without a fault.
 *
 * Run from packages/e2e-tests: bun outside-h332/driver.ts <out-dir> [name-filter]
 */
import { cpSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { awaitStore, BASE_MS, userConfig } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import type { Cut, Spec } from "./child-pi";
import { accounts, type DaemonView, type Json, MARK, readEvents, SENTENCE, sha, spans, textFor } from "./lib";

const OUT = process.argv[2] ?? join(process.env.HOME as string, "research/outside/h332");
const FILTER = process.argv[3];
const COUNT = 80;
const TOKENS = 400;
const TURNS = 6;
mkdirSync(join(OUT, "cases"), { recursive: true });

interface Case {
    name: string;
    scenario: Spec["scenario"];
    cut?: Cut;
    /** A walk's cuts, one a turn at most. */
    cuts?: Cut[];
    quietFrom: number;
    actTurn?: number;
    back?: Spec["back"];
    fork?: Spec["fork"];
    /** What the stored answers and the first turns say of the window: 172,000 of 200,000 begins a summary, 20,000 begins none. */
    pressure?: number;
    inputs?: number[];
    /** The number of a stored assistant message that calls a tool; the message behind it is the result. */
    toolAt?: number;
    /** How many turns the case has; six where unset. */
    turns?: number;
    /** Settings of the user's file for this case. */
    config?: Json;
    child?: string;
}

const usageOf = (input: number) => ({
    input,
    output: 0,
    cacheRead: 0,
    cacheWrite: 0,
    totalTokens: input,
    cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
});
const message = (n: number, timestamp: number, input: number): Json =>
    n % 2 === 1
        ? { role: "user", content: [{ type: "text", text: textFor(n, TOKENS) }], timestamp }
        : {
              role: "assistant",
              content: [{ type: "text", text: textFor(n, TOKENS) }],
              api: "anthropic-messages",
              provider: "anthropic",
              model: "claude-sonnet-4-5",
              usage: usageOf(input),
              stopReason: "stop",
              timestamp,
          };

/** The stored step that calls `read`, and its result, whose number is in the call's id. */
const stored = (n: number, timestamp: number, input: number, toolAt: number | undefined): Json =>
    n === toolAt
        ? {
              ...message(2, timestamp, input),
              content: [
                  { type: "text", text: textFor(n, TOKENS) },
                  { type: "toolCall", id: `call-${n + 1}`, name: "read", arguments: { path: "out-1.txt" } },
              ],
              stopReason: "toolUse",
          }
        : toolAt !== undefined && n === toolAt + 1
          ? {
                role: "toolResult",
                toolCallId: `call-${n}`,
                toolName: "read",
                content: [{ type: "text", text: textFor(n, TOKENS) }],
                isError: false,
                timestamp,
            }
          : message(n, timestamp, input);

function writeSession(file: string, session: string, project: string, input: number, toolAt?: number): void {
    const lines = [
        { type: "session", version: 3, id: session, timestamp: new Date(BASE_MS).toISOString(), cwd: project },
        ...Array.from({ length: COUNT }, (_, index) => ({
            type: "message",
            id: `m${index + 1}`,
            parentId: index === 0 ? null : `m${index}`,
            timestamp: new Date(BASE_MS + (index + 1) * 1_000).toISOString(),
            message: stored(index + 1, BASE_MS + (index + 1) * 1_000, input, toolAt),
        })),
    ];
    writeFileSync(file, lines.map((line) => `${JSON.stringify(line)}\n`).join(""));
}

async function daemonView(stack: HermeticHostStack, identity: { project_root: string; harness: string; session: string }): Promise<DaemonView> {
    const segments: string[] = [];
    let status: Json = {};
    for (let after = -1; ; ) {
        status = await stack.contextRequest(identity, {
            method: "session.status",
            session_id: identity.session,
            include_history_segments_after_seq: after,
        });
        const rows = (status.history_segments ?? []) as Json[];
        for (const row of rows) {
            after = row.sequence as number;
            segments.push(`${row.sequence}:${row.start_message}-${row.end_message}`);
        }
        if (rows.length === 0) break;
    }
    const { anchors = [] } = (await stack.contextRequest(identity, {
        method: "transform.boundary",
        session_id: identity.session,
    })) as { anchors?: { mid: string; sequence: number }[] };
    const rendered = anchors[0] ? `${anchors[0].sequence}@${anchors[0].mid}` : "none";
    const view = {
        coverage: status.coverage_ordinal,
        boundaryPresent: status.boundary_present,
        maxSequence: status.max_sequence,
        segments,
        rendered,
        pendingDrops: status.pending_drop_count,
    };
    return { sha: sha(view), ...view };
}

const fixtureBin = await buildDirectHostFixture();

async function runCase(test: Case): Promise<Json[]> {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "h332-")));
    const dataDir = join(root, "data");
    mkdirSync(dataDir);
    const stack = await HermeticHostStack.start({ dataDir, fixtureBin, startTimeoutMs: 120_000 });
    const session = "s";
    const project = join(root, "proj");
    const configHome = join(root, "config");
    const isOpenCode = test.child === "child-oc.ts";
    const file = join(root, isOpenCode ? "oc.json" : `${session}.jsonl`);
    const events = join(root, "events.jsonl");
    const identity = { project_root: project, harness: test.child === "child-oc.ts" ? "opencode" : "pi", session };
    const server = Bun.serve({
        port: 0,
        hostname: "127.0.0.1",
        idleTimeout: 200,
        async fetch(request) {
            const { op } = (await request.json()) as { op: string };
            try {
                if (op === "script") await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
                else if (op === "settled") {
                    for (const end = Date.now() + 60_000; await stack.historySummarizerLive(); await Bun.sleep(5))
                        if (Date.now() > end) throw new Error("a summary did not end");
                } else if (op === "daemon") return Response.json(await daemonView(stack, identity));
                else if (op === "crash") await stack.crashHost();
                else if (op === "restart") {
                    await stack.restartHost();
                    await awaitStore(stack, root);
                } else if (op === "pause") await stack.pauseHost();
                else if (op === "resume") await stack.resumeHost();
                else throw new Error(`no op ${op}`);
                return Response.json({ ok: true });
            } catch (error) {
                return Response.json({ error: String(error).slice(0, 400) });
            }
        },
    });
    let current = file;
    let forkedFrom: string | undefined;
    try {
        await awaitStore(stack, root);
        mkdirSync(project, { recursive: true });
        userConfig(configHome, stack.connectionFile, test.config);
        if (!isOpenCode) writeSession(file, session, project, test.pressure ?? 172_000, test.toolAt);
        writeFileSync(join(project, "out-1.txt"), `${MARK} ${SENTENCE.repeat(60)}\n`.repeat(4));
        let startTurn = 1;
        const turns = test.turns ?? TURNS;
        for (let phase = 1; phase <= 6 && startTurn <= turns; phase += 1) {
            const spec: Spec = {
                rpc: `http://127.0.0.1:${server.port}/`,
                events,
                session,
                project,
                file: current,
                configHome,
                startTurn,
                endTurn: turns,
                ...(test.cut && !readEvents(events).some((event) => event.ev === "fault") ? { cut: test.cut } : {}),
                // A cut of a turn that a process has begun has fallen or was passed by.
                ...(test.cuts ? { cuts: test.cuts.filter(({ turn }) => turn >= startTurn) } : {}),
                ...(test.fork ? { fork: test.fork } : {}),
                ...(forkedFrom ? { forkedFrom } : {}),
                quietFrom: test.quietFrom,
                count: COUNT,
                tokens: TOKENS,
                scenario: test.scenario,
                ...(test.actTurn ? { actTurn: test.actTurn } : {}),
                ...(test.back ? { back: test.back } : {}),
                pressure: test.pressure ?? 172_000,
                ...(isOpenCode ? { connection: stack.connectionFile } : {}),
                ...(test.inputs ? { inputs: test.inputs } : {}),
                ...(test.config ? { config: test.config as Spec["config"] } : {}),
            };
            const child = Bun.spawn(["bun", `outside-h332/${test.child ?? "child-pi.ts"}`], {
                env: { ...process.env, H332_SPEC: JSON.stringify(spec) },
                stdout: Bun.file(join(root, `child-${phase}.out`)),
                stderr: Bun.file(join(root, `child-${phase}.err`)),
            });
            const timer = setTimeout(() => child.kill("SIGKILL"), 240_000);
            await child.exited;
            clearTimeout(timer);
            const seen = readEvents(events);
            if (seen.some((event) => event.ev === "end" || event.ev === "failed")) break;
            const forked = seen.filter((event) => event.ev === "forked").at(-1);
            if (forked && forkedFrom === undefined) {
                // The session goes on under another id in the file that Pi made, and the daemon is asked for that one.
                forkedFrom = current;
                current = String(forked.file);
                identity.session = String(forked.session);
                startTurn = forked.turn as number;
                continue;
            }
            // The process ended itself, or was ended: the next one opens the same file and goes on with the next turn.
            const last = seen.filter((event) => typeof event.turn === "number").at(-1)?.turn as number | undefined;
            startTurn = (last ?? 0) + 1;
            seen.length = 0;
        }
        return readEvents(events);
    } finally {
        server.stop(true);
        const keep = join(OUT, "cases", test.name);
        rmSync(keep, { recursive: true, force: true });
        mkdirSync(keep, { recursive: true });
        if (forkedFrom) cpSync(current, join(root, "forked.jsonl"));
        for (const name of ["events.jsonl", `${session}.jsonl`, "forked.jsonl", "oc.json", "child-1.err", "child-2.err", "child-3.err"])
            try {
                cpSync(join(root, name), join(keep, name));
            } catch {
                // A case that ended early has no such file.
            }
        await stack.stop().catch(() => undefined);
        rmSync(root, { recursive: true, force: true });
    }
}


const cut = (turn: number, point: string, fault: string, nth?: number): Cut => ({
    turn,
    point,
    fault,
    ...(nth ? { nth } : {}),
});
const CALL_FAULTS = ["R-notsent", "R-terminal", "L", "2x", "D"];
const label = ({ turn, point, fault, nth }: Cut) =>
    `${point.replace(/^([A-Z])/, `$1${turn}`)}${nth ? `#${nth}` : ""}:${fault}`;
/** The cuts of one fold at turn 2 with its eviction, and of the call of turn 3 that tells the daemon of it. */
const foldCuts: Cut[] = [
    ...CALL_FAULTS.map((fault) => cut(2, "T", fault)),
    cut(2, "T+", "Kh"),
    cut(2, "T+", "Kd"),
    cut(2, "P", "Kh"),
    cut(2, "P", "Kd"),
    cut(2, "E-", "Kh"),
    cut(2, "E+", "Kh"),
    cut(2, "E+", "Kd"),
    ...CALL_FAULTS.map((fault) => cut(3, "T", fault)),
    cut(3, "T", "down"),
    cut(3, "T+", "Kh"),
    cut(3, "T+", "Kd"),
    // The call of turn 4 is the second that the harness declares at the fold's boundary.
    ...CALL_FAULTS.filter((fault) => fault !== "2x").map((fault) => cut(4, "T", fault)),
    cut(4, "T", "down"),
];
/**
 * The cuts of one drop in turn 2: the call that queues it, the pass behind the tool's answer that takes the output out
 * of the request (the user's file lets a pass write anew from 25 percent of the window on and protects one tag, and
 * the answers of turn 2 say 30 percent), the model's request behind that pass, and the call of turn 3.
 */
const dropCuts: Cut[] = [
    ...CALL_FAULTS.map((fault) => cut(2, "A", fault)),
    cut(2, "A+", "Kh"),
    cut(2, "A+", "Kd"),
    ...CALL_FAULTS.map((fault) => cut(2, "T", fault, 2)),
    cut(2, "T+", "Kh", 2),
    cut(2, "T+", "Kd", 2),
    cut(2, "P", "Kh", 2),
    cut(2, "P", "Kd", 2),
    ...["R-notsent", "L", "2x", "down"].map((fault) => cut(3, "T", fault)),
    cut(3, "T+", "Kh"),
    cut(3, "T+", "Kd"),
];
/** The cuts of the first call behind a step back, at turn 5, behind a drop that the pass of turn 3 took out. */
const dropBackCuts: Cut[] = [
    ...CALL_FAULTS.map((fault) => cut(5, "T", fault)),
    cut(5, "T+", "Kh"),
    cut(5, "T+", "Kd"),
    cut(5, "P", "Kh"),
];
/** The cuts of the first call behind a step back, at turn 4. */
const backCuts: Cut[] = [
    ...CALL_FAULTS.map((fault) => cut(4, "T", fault)),
    cut(4, "T", "down"),
    cut(4, "T+", "Kh"),
    cut(4, "T+", "Kd"),
    cut(4, "P", "Kh"),
    cut(4, "P", "Kd"),
    cut(4, "E-", "Kh"),
];
const family = (prefix: string, base: Omit<Case, "name">, cuts: Cut[]): Case[] => [
    { name: `${prefix}.control`, ...base },
    { name: `${prefix}.control-again`, ...base },
    ...cuts.map((c) => ({ name: `${prefix}.${label(c)}`, ...base, cut: c })),
];
/** OpenCode has no eviction: the plugin leaves OpenCode's own store as it is. */
const withoutEviction = (cuts: Cut[]) => cuts.filter(({ point }) => !point.startsWith("E"));
const oc = (base: Omit<Case, "name">): Omit<Case, "name"> => ({ ...base, child: "child-oc.ts" });
const OC_DROP = oc({ scenario: "drop", quietFrom: 1, pressure: 20_000, actTurn: 2, inputs: [20_000, 60_000, 20_000, 20_000, 20_000, 20_000], config: { protected_tags: 1, execute_threshold_percentage: 25 } });
const CASES_OPENCODE: Case[] = [
    ...family("oc-fold", oc({ scenario: "fold", quietFrom: 2 }), withoutEviction(foldCuts)),
    ...family("oc-fold-on", oc({ scenario: "fold", quietFrom: 99 }), withoutEviction(foldCuts)),
    ...family("oc-drop", OC_DROP, dropCuts),
    ...family("oc-dropback", { ...OC_DROP, back: { turn: 5, to: "act" } }, dropBackCuts),
    ...family("oc-back-pre", oc({ scenario: "fold", quietFrom: 2, back: { turn: 4, to: "pre" } }), withoutEviction(backCuts)),
    ...family("oc-back-post", oc({ scenario: "fold", quietFrom: 2, back: { turn: 4, to: "post" } }), withoutEviction(backCuts)),
];
/**
 * A drop that is still queued when the user steps back to the prompt of the turn that asked for it: the answers say
 * 10 percent of the window until turn 3, whose answer says 30 percent, so the pass of turn 4 is the first that writes
 * the request anew. The cuts are of that pass.
 */
const PENDING: Omit<Case, "name"> = {
    scenario: "drop",
    quietFrom: 1,
    pressure: 20_000,
    actTurn: 2,
    inputs: [20_000, 20_000, 60_000, 20_000, 20_000, 20_000],
    config: { protected_tags: 1, execute_threshold_percentage: 25 },
};
/**
 * The same with the user's file as setup writes it: twenty tags are protected and a pass writes the request anew from
 * 65 percent of the window on. Fourteen turns; the answer of turn 12 says 70 percent, so the pass of turn 13 is the
 * first that can take the drop, with more than twenty tags behind its target.
 */
const DEFAULTS: Omit<Case, "name"> = {
    scenario: "drop",
    quietFrom: 1,
    pressure: 20_000,
    actTurn: 2,
    turns: 14,
    inputs: [...Array.from({ length: 11 }, () => 20_000), 140_000, 20_000, 20_000],
};
const pendingCuts: Cut[] = [cut(4, "T", "L"), cut(4, "T", "R-notsent"), cut(4, "T+", "Kh"), cut(4, "T+", "Kd")];
/** The cuts of the first call of a session that Pi forked into a new file at turn 4, behind a fold and its eviction. */
const forkCuts: Cut[] = [
    ...CALL_FAULTS.map((fault) => cut(4, "T", fault)),
    cut(4, "T", "down"),
    cut(4, "T+", "Kh"),
    cut(4, "T+", "Kd"),
    cut(4, "P", "Kh"),
    cut(4, "E-", "Kh"),
];
const PI_DROP: Omit<Case, "name"> = {
    scenario: "drop",
    quietFrom: 1,
    pressure: 20_000,
    actTurn: 2,
    inputs: [20_000, 60_000, 20_000, 20_000, 20_000, 20_000],
    config: { protected_tags: 1, execute_threshold_percentage: 25 },
};
/** A generator of the same numbers at each run, so that a walk can be made again by its seed. */
function dealer(seed: number): (below: number) => number {
    let state = Math.imul(seed, 2654435761) >>> 0;
    const next = (): number => {
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        return state;
    };
    for (let warm = 0; warm < 4; warm += 1) next();
    // The high bits of such a generator are the ones that vary well.
    return (below) => Math.floor((next() / 2 ** 32) * below);
}
const POINT_FAULTS: [string, string[]][] = [
    ["T", ["R-notsent", "R-terminal", "L", "2x", "D", "down"]],
    ["T+", ["Kh", "Kd"]],
    ["P", ["Kh", "Kd"]],
    ["E-", ["Kh"]],
    ["E+", ["Kh", "Kd"]],
];
/**
 * A walk: ten turns with a fold in each, one to three cuts at turns 2 to 8 with any point and fault, and in half of
 * them a step back at a turn of its own, ahead of or behind the folded messages. Turns 9 and 10 are left alone.
 */
function walk(prefix: string, seed: number, isOpenCode: boolean): Case {
    const deal = dealer(seed);
    const turns = [2, 3, 4, 5, 6, 7, 8];
    const cuts: Cut[] = [];
    for (let left = 1 + deal(3); left > 0; left -= 1) {
        const [turn] = turns.splice(deal(turns.length), 1) as [number];
        const points = POINT_FAULTS.filter(([point]) => !(isOpenCode && point.startsWith("E")));
        const [point, faults] = points[deal(points.length)] as [string, string[]];
        cuts.push(cut(turn, point, faults[deal(faults.length)] as string));
    }
    cuts.sort((a, b) => a.turn - b.turn);
    const steps = deal(2) === 0 || turns.length === 0 ? undefined : { turn: turns[deal(turns.length)] as number, to: deal(2) === 0 ? ("pre" as const) : ("post" as const) };
    return {
        name: `${prefix}.s${seed}_${cuts.map(label).join("_")}${steps ? `_back${steps.turn}${steps.to}` : ""}`,
        scenario: "fold",
        quietFrom: 99,
        turns: 10,
        cuts,
        ...(steps ? { back: steps } : {}),
        ...(isOpenCode ? { child: "child-oc.ts" } : {}),
    };
}
const WALKS = Number(process.env.H332_WALKS ?? 0);
const WALK_CASES: Case[] = [
    { name: "pi-walk.control", scenario: "fold", quietFrom: 99, turns: 10 },
    { name: "pi-walk.control-again", scenario: "fold", quietFrom: 99, turns: 10 },
    ...Array.from({ length: WALKS }, (_, index) => walk("pi-walk", index + 1, false)),
    { name: "oc-walk.control", scenario: "fold", quietFrom: 99, turns: 10, child: "child-oc.ts" },
    { name: "oc-walk.control-again", scenario: "fold", quietFrom: 99, turns: 10, child: "child-oc.ts" },
    ...Array.from({ length: WALKS }, (_, index) => walk("oc-walk", index + 1, true)),
];
const CASES: Case[] = [
    ...(WALKS > 0 ? WALK_CASES : []),
    ...family("pi-fold", { scenario: "fold", quietFrom: 2 }, foldCuts),
    ...family("pi-fold-on", { scenario: "fold", quietFrom: 99 }, foldCuts),
    ...family("pi-drop", { scenario: "drop", quietFrom: 1, pressure: 20_000, actTurn: 2, inputs: [20_000, 60_000, 20_000, 20_000, 20_000, 20_000], config: { protected_tags: 1, execute_threshold_percentage: 25 } }, dropCuts),
    ...family(
        "pi-dropback",
        { ...{ scenario: "drop", quietFrom: 1, pressure: 20_000, actTurn: 2, inputs: [20_000, 60_000, 20_000, 20_000, 20_000, 20_000], config: { protected_tags: 1, execute_threshold_percentage: 25 } }, back: { turn: 5, to: "act" } },
        dropBackCuts,
    ),
    ...family("pi-back-pre", { scenario: "fold", quietFrom: 2, back: { turn: 4, to: "pre" } }, backCuts),
    ...family("pi-back-post", { scenario: "fold", quietFrom: 2, back: { turn: 4, to: "post" } }, backCuts),
    ...[54, 55, 56].flatMap((toolAt) => family(`pi-fold-tool${toolAt}`, { scenario: "fold", quietFrom: 2, toolAt }, foldCuts)),
    ...family("pi-fork", { scenario: "fold", quietFrom: 2, fork: { turn: 4 } }, forkCuts),
    ...family("pi-dropfork", { ...PI_DROP, fork: { turn: 4 } }, [cut(4, "T", "L"), cut(4, "T+", "Kh"), cut(4, "T+", "Kd")]),
    ...CASES_OPENCODE,
    ...family("pi-dropback-queued", { ...PENDING, back: { turn: 3, to: "act" } }, pendingCuts),
    ...family("pi-dropback-queued-defaults", { ...DEFAULTS, back: { turn: 3, to: "act" } }, []),
    ...family("oc-dropback-queued-defaults", oc({ ...DEFAULTS, back: { turn: 3, to: "act" } }), []),
    ...family("pi-drop-defaults", DEFAULTS, []),
    ...family("oc-dropback-queued", oc({ ...PENDING, back: { turn: 3, to: "act" } }), pendingCuts),
];

interface Row {
    name: string;
    turn: number;
    request: string;
    lost: string;
    twice: string;
    file: string;
    daemon: string;
    shas: [string, string, string];
}
type View = { sha: string; ranges: string[]; raw: number[]; head: string; histories: number; bytes: number; count: number; marks: number };

function rowsOf(name: string, events: Json[]): Row[] {
    const rows: Row[] = [];
    for (const turn of events.filter((event) => event.ev === "turn")) {
        const t = turn.turn as number;
        const requests = events.filter((event) => event.ev === "request" && event.turn === t);
        const views = requests.map((request) => request.view as View);
        const view = views[0];
        const file = turn.file as { sha: string; compactions: { firstKept: unknown; sequence: unknown; ranges: string[] }[]; messages: number };
        const daemon = turn.daemon as DaemonView;
        // The branch holds the turn's answer by now, which no request of the turn could tell.
        const held = ((turn.branch ?? []) as number[]).filter((n) => n <= (turn.prompt as number));
        const { lost, twice } = view ? accounts(view as never, held) : { lost: [], twice: [] };
        const last = file.compactions.at(-1);
        rows.push({
            name,
            turn: t,
            request: view
                ? `${view.head} [${view.ranges.join(" ")}] raw ${spans(view.raw)} (${views.map(({ count }) => count).join("+")} msgs, ${views.map(({ bytes }) => bytes).join("+")} B, marks ${views.map(({ marks }) => marks).join(",")})`
                : "no request",
            lost: spans(lost) || "-",
            twice: spans(twice) || "-",
            file: `${file.messages} msgs, ${file.compactions.length} evictions${last ? `, last keeps from ${last.firstKept} seq ${last.sequence} tells [${last.ranges.join(" ")}]` : ""}`,
            daemon: `${daemon.error ? String(daemon.error) : `rendered ${daemon.rendered} coverage ${daemon.coverage} stored [${daemon.segments.join(" ")}] drops ${daemon.pendingDrops}`}${turn.reduced ? ` | tool said ${String(turn.reduced).slice(0, 150)}` : ""}`,
            shas: [sha(views.map((each) => each.sha)), file.sha, daemon.sha],
        });
    }
    return rows;
}

const ONLY = process.env.H332_ONLY ? new RegExp(process.env.H332_ONLY) : undefined;
const selected = CASES.filter(({ name }) => (!FILTER || name.startsWith(FILTER)) && (!ONLY || ONLY.test(name)));
const results = new Map<string, Json[]>();
const queue = [...selected];
await Promise.all(
    Array.from({ length: Number(process.env.H332_PARALLEL ?? 6) }, async () => {
        for (let test = queue.shift(); test; test = queue.shift()) {
            const started = Date.now();
            try {
                results.set(test.name, await runCase(test));
            } catch (error) {
                results.set(test.name, [{ ev: "driver-failed", error: String(error).slice(0, 400) }]);
            }
            console.error(`${test.name}: ${Date.now() - started} ms`);
        }
    }),
);
const lines: string[] = [];
for (const { name } of selected) {
    const events = results.get(name) ?? [];
    const prefix = name.split(".")[0] as string;
    const control = new Map<number, Row>(
        rowsOf("control", results.get(`${prefix}.control`) ?? []).map((row) => [row.turn, row]),
    );
    const faults = events.filter((event) => event.ev === "fault").map((event) => `${event.point}:${event.fault}@${event.turn}`);
    const failed = events.filter((event) => event.ev === "failed" || event.ev === "driver-failed").map((event) => String(event.error));
    const extra = events.filter((event) => event.ev === "back" || event.ev === "asks-drop").map((event) => `${event.ev}@${event.turn}:${event.n ?? event.drop}`);
    lines.push(`## ${name} faults=[${faults.join(",")}] ${extra.join(" ")} pids=${new Set(events.map((event) => event.pid)).size}${failed.length ? ` FAILED ${failed.join(" | ")}` : ""}`);
    for (const row of rowsOf(name, events)) {
        const base = control.get(row.turn);
        const same = base ? row.shas.map((value, at) => (value === base.shas[at] ? "=" : "≠")).join("") : "???";
        lines.push(`t${row.turn} ${same} | req: ${row.request} | lost ${row.lost} | twice ${row.twice} | file: ${row.file} | daemon: ${row.daemon}`);
    }
}
writeFileSync(join(OUT, `table-${FILTER ?? "all"}.txt`), `${lines.join("\n")}\n`);
console.log(lines.join("\n"));
process.exit(0);
