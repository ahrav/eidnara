#!/usr/bin/env bun
/**
 * Counts what each model request of two open sessions sends as new while the other session stores,
 * corrects and retires a rule. The sessions belong to one person, work on one project and share one
 * fixture daemon. Run it from `packages/e2e-tests` with `TMPDIR` set:
 *
 *     bun scripts/pair-memory.ts --pair pi-pi|oc-oc|pi-oc --out <dir>
 *
 * `<dir>` receives `requests.jsonl` with one record a request, `passes.log` with the plugins'
 * `rust pass:` lines, and `summary.json`. Bytes are those of the messages as canonical JSON without
 * `cache_control`, not provider tokens.
 */

import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { canonicalJson } from "../src/canonical-json";
import { type Disposable, disposeAll, waitFor } from "../src/harness-primitives";
import { createdId } from "../src/memory-tool-results";
import type { MockProvider, MockResponse, MockUsage } from "../src/mock-provider/server";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore, memoryId, occurrences } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import {
    parseRustPassLine,
    RustTestHarness,
    requestSessionId,
    stableSerialize,
} from "../src/rust-harness";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { findToolResultText } from "../src/scripted-tool-call";

type Json = Record<string, unknown>;
type Label = "A" | "B";
const PAIRS = ["pi-pi", "oc-oc", "pi-oc"] as const;
type Pair = (typeof PAIRS)[number];

/** Each rule holds its made-up word once, so the word shows where a request holds the rule. */
const RULES = {
    zorvex: "House rule zorvex: every ledger export of the harbour office is written under the outbox directory.",
    quilmar:
        "House rule quilmar: every ledger export of the harbour office is written under the dispatch directory.",
    "tabs-brimwick": "Layout rule tabs-brimwick: indent the harbour ledger templates with tabs.",
    "spaces-dunmore":
        "Layout rule spaces-dunmore: indent the harbour ledger templates with four spaces and never with tabs.",
    velmont: "House rule velmont: name every tide table after the pier it was measured at.",
};
export type Word = keyof typeof RULES;
const WORDS = Object.keys(RULES) as Word[];

/** One model request of a session, against the request that the same session sent before it. */
export interface RequestRecord {
    /** The request's place among those of both sessions, from 1. */
    seq: number;
    session: Label;
    act: string;
    /** The session's typed turn, from 1. */
    turn: number;
    messages: number;
    /** The leading messages that equal those of the request before. */
    kept: number;
    firstChanged: boolean;
    /** Whether the first message changed, or an earlier message than the last one. */
    rebuilt: boolean;
    /** The bytes of the messages from the first changed one on. */
    newBytes: number;
    /**
     * The rules that the request holds, each with one entry for each time its word stands there:
     * `project-memory` for that block of the first message, `first message` for the rest of it,
     * `message <n>` from 2 on, or `system`.
     */
    places: Partial<Record<Word, string[]>>;
}

/** A rule that `actor` stored or withdrew. */
interface Act {
    act: string;
    actor: Label;
    stored?: Word;
    withdrawn?: Word;
    /** The last request made when the change was done. */
    seq: number;
}

/** What the other session's requests showed of the change. */
export interface ActSummary extends Act {
    /** The other session's typed turns from the change to the first request that holds the stored rule. */
    storedStandsAtTurn?: number | null;
    /** The same up to the first request without the withdrawn word. */
    withdrawnGoneAtTurn?: number | null;
    /** The bytes that the other session's next request sent as new. */
    nextNewBytes: number | null;
}

export interface PairSummary {
    pair: Pair;
    total: ReturnType<typeof totals>;
    /** By label. `passes` counts the plugin's lines by decision, reason and `project_memory_epoch`. */
    sessions: Record<string, ReturnType<typeof totals> & { passes: Record<string, number> }>;
    acts: ActSummary[];
}

const CATEGORY = "PROJECT_RULES";
const CONTEXT_LIMIT = 60_000;
const USAGE: MockUsage = { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 };
/** Two thirds of the window, past the threshold at which a session's history folds. */
const FOLD_USAGE: MockUsage = { ...USAGE, input_tokens: 40_000 };
const SUMMARIZER = { history_summarizer: { model: "fixture/deterministic" } };
const DAEMON_CONFIG = { ...SUMMARIZER, memory: { auto_capture: false } };
const SESSION_CONFIG = {
    ...SUMMARIZER,
    memory: { enabled: true, auto_promote: false, git_commit_indexing: { enabled: false } },
    context_researcher: { disable: true },
};

interface Session {
    readonly label: Label;
    readonly id: string;
    readonly mock: MockProvider;
    /** The file that holds the `rust pass:` lines of the session's plugin. */
    readonly logPath: string;
    readonly bash: (command: string) => Json;
    readonly send: (text: string) => Promise<unknown>;
    turns: number;
    /** The answers to the open turn's next requests. */
    replies: MockResponse[];
    /** The messages of the session's last request, each as canonical JSON. */
    sent: string[];
}

interface Run {
    act: string;
    readonly requests: RequestRecord[];
    readonly acts: Act[];
    /** The memory that the tool created for a rule, and the verified copy that the fixture admitted. */
    readonly stored: Partial<Record<Word, { created: string; copy: string }>>;
}

function canonical(value: unknown): string {
    return canonicalJson(JSON.parse(stableSerialize(value ?? null)));
}

function placesOf(word: Word, system: string, messages: readonly string[]): string[] {
    const first = messages[0] ?? "";
    const block = first.slice(
        first.lastIndexOf("<project-memory>"),
        first.lastIndexOf("</project-memory>"),
    );
    const inBlock = occurrences(block, word);
    const counts: [string, number][] = [
        ["system", occurrences(system, word)],
        ["project-memory", inBlock],
        ["first message", occurrences(first, word) - inBlock],
        ...messages
            .slice(1)
            .map((text, at): [string, number] => [`message ${at + 2}`, occurrences(text, word)]),
    ];
    return counts.flatMap(([place, count]) => Array<string>(count).fill(place));
}

/** Records the request and answers it with the open turn's next reply. */
function answer(run: Run, s: Session, body: Json): MockResponse {
    const messages = Array.isArray(body.messages) ? body.messages.map(canonical) : [];
    const system = canonical(body.system);
    const before = s.sent;
    let kept = 0;
    while (kept < messages.length && messages[kept] === before[kept]) kept += 1;
    const firstChanged = before.length > 0 && kept === 0;
    const places: RequestRecord["places"] = {};
    for (const word of WORDS) {
        const found = placesOf(word, system, messages);
        if (found.length > 0) places[word] = found;
    }
    run.requests.push({
        seq: run.requests.length + 1,
        session: s.label,
        act: run.act,
        turn: s.turns,
        messages: messages.length,
        kept,
        firstChanged,
        rebuilt: firstChanged || kept < before.length - 1,
        newBytes: Buffer.byteLength(messages.slice(kept).join("")),
        places,
    });
    s.sent = messages;
    return s.replies.shift() ?? { text: "unscripted", usage: USAGE };
}

function padded(text: string, bytes: number): string {
    return text.padEnd(
        bytes,
        " the clerk counts the crates on the north quay before the tide turns;",
    );
}

/** Types one prompt, which the mock answers with one tool call and then a text, and returns the tool's result. */
async function typeTurn(
    run: Run,
    s: Session,
    tool: string,
    input: Json,
    usage = USAGE,
): Promise<string> {
    s.turns += 1;
    const name = `turn ${s.turns} of session ${s.label}`;
    const id = `toolu_${s.label}_${s.turns}`;
    s.replies = [
        { content: [{ type: "tool_use", id, name: tool, input }], stop_reason: "tool_use", usage },
        { text: padded(`Answer to ${name}:`, 500), usage },
    ];
    const before = run.requests.length;
    await s.send(padded(`This is ${name} on the harbour ledger:`, 300));
    const made = run.requests.length - before;
    if (made !== 2) throw new Error(`${name} made ${made} requests instead of 2`);
    const result = findToolResultText(s, id);
    if (result === null) throw new Error(`${name} returned no result of ${tool}`);
    return result;
}

async function typeTurns(run: Run, ...sessions: Session[]): Promise<void> {
    for (const s of sessions) await typeTurn(run, s, "bash", s.bash("printf noted"));
}

function recordChange(run: Run, actor: Session, rules: Pick<Act, "stored" | "withdrawn">): void {
    run.acts.push({ act: run.act, actor: actor.label, ...rules, seq: run.requests.length });
}

/**
 * `actor` writes the rule through its memory tool, and the fixture admits a verified copy of it, which is
 * what a session's `<project-memory>` holds. With `withdrawn`, the tool revises that rule instead of
 * creating one, and the fixture quarantines the old copy.
 */
async function storeRule(
    run: Run,
    stack: HermeticHostStack,
    actor: Session,
    stored: Word,
    withdrawn?: Word,
): Promise<void> {
    const old = withdrawn && run.stored[withdrawn];
    const rule = { category: CATEGORY, content: RULES[stored] };
    const input = old
        ? { action: "revise", objectId: old.created, ...rule }
        : { action: "create", ...rule };
    const created = createdId(await typeTurn(run, actor, "eidnara_memory", input));
    const copy = memoryId(`pair-memory-${stored}`);
    await stack.memorySeed(created, copy, CATEGORY, RULES[stored]);
    if (old) await stack.memoryAdmission(old.copy, "quarantine");
    run.stored[stored] = { created, copy };
    recordChange(run, actor, { stored, withdrawn });
}

/** `actor` archives the verified copy of the rule through its memory tool. */
async function retireRule(run: Run, actor: Session, withdrawn: Word): Promise<void> {
    const input = { action: "archive", objectId: run.stored[withdrawn]?.copy };
    const result = await typeTurn(run, actor, "eidnara_memory", input);
    if (!result.includes('"outcome":"applied"')) throw new Error(`archive failed: ${result}`);
    recordChange(run, actor, { withdrawn });
}

async function startStack(dataDir: string): Promise<HermeticHostStack> {
    return HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        daemonConfig: DAEMON_CONFIG,
        // Long enough for B to store its rule while the summary of A is being written.
        daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_LATENCY_MS: "2500" },
    });
}

async function openPi(
    run: Run,
    label: Label,
    env: PiIsolatedEnv,
    stack: HermeticHostStack,
    opened: Disposable[],
): Promise<Session> {
    const pi = await PiTestHarness.create({
        env,
        eidnaraConfig: { ...SESSION_CONFIG, host: { connection_file: stack.connectionFile } },
        modelContextLimit: CONTEXT_LIMIT,
    });
    opened.unshift(pi);
    const s: Session = {
        label,
        id: String((await pi.getState()).sessionId),
        mock: pi.mock,
        logPath: join(env.baseDir, "eidnara.log"),
        bash: (command) => ({ command }),
        send: (text) => pi.sendPrompt(text),
        turns: 0,
        replies: [],
        sent: [],
    };
    pi.mock.addMatcher((body) => answer(run, s, body));
    return s;
}

async function openOpenCode(run: Run, label: Label, h: RustTestHarness): Promise<Session> {
    const id = await h.createSession();
    const s: Session = {
        label,
        id,
        mock: h.mock,
        logPath: h.logPath,
        bash: (command) => ({ command, description: "print a word" }),
        send: (text) => h.sendPrompt(id, text),
        turns: 0,
        replies: [],
        sent: [],
    };
    h.mock.addMatcher((body) => {
        const request = h.mainRequests().find((captured) => captured.body === body);
        return request && requestSessionId(request) === id ? answer(run, s, body) : null;
    });
    return s;
}

interface World {
    stack: HermeticHostStack;
    a: Session;
    b: Session;
}

/** Opens A and B on one daemon and one project; `opened` takes what the caller disposes of, the newest first. */
async function openWorld(pair: Pair, run: Run, opened: Disposable[]): Promise<World> {
    if (pair === "pi-pi") {
        const env = createPiIsolatedEnv();
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        const stack = await startStack(dataDir);
        opened.unshift({ dispose: () => stack.stop() });
        await awaitStore(stack, env.workdir);
        const a = await openPi(run, "A", env, stack, opened);
        return { stack, a, b: await openPi(run, "B", env, stack, opened) };
    }
    const h = await RustTestHarness.createWithHost(
        { modelContextLimit: CONTEXT_LIMIT, eidnaraConfig: SESSION_CONFIG },
        (env) => startStack(env.dataDir),
    );
    opened.unshift(h);
    await awaitStore(h.host, h.env.workdir);
    let a: Session;
    if (pair === "pi-oc") {
        const env = { ...createPiIsolatedEnv(), workdir: h.env.workdir };
        a = await openPi(run, "A", env, h.host, opened);
    } else {
        a = await openOpenCode(run, "A", h);
    }
    return { stack: h.host, a, b: await openOpenCode(run, "B", h) };
}

async function play(run: Run, { stack, a, b }: World): Promise<void> {
    run.act = "OPEN";
    await typeTurns(run, a, a, a, b, b, b);
    run.act = "STORE";
    await storeRule(run, stack, b, "zorvex");
    await typeTurns(run, a, a, b);
    run.act = "CORRECT";
    await storeRule(run, stack, b, "quilmar", "zorvex");
    await typeTurns(run, a, a, b);
    run.act = "OPPOSITE";
    await storeRule(run, stack, a, "tabs-brimwick");
    await storeRule(run, stack, b, "spaces-dunmore");
    await typeTurns(run, a, b, a, b);
    run.act = "RETIRE";
    await retireRule(run, b, "quilmar");
    await typeTurns(run, a, a, b);
    run.act = "FOLD";
    const idle = async () => ((await stack.historySummarizerLive()) ? undefined : true);
    const summarized = () => waitFor("an idle summarizer", idle, 90_000, () => stack.hostLog());
    await typeTurn(run, a, "bash", a.bash("printf noted"), FOLD_USAGE);
    await storeRule(run, stack, b, "velmont");
    for (let turn = 0; turn < 3; turn += 1) {
        await summarized();
        await typeTurns(run, a);
    }
    if (!/<session-history>(?!<)/.test(a.sent[0] ?? "")) {
        throw new Error("session A did not fold its history");
    }
    await typeTurns(run, b);
    await summarized();
    run.act = "CLOSE";
    await typeTurns(run, a, b);
    // A plugin logs a pass behind the provider's answer to its request.
    const logged = () => [a, b].every((s) => passesOf(s).length >= 2 * s.turns) || undefined;
    const counts = () => `A has ${passesOf(a).length} lines, B has ${passesOf(b).length}`;
    await waitFor("a pass line for each request", logged, 15_000, counts);
}

/** The `rust pass:` lines of the session's plugin, one for each of its requests. */
function passesOf(s: Session): string[] {
    if (!existsSync(s.logPath)) return [];
    const lines = readFileSync(s.logPath, "utf8").split("\n");
    return lines.filter((line) => line.includes(`[${s.id}] rust pass:`));
}

function countPasses(s: Session): Record<string, number> {
    const counts: Record<string, number> = {};
    for (const line of passesOf(s)) {
        const pass = parseRustPassLine(line);
        const epoch = /\sproject_memory_epoch=(\S+)/.exec(line)?.[1];
        const key = `${pass?.decision} reason=${pass?.reason} project_memory_epoch=${epoch}`;
        counts[key] = (counts[key] ?? 0) + 1;
    }
    return counts;
}

function totals(requests: readonly RequestRecord[]) {
    const bytes = (of: readonly RequestRecord[]) => of.reduce((sum, r) => sum + r.newBytes, 0);
    const rebuilt = requests.filter((request) => request.rebuilt);
    return {
        requests: requests.length,
        rebuilt: rebuilt.length,
        newBytesOfRebuilt: bytes(rebuilt),
        newBytes: bytes(requests),
    };
}

function summarizeAct(run: Run, act: Act): ActSummary {
    const others = run.requests.filter((r) => r.session !== act.actor);
    const after = others.filter((r) => r.seq > act.seq);
    const turnBefore = others.filter((r) => r.seq <= act.seq).at(-1)?.turn ?? 0;
    const turnOf = (request?: RequestRecord) => (request ? request.turn - turnBefore : null);
    const { stored, withdrawn } = act;
    return {
        ...act,
        ...(stored && { storedStandsAtTurn: turnOf(after.find((r) => r.places[stored])) }),
        ...(withdrawn && { withdrawnGoneAtTurn: turnOf(after.find((r) => !r.places[withdrawn])) }),
        nextNewBytes: after[0]?.newBytes ?? null,
    };
}

async function measure(pair: Pair, out: string): Promise<void> {
    const run: Run = { act: "", requests: [], acts: [], stored: {} };
    const opened: Disposable[] = [];
    // The daemon outlives this process, so a signal ends the run by way of `disposeAll` too. One that
    // comes while the sessions open takes effect once they are open and `opened` holds them all.
    const stopped = new Promise<never>((_, reject) => {
        for (const signal of ["SIGINT", "SIGTERM"]) {
            process.once(signal, () => reject(new Error(`stopped by ${signal}`)));
        }
    });
    stopped.catch(() => undefined);
    try {
        const world = await openWorld(pair, run, opened);
        const sessions = [world.a, world.b];
        const requestsOf = (s: Session) => run.requests.filter((r) => r.session === s.label);
        try {
            await Promise.race([play(run, world), stopped]);
        } finally {
            const lines = run.requests.map((request) => `${JSON.stringify(request)}\n`);
            writeFileSync(join(out, "requests.jsonl"), lines.join(""));
            const passes = sessions.flatMap((s) =>
                passesOf(s).map((line) => `${s.label} ${line}\n`),
            );
            writeFileSync(join(out, "passes.log"), passes.join(""));
        }
        const summary: PairSummary = {
            pair,
            total: totals(run.requests),
            sessions: Object.fromEntries(
                sessions.map((s) => [
                    s.label,
                    { ...totals(requestsOf(s)), passes: countPasses(s) },
                ]),
            ),
            acts: run.acts.map((act) => summarizeAct(run, act)),
        };
        const text = JSON.stringify(summary, null, 2);
        writeFileSync(join(out, "summary.json"), `${text}\n`);
        console.log(text);
    } finally {
        await disposeAll(opened);
    }
}

async function main(): Promise<void> {
    const { values } = parseArgs({
        options: { pair: { type: "string" }, out: { type: "string" } },
    });
    const pair = PAIRS.find((known) => known === values.pair);
    if (!pair || !values.out) {
        throw new Error(`usage: bun scripts/pair-memory.ts --pair ${PAIRS.join("|")} --out <dir>`);
    }
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const rust = detectRustModePrereqs();
    if (!rust.ok) throw new Error(rust.skipReason);
    const pi = detectPiPrereqs();
    if (pair !== "oc-oc" && !pi.ok) throw new Error(pi.skipReason);
    const out = resolve(values.out);
    mkdirSync(out, { recursive: true });
    // A run that fails leaves no summary, also where an earlier run wrote one.
    rmSync(join(out, "summary.json"), { force: true });
    // The harness makes its directories under `os.tmpdir()`, and its reaper of stale daemons scans that
    // directory. One of the process's own keeps both away from every other run. A failed run leaves it,
    // with the log of Pi's plugin.
    const own = mkdtempSync(join(process.env.TMPDIR, "pm-"));
    process.env.TMPDIR = own;
    await measure(pair, out);
    rmSync(own, { recursive: true, force: true });
}

await main();
// `RustTestHarness.sendPrompt` leaves a timer of three minutes, which would hold the process open.
process.exit(0);
