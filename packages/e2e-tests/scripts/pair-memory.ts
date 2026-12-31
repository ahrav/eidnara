#!/usr/bin/env bun
/**
 * Counts what each model request of two open sessions sends as new while the other session stores,
 * corrects and retires a rule. The sessions belong to one person, work on one project and share one
 * fixture daemon. Run it from `packages/e2e-tests` with `TMPDIR` set:
 *
 *     bun scripts/pair-memory.ts --pair pi-pi|oc-oc|pi-oc [--play stored|taken-back] [--extra] --out <dir>
 *     bun scripts/pair-memory.ts --pair pi-pi|oc-oc|pi-oc --distance <n> --out <dir>
 *
 * With `--play taken-back` rules are archived, erased and deleted beside the open session A instead, and
 * `summary.json` tells under `takenBack` what A was given of them before and behind each act.
 *
 * With `--extra` a Pi session C of another project types on the same daemon, and `summary.json` tells under `extra` what
 * its requests hold of project memory. Its requests count in `total`, and in no act.
 *
 * With `--distance` B states one rule, A types `<n>` turns, B retires the rule, and A types on: what a withdrawal costs by
 * its distance from where A was told the rule.
 *
 * It loads the plugins' bundles as they were last built: `bun run --cwd ../opencode-plugin build` and
 * `bun run ensure:pi-dist` build them. For the play `taken-back` Cargo builds `target/debug/eidnara-host` from the
 * checkout ahead of the run, as it builds the fixture daemon.
 *
 * `<dir>` receives `requests.jsonl` with one record a request, `passes.log` with the plugins'
 * `rust pass:` lines, and `summary.json`. The records are of the requests that carry a session; the
 * summary counts the ones left out, such as those for OpenCode's titles. Bytes are those of the
 * messages as canonical JSON without `cache_control`, not provider tokens.
 */

import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { shellQuote } from "../src/ab-eval/sandbox";
import { canonicalJson } from "../src/canonical-json";
import { type Disposable, disposeAll, waitFor } from "../src/harness-primitives";
import { markerWait } from "../src/memory-epoch-binding";
import { createdId } from "../src/memory-tool-results";
import type { MockProvider, MockResponse, MockUsage } from "../src/mock-provider/server";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore, memoryId, occurrences, textOf, untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { parseRustPassLine, RustTestHarness, requestSessionId } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { findToolResultText } from "../src/scripted-tool-call";
import { isSensitiveEnvKey } from "../src/secret-env-keys";
import { hostBinary, OPERATOR_LIMIT_MS, workspaceCommand } from "../src/workspace-command";

type Json = Record<string, unknown>;
type Label = "A" | "B" | "C";
const PAIRS = ["pi-pi", "oc-oc", "pi-oc"] as const;
type Pair = (typeof PAIRS)[number];
const PLAYS = ["stored", "taken-back"] as const;
type Play = (typeof PLAYS)[number];
const REPORTS = ["requests.jsonl", "passes.log", "summary.json"] as const;
export const INSTRUCTION_FILES = [
    "AGENTS.override.md",
    "AGENTS.md",
    "AGENTS.MD",
    "CLAUDE.md",
    "CLAUDE.MD",
];

/** Each rule holds its made-up word once, so the word shows where a request holds the rule. */
const RULES = {
    zorvex: "House rule zorvex: every ledger export of the harbour office is written under the outbox directory.",
    quilmar:
        "House rule quilmar: every ledger export of the harbour office is written under the dispatch directory.",
    "tabs-brimwick": "Layout rule tabs-brimwick: indent the harbour ledger templates with tabs.",
    "spaces-dunmore":
        "Layout rule spaces-dunmore: indent the harbour ledger templates with four spaces and never with tabs.",
    velmont: "House rule velmont: name every tide table after the pier it was measured at.",
    // Those of the play `taken-back`. The word `brackenquay` that they share finds them all in one search.
    harnwick: "Quay rule harnwick: the brackenquay crane is greased on the first day of a month.",
    pellbrook: "Quay rule pellbrook: the brackenquay lamps are lit an hour before sunset.",
    tarnfold: "Quay rule tarnfold: the brackenquay ropes are coiled against the sun.",
    calvergate: "Quay rule calvergate: the brackenquay gate is locked by the last clerk.",
};
export type Word = keyof typeof RULES;
const WORDS = Object.keys(RULES) as Word[];

/** One model request of a session, against the request that the same session sent before it. */
export interface RequestRecord {
    /** The request's place among those of all sessions, from 1. */
    seq: number;
    session: Label;
    act: string;
    /** The session's typed turn, from 1. */
    turn: number;
    messages: number;
    /** The leading messages that equal those of the request before. */
    kept: number;
    firstChanged: boolean;
    /** Whether the first message changed, or an earlier one than the last of the request before. */
    rebuilt: boolean;
    /** The bytes of the messages from the first changed one on. */
    newBytes: number;
    /**
     * The rules that the request holds, each with one entry for each time its word stands there:
     * `project-memory` for that block of the first message, `first message` for the rest of it,
     * `message <n>` from 2 on, or `system`.
     */
    places: Partial<Record<Word, string[]>>;
    /** The messages, each as canonical JSON. */
    sent: readonly string[];
}

/** A rule that `actor`, or the operator's command beside it, stored or withdrew. */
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
    /** The same up to the first request without the withdrawn word, of the play `stored` alone. */
    withdrawnGoneAtTurn?: number | null;
    /** The bytes that the other session's next request sent as new. */
    nextNewBytes: number | null;
}

/** The rules in the `<project-memory>` block of session A around one act that withdrew a rule. */
export interface BlocksAround {
    act: string;
    /** The block of A's last request before the act. */
    before: Word[];
    /** The block of A's next request behind it. */
    next: Word[];
    /** The typed turns from the one request to the other: 0 where the act was done inside A's turn. */
    turns: number;
}

/** What A's own tools answered behind `act` for the ids that it kept and for the word that the rules share. */
export interface KeptIds {
    act: string;
    /**
     * The texts that `eidnara_memory` `get` gave for the ids, and the rules whose ids it named as missing. A text that
     * came under an id that is not its rule's has that id ahead of it, also where the search found it.
     */
    got: string[];
    missing: string[];
    /** The texts that `eidnara_search` found. */
    found: string[];
    /** The rules whose word stands anywhere in each answer. */
    told: { get: Word[]; search: Word[] };
}

export interface TakenBack {
    blocks: BlocksAround[];
    keptIds: KeptIds[];
    /**
     * The requests of A behind the withdrawal `act` that hold the rule's word anew, with every place where it stands:
     * elsewhere than in a later message that A's last request before the act held as well.
     */
    servedOn: { act: string; seq: number; places: string[] }[];
}

export interface PairSummary {
    pair: Pair;
    total: ReturnType<typeof totals>;
    /** By label. `passes` counts the plugin's lines by decision, reason and `project_memory_epoch`. */
    sessions: Record<string, ReturnType<typeof totals> & { passes: Record<string, number> }>;
    acts: ActSummary[];
    /** The requests that reached the provider without a session's plugin, which no record holds. */
    leftOut: number;
    /** With `--extra` alone: of session C, whose project is another, the elements of project memory and the rules it was sent. */
    extra?: { requests: number; elements: number; rules: Word[] };
    /** Of the play `taken-back` alone. */
    takenBack?: TakenBack;
}

const CATEGORY = "PROJECT_RULES";
const CONTEXT_LIMIT = 60_000;
/** The longest that a typed turn takes, where the caller names no other limit. */
const TURN_LIMIT_MS = 180_000;
/** A Unix socket's address takes 107 bytes, and the fixture binds `direct-host-control.sock` in its data root. */
const ROOT_LIMIT = 107 - "/direct-host-control.sock".length;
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
    /** Types the prompt and returns the text that the harness ends the turn with, inside `limitMs`. */
    readonly send: (text: string, limitMs: number) => Promise<string | null>;
    turns: number;
    /** The answers to the open turn's next requests. */
    replies: MockResponse[];
    /** The messages of the session's last request, each as canonical JSON. */
    sent: readonly string[];
}

interface Run {
    act: string;
    readonly requests: RequestRecord[];
    readonly acts: Act[];
    /**
     * The memory that the tool created for a rule, or in the play `taken-back` the one note that names the project for
     * all of them, and the verified copy that the fixture admitted.
     */
    readonly stored: Partial<Record<Word, { created: string; copy: string }>>;
    /** The first request that the run cannot score. A matcher that throws would only make a 500. */
    fault?: string;
}

export function canonical(value: unknown): string {
    const text = JSON.stringify(value ?? null, (key, child) =>
        key === "cache_control" ? undefined : child,
    );
    return canonicalJson(JSON.parse(text));
}

export function placesOf(word: Word, system: string, messages: readonly string[]): string[] {
    const first = messages[0] ?? "";
    const blocks = first.match(/<project-memory>(?:(?!<project-memory>).)*?<\/project-memory>/gs);
    const inBlock = occurrences(blocks?.at(-1) ?? "", word);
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

/** What a request's messages send as new behind those of the same session's request before. */
export function compareMessages(before: readonly string[], messages: readonly string[]) {
    let kept = 0;
    while (kept < messages.length && messages[kept] === before[kept]) kept += 1;
    const firstChanged = before.length > 0 && kept === 0;
    return {
        messages: messages.length,
        kept,
        firstChanged,
        rebuilt: firstChanged || kept < before.length - 1,
        newBytes: Buffer.byteLength(messages.slice(kept).join("")),
    };
}

/** Records the request and answers it with the open turn's next reply. */
export function answer(run: Run, s: Session, body: Json): MockResponse {
    const reply = s.replies.shift();
    if (!reply || !Array.isArray(body.messages) || body.messages.length === 0) {
        const what = reply ? "a request without messages" : "a request that no open turn expects";
        run.fault ??= `session ${s.label} sent ${what}`;
        return { text: "refused", usage: USAGE };
    }
    const sent: readonly string[] = body.messages.map(canonical);
    const system = canonical(body.system);
    const places: RequestRecord["places"] = {};
    for (const word of WORDS) {
        const found = placesOf(word, system, sent);
        if (found.length > 0) places[word] = found;
    }
    run.requests.push({
        seq: run.requests.length + 1,
        session: s.label,
        act: run.act,
        turn: s.turns,
        ...compareMessages(s.sent, sent),
        places,
        sent,
    });
    s.sent = sent;
    return reply;
}

function padded(text: string, bytes: number): string {
    return text.padEnd(
        bytes,
        " the clerk counts the crates on the north quay before the tide turns;",
    );
}

/** Types one prompt, which the mock answers with one tool call and then a text, and returns the tool's result. */
export async function typeTurn(
    run: Run,
    s: Session,
    tool: string,
    input: Json,
    usage = USAGE,
    limitMs = TURN_LIMIT_MS,
): Promise<string> {
    s.turns += 1;
    const name = `turn ${s.turns} of session ${s.label}`;
    const id = `toolu_${s.label}_${s.turns}`;
    const last = padded(`Answer to ${name}:`, 500);
    s.replies = [
        { content: [{ type: "tool_use", id, name: tool, input }], stop_reason: "tool_use", usage },
        { text: last, usage },
    ];
    const said = await s.send(padded(`This is ${name} on the harbour ledger:`, 300), limitMs);
    if (run.fault) throw new Error(run.fault);
    if (s.replies.length > 0) throw new Error(`${name} made fewer than 2 requests`);
    if (said !== last) throw new Error(`${name} ended with ${JSON.stringify(said)}`);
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

/** The fixture admits a verified copy of the rule, which is what a session's `<project-memory>` holds. */
async function admitCopy(
    run: Run,
    stack: HermeticHostStack,
    created: string,
    word: Word,
): Promise<void> {
    const copy = memoryId(`pair-memory-${word}`);
    const seed = await stack.memorySeed(created, copy, CATEGORY, RULES[word]);
    if (seed.visibility !== "automatic") throw new Error(`${word} is ${seed.visibility}`);
    run.stored[word] = { created, copy };
}

function storedRule(run: Run, word: Word) {
    const rule = run.stored[word];
    if (!rule) throw new Error(`no act stored ${word}`);
    return rule;
}

/**
 * `actor` writes the rule through its memory tool, and the fixture admits a verified copy of it. With
 * `withdrawn`, the tool revises that rule instead of creating one, and the fixture quarantines the old copy.
 */
async function storeRule(
    run: Run,
    stack: HermeticHostStack,
    actor: Session,
    stored: Word,
    withdrawn?: Word,
): Promise<void> {
    const old = withdrawn && storedRule(run, withdrawn);
    const rule = { category: CATEGORY, content: RULES[stored] };
    const input = old
        ? { action: "revise", objectId: old.created, ...rule }
        : { action: "create", ...rule };
    const created = createdId(await typeTurn(run, actor, "eidnara_memory", input));
    await admitCopy(run, stack, created, stored);
    const quarantine = old && (await stack.memoryAdmission(old.copy, "quarantine"));
    if (quarantine && quarantine.visibility !== "audit_only") {
        throw new Error(`${withdrawn} is ${quarantine.visibility} behind its quarantine`);
    }
    recordChange(run, actor, { stored, withdrawn });
}

/** `actor` archives the verified copy of the rule through its memory tool. */
async function retireRule(run: Run, actor: Session, withdrawn: Word): Promise<void> {
    const input = { action: "archive", objectId: storedRule(run, withdrawn).copy };
    const result = await typeTurn(run, actor, "eidnara_memory", input);
    if (!result.includes('"outcome":"applied"')) throw new Error(`archive failed: ${result}`);
    recordChange(run, actor, { withdrawn });
}

/** Throws where the fixture cannot bind its control socket in `dataDir`: it would end before it is ready. */
export function requireShortRoot(dataDir: string): void {
    const bytes = Buffer.byteLength(dataDir);
    if (bytes > ROOT_LIMIT) {
        const limit = `over the ${ROOT_LIMIT} at which the fixture's control socket binds`;
        throw new Error(
            `the data root ${dataDir} has ${bytes} bytes, ${limit}: name a shorter TMPDIR`,
        );
    }
}

async function startStack(dataDir: string): Promise<HermeticHostStack> {
    requireShortRoot(dataDir);
    return HermeticHostStack.start({
        dataDir,
        // `resolve`, since the daemon starts in another directory than this script.
        fixtureBin: resolve(await buildDirectHostFixture()),
        daemonConfig: DAEMON_CONFIG,
        // The delay makes it likely that B stores its rule while the summary of A is being written.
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
        send: async (text, timeoutMs) => (await pi.sendPrompt(text, { timeoutMs })).assistantText,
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
        send: async (text, timeoutMs) =>
            textOf(((await h.sendPrompt(id, text, { timeoutMs })) as { data?: unknown }).data),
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
    /** The daemon's data root and the project of both sessions. */
    dataDir: string;
    workdir: string;
    a: Session;
    b: Session;
    /** The session of another project, with `--extra`. */
    c?: Session;
}

/** Opens A and B on one daemon and one project; `opened` takes what the caller disposes of, the newest first. */
async function openWorld(pair: Pair, run: Run, opened: Disposable[]): Promise<World> {
    if (pair === "pi-pi") {
        const env = createPiIsolatedEnv();
        // Beside Pi's directory and not in it: the paths of the daemon's sockets have a limit.
        const dataDir = join(tmpdir(), "host");
        const stack = await startStack(dataDir);
        opened.unshift({ dispose: () => stack.stop() });
        await awaitStore(stack, env.workdir);
        const a = await openPi(run, "A", env, stack, opened);
        const b = await openPi(run, "B", env, stack, opened);
        return { stack, dataDir, workdir: env.workdir, a, b };
    }
    const h = await RustTestHarness.createWithHost(
        { modelContextLimit: CONTEXT_LIMIT, eidnaraConfig: SESSION_CONFIG },
        (env) => startStack(env.dataDir),
    );
    opened.unshift({
        dispose: async () => {
            await h.dispose();
            // The harness keeps the directory of a daemon that it could not stop, and says nothing.
            if (existsSync(h.env.dataDir)) throw new Error(`a daemon is left: ${h.env.dataDir}`);
        },
    });
    await awaitStore(h.host, h.env.workdir);
    let a: Session;
    if (pair === "pi-oc") {
        const env = { ...createPiIsolatedEnv(), workdir: h.env.workdir };
        a = await openPi(run, "A", env, h.host, opened);
    } else {
        a = await openOpenCode(run, "A", h);
    }
    const { dataDir, workdir } = h.env;
    return { stack: h.host, dataDir, workdir, a, b: await openOpenCode(run, "B", h) };
}

async function playStored(run: Run, { stack, a, b, c }: World): Promise<void> {
    const others = c ? [c] : [];
    run.act = "OPEN";
    await typeTurns(run, a, a, a, b, b, b, ...others);
    run.act = "STORE";
    await storeRule(run, stack, b, "zorvex");
    await typeTurns(run, a, a, b);
    run.act = "CORRECT";
    await storeRule(run, stack, b, "quilmar", "zorvex");
    await typeTurns(run, a, a, b);
    run.act = "OPPOSITE";
    await storeRule(run, stack, a, "tabs-brimwick");
    await storeRule(run, stack, b, "spaces-dunmore");
    await typeTurns(run, a, b, a, b, ...others);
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
    await typeTurns(run, a, b, ...others);
}

async function playDistance(run: Run, { stack, a, b }: World, distance: number): Promise<void> {
    run.act = "OPEN";
    await typeTurns(run, a, a, a, b, b, b);
    run.act = "STORE";
    await storeRule(run, stack, b, "zorvex");
    await typeTurns(run, ...Array<Session>(distance).fill(a), b);
    run.act = "RETIRE";
    await retireRule(run, b, "zorvex");
    await typeTurns(run, a, a, b);
}

/**
 * `act`, which takes `limitMs` at the most, is done while a tool call of A's turn runs and waits for it as long, so
 * the turn's second request stands behind the act.
 */
export async function whileToolRuns(
    run: Run,
    a: Session,
    limitMs: number,
    act: () => Promise<void>,
): Promise<void> {
    const begun = join(tmpdir(), `begun-${a.turns + 1}`);
    const done = join(tmpdir(), `done-${a.turns + 1}`);
    // A second more, since the act begins behind the tool call.
    const command = `: > ${shellQuote(begun)}; ${markerWait(done, limitMs + 1_000)}`;
    // The turn has the act's time on top of its own.
    const waiting = TURN_LIMIT_MS + limitMs;
    const turn = typeTurn(run, a, "bash", a.bash(command), USAGE, waiting);
    const runs = () => existsSync(begun) || undefined;
    const waits = waitFor("the tool call of A's turn", runs, 60_000, () => run.fault ?? "");
    await Promise.race([waits, turn]);
    await act();
    writeFileSync(done, "");
    const waited = untagged(await turn);
    if (waited.trim() !== "done") {
        throw new Error(`A's tool call gave up waiting for ${run.act}: ${waited}`);
    }
}

/** What the two answers give of the rules whose ids A kept. It throws at a failure, and at a search that read a part. */
export function scoreKept(
    act: string,
    kept: ReadonlyMap<string, Word>,
    get: string,
    search: string,
): KeptIds {
    if (!get.startsWith("{")) throw new Error(`the get behind ${act} failed: ${get}`);
    const { memories, missingObjectIds } = JSON.parse(get) as {
        memories: { objectId: string; content: string }[];
        missingObjectIds: string[];
    };
    // The text stands two spaces in under its header.
    const rows = [...search.matchAll(/^\[\d+\] \[memory\] .*? id=(\S+) .*\n(?: {2})?(.*)$/gm)];
    const isMiss = search.includes('No results found for "brackenquay" in the memories of ');
    if (/truncated|omitted/.test(search) || (rows.length === 0 && !isMiss)) {
        throw new Error(`the search behind ${act} did not read every memory: ${search}`);
    }
    const textOfRule = (id = "", text = "") => {
        const word = kept.get(id);
        return word && text.includes(word) ? text : `${id}: ${text}`;
    };
    const wordsIn = (answer: string) => WORDS.filter((word) => answer.includes(word));
    return {
        act,
        got: memories.map(({ objectId, content }) => textOfRule(objectId, content)).sort(),
        missing: missingObjectIds.map((id) => kept.get(id) ?? id).sort(),
        found: rows.map(([, id, text]) => textOfRule(id, text)).sort(),
        told: { get: wordsIn(get), search: wordsIn(search) },
    };
}

/** A asks its memory tool for the ids of every rule that was stored, and its search for the word that they share. */
async function askForKept(run: Run, a: Session): Promise<KeptIds> {
    const kept = new Map(
        WORDS.flatMap((word) => (run.stored[word] ? [[run.stored[word].copy, word]] : [])),
    );
    const ids = { action: "get", objectIds: [...kept.keys()] };
    const get = untagged(await typeTurn(run, a, "eidnara_memory", ids));
    const search = await typeTurn(run, a, "eidnara_search", { query: "brackenquay" });
    return scoreKept(run.act, kept, get, search);
}

/**
 * A reads the rules, keeps their ids, and stays open while they are taken back: by B's memory tool and by the
 * operator's command, which counts as an act of B's. In Pi an archive and an erase are done inside a turn of A.
 * A asks for the ids behind each act.
 */
async function playTakenBack(run: Run, pair: Pair, world: World, bin: string): Promise<KeptIds[]> {
    const { stack, a, b } = world;
    const inTurn = pair !== "oc-oc";
    const operator = workspaceCommand(bin, world.dataDir, world.workdir);
    const erase = async (word: Word) => {
        await operator.eraseRecord(storedRule(run, word).copy);
        recordChange(run, b, { withdrawn: word });
    };
    run.act = "SEED";
    // One note names the project for every copy. A note for each rule would hold its word too, and the search finds it.
    const note = { action: "create", category: CATEGORY, content: "The pilot signs the register." };
    const anchor = createdId(await typeTurn(run, b, "eidnara_memory", note));
    const rules: Word[] = ["harnwick", "pellbrook", "calvergate"];
    if (inTurn) rules.push("tarnfold");
    for (const word of rules) await admitCopy(run, stack, anchor, word);
    // A's first request comes behind the rules, so a block that is fixed there holds them.
    const keptIds = [await askForKept(run, a)];
    if (inTurn) {
        run.act = "ARCHIVE IN TURN";
        // The archive is a typed turn of B.
        await whileToolRuns(run, a, TURN_LIMIT_MS, () => retireRule(run, b, "harnwick"));
        keptIds.push(await askForKept(run, a));
        run.act = "ERASE IN TURN";
        await whileToolRuns(run, a, OPERATOR_LIMIT_MS, () => erase("tarnfold"));
    } else {
        run.act = "ARCHIVE";
        await retireRule(run, b, "harnwick");
    }
    keptIds.push(await askForKept(run, a));
    run.act = "ERASE";
    await erase("pellbrook");
    keptIds.push(await askForKept(run, a));
    run.act = "DELETE";
    await operator.deleteMemory();
    recordChange(run, b, { withdrawn: "calvergate" });
    keptIds.push(await askForKept(run, a));
    return keptIds;
}

async function awaitPassLines(run: Run, { a, b, c }: World): Promise<void> {
    const sessions = c ? [a, b, c] : [a, b];
    // A plugin logs a pass behind the provider's answer to its request.
    const logged = () =>
        sessions.every((s) => passesOf(s).length === requestsOf(run, s).length) || undefined;
    const counts = () =>
        sessions.map((s) => `${s.label} has ${passesOf(s).length} lines`).join(", ");
    await waitFor("a pass line for each request", logged, 15_000, counts);
    if (run.fault) throw new Error(run.fault);
}

function requestsOf(run: Run, s: Session): RequestRecord[] {
    return run.requests.filter((request) => request.session === s.label);
}

/** The `rust pass:` lines of the session's plugin, one for each of its requests. */
function passesOf(s: Pick<Session, "id" | "logPath">): string[] {
    if (!existsSync(s.logPath)) return [];
    // A line that is still being written has no line end yet.
    const lines = readFileSync(s.logPath, "utf8").split("\n").slice(0, -1);
    return lines.filter((line) => line.includes(`[${s.id}] rust pass:`));
}

export function countPasses(s: Pick<Session, "label" | "id" | "logPath">): Record<string, number> {
    const counts: Record<string, number> = {};
    for (const line of passesOf(s)) {
        const pass = parseRustPassLine(line);
        const epoch = /\sproject_memory_epoch=(\S+)/.exec(line)?.[1];
        if (!pass?.decision || !pass.reason || !epoch) {
            throw new Error(`session ${s.label} logged a pass that does not parse: ${line}`);
        }
        const key = `${pass.decision} reason=${pass.reason} project_memory_epoch=${epoch}`;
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

function summarizeAct(run: Run, act: Act, play: Play): ActSummary {
    const others = run.requests.filter((r) => ![act.actor, "C"].includes(r.session));
    const after = others.filter((r) => r.seq > act.seq);
    const turnBefore = others.filter((r) => r.seq <= act.seq).at(-1)?.turn ?? 0;
    const turnOf = (request?: RequestRecord) => (request ? request.turn - turnBefore : null);
    const { stored, withdrawn } = act;
    return {
        ...act,
        ...(stored && { storedStandsAtTurn: turnOf(after.find((r) => r.places[stored])) }),
        ...(withdrawn &&
            play === "stored" && {
                withdrawnGoneAtTurn: turnOf(after.find((r) => !r.places[withdrawn])),
            }),
        nextNewBytes: after[0]?.newBytes ?? null,
    };
}

/** Scores a run in which every act withdrew a rule. */
export function summarizeTakenBack(run: Run): Omit<TakenBack, "keptIds"> {
    const reader = run.requests.filter((request) => request.session === "A");
    const block = ({ places }: RequestRecord) =>
        WORDS.filter((word) => places[word]?.includes("project-memory"));
    const blocks: BlocksAround[] = [];
    const servedOn: TakenBack["servedOn"] = [];
    for (const { act, withdrawn, seq } of run.acts) {
        if (!withdrawn) throw new Error(`${act} withdrew no rule`);
        const before = reader.filter((request) => request.seq <= seq).at(-1);
        const behind = reader.filter((request) => request.seq > seq);
        const next = behind[0];
        if (!before || !next) throw new Error(`no request of A around ${act}`);
        const turns = next.turn - before.turn;
        blocks.push({ act, before: block(before), next: block(next), turns });
        const later = (request: RequestRecord) => request.sent.slice(1);
        const times = (request: RequestRecord, text: string) =>
            later(request).filter((message) => message === text).length;
        for (const request of behind) {
            const places = request.places[withdrawn] ?? [];
            const isAnew = later(request).some(
                (text) => text.includes(withdrawn) && times(request, text) > times(before, text),
            );
            if (isAnew || places.some((at) => !at.startsWith("message "))) {
                servedOn.push({ act, seq: request.seq, places });
            }
        }
    }
    return { blocks, servedOn };
}

function summarizeExtra(requests: readonly RequestRecord[]): PairSummary["extra"] {
    // The guidance in the system prompt names both tags. A message holds one with a line behind it as an element alone.
    const element = /<project-memory(?:-added)?>\\n/g;
    const sent = requests.flatMap((request) => request.sent);
    return {
        requests: requests.length,
        elements: sent.flatMap((text) => text.match(element) ?? []).length,
        rules: WORDS.filter((word) => requests.some(({ places }) => places[word])),
    };
}

async function measure(
    pair: Pair,
    play: Play,
    out: string,
    { extra, distance }: { extra: boolean; distance?: number },
): Promise<PairSummary> {
    // Ahead of the handlers below: nothing is open yet, so a signal ends the run at once.
    const bin = play === "taken-back" ? await hostBinary() : null;
    const run: Run = { act: "", requests: [], acts: [], stored: {} };
    const opened: Disposable[] = [];
    // The daemon outlives this process, so a signal ends the run by way of `disposeAll` too, also where
    // it is sent twice. One that comes while the sessions open takes effect once they are open and
    // `opened` holds them all.
    const stopped = new Promise<never>((_, reject) => {
        for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
            process.on(signal, () => reject(new Error(`stopped by ${signal}`)));
        }
    });
    stopped.catch(() => undefined);
    try {
        const world = await openWorld(pair, run, opened);
        if (extra) world.c = await openPi(run, "C", createPiIsolatedEnv(), world.stack, opened);
        const { a, b, c } = world;
        const sessions = c ? [a, b, c] : [a, b];
        let keptIds: KeptIds[] | undefined;
        const played = async () => {
            if (bin) keptIds = await playTakenBack(run, pair, world, bin);
            else if (distance) await playDistance(run, world, distance);
            else await playStored(run, world);
            await awaitPassLines(run, world);
        };
        try {
            await Promise.race([played(), stopped]);
        } finally {
            const lines = run.requests.map((request) => `${JSON.stringify(request)}\n`);
            writeReport(out, "requests.jsonl", lines.join(""));
            const passes = sessions.flatMap((s) =>
                passesOf(s).map((line) => `${s.label} ${line}\n`),
            );
            writeReport(out, "passes.log", passes.join(""));
        }
        const mocks = [...new Set(sessions.map((s) => s.mock))];
        const received = mocks.reduce((sum, mock) => sum + mock.requests().length, 0);
        return {
            pair,
            total: totals(run.requests),
            sessions: Object.fromEntries(
                sessions.map((s) => [
                    s.label,
                    { ...totals(requestsOf(run, s)), passes: countPasses(s) },
                ]),
            ),
            acts: run.acts.map((act) => summarizeAct(run, act, play)),
            leftOut: received - run.requests.length,
            ...(c && { extra: summarizeExtra(requestsOf(run, c)) }),
            ...(keptIds && { takenBack: { ...summarizeTakenBack(run), keptIds } }),
        };
    } finally {
        await disposeAll(opened);
    }
}

/** Makes the file anew: `wx` neither follows a link nor writes to a file that stands there. */
function writeReport(out: string, name: (typeof REPORTS)[number], text: string): void {
    writeFileSync(join(out, name), text, { flag: "wx" });
}

/**
 * Gives this process and its children a temporary directory of the run's own, and keeps what the host's
 * environment holds out of the run: keys, a proxy, downloads, settings of Eidnara and its fixture, and its
 * user's instructions to OpenCode.
 */
export function isolate(own: string): void {
    const outside = /^(?!no_).*_proxy$|^EIDNARA_(?!E2E_|SHM_)/i;
    for (const key of Object.keys(process.env)) {
        if (isSensitiveEnvKey(key) || outside.test(key)) delete process.env[key];
    }
    Object.assign(process.env, {
        TMPDIR: own,
        // Bun's own `fetch` keeps the proxy it started with, whatever is deleted. It goes by these two where
        // they are assigned, but not where one was deleted before.
        NO_PROXY: "127.0.0.1,localhost",
        no_proxy: "127.0.0.1,localhost",
        CARGO_NET_OFFLINE: "true",
        npm_config_offline: "true",
        OPENCODE_DISABLE_MODELS_FETCH: "1",
        OPENCODE_DISABLE_PROJECT_CONFIG: "1",
        OPENCODE_TEST_HOME: own,
        OPENCODE_TEST_MANAGED_CONFIG_DIR: own,
    });
}

/** Removes the noted directory of a run. It throws where a fixture's root in it was left, so that the caller keeps it. */
export function removeRun(own: string): void {
    removeFixtureRoot(own);
    if (existsSync(own)) throw new Error(`a fixture's root is left in ${own}`);
}

/**
 * Runs the play `taken-back` in a process of its own. That makes its directory beside the one of its reports and not
 * in it, since the paths of the daemon's sockets have a limit. Where the run fails, both stay, and it names its own:
 * a daemon can live on in it.
 */
export async function runTakenBack(pair: Pair): Promise<TakenBack | undefined> {
    const dir = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "pair-"))));
    const options = ["--pair", pair, "--play", "taken-back", "--out", dir];
    const script = Bun.spawn([process.execPath, import.meta.path, ...options], {
        env: { ...process.env, TMPDIR: tmpdir() },
        stdout: "ignore",
        stderr: "pipe",
    });
    const stderr = await new Response(script.stderr).text();
    const exitCode = await script.exited;
    if (exitCode !== 0) throw new Error(`exit ${exitCode}, its reports are in ${dir}: ${stderr}`);
    try {
        const summary = readFileSync(join(dir, "summary.json"), "utf8");
        return (JSON.parse(summary) as PairSummary).takenBack;
    } finally {
        removeFixtureRoot(dir);
    }
}

async function main(): Promise<void> {
    const { values } = parseArgs({
        options: {
            pair: { type: "string" },
            play: { type: "string", default: "stored" },
            extra: { type: "boolean", default: false },
            distance: { type: "string" },
            out: { type: "string" },
        },
    });
    const pair = PAIRS.find((known) => known === values.pair);
    const play = PLAYS.find((known) => known === values.play);
    const { extra, distance } = values;
    const isOther = play !== "stored" || extra;
    if (!pair || !play || !values.out || (extra && play !== "stored") || (distance && isOther)) {
        const options = `--pair ${PAIRS.join("|")} [--play ${PLAYS.join("|")}] --out <dir>`;
        const more = "and with the play `stored` one of --extra and --distance <n>";
        throw new Error(`usage: bun scripts/pair-memory.ts ${options}, ${more}`);
    }
    if (distance !== undefined && !/^[1-9]\d?$/.test(distance)) {
        throw new Error(`--distance takes a number of turns from 1 to 99, not ${distance}`);
    }
    const out = resolve(values.out);
    mkdirSync(out, { recursive: true });
    // A run that fails leaves no report of an earlier one.
    for (const name of REPORTS) rmSync(join(out, name), { force: true });
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    // Pi reads these of each directory above its own into its system prompt.
    const above: string[] = [];
    for (let dir = realpathSync(process.env.TMPDIR); above.at(-1) !== dir; dir = dirname(dir)) {
        above.push(dir);
    }
    const instructions = above
        .flatMap((dir) => INSTRUCTION_FILES.map((name) => join(dir, name)))
        .find((path) => existsSync(path));
    if (instructions) throw new Error(`TMPDIR lies below the instructions of ${instructions}`);
    const rust = detectRustModePrereqs();
    if (!rust.ok) throw new Error(rust.skipReason);
    const pi = detectPiPrereqs();
    if ((pair !== "oc-oc" || extra) && !pi.ok) throw new Error(pi.skipReason);
    // The harness makes its directories under `os.tmpdir()`, and its reaper of stale daemons scans that
    // directory. One of the process's own keeps both away from every other run. A failed run leaves it,
    // with the log of Pi's plugin. Its real path, for a client refuses a connection file below a link.
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "pm-"))));
    isolate(own);
    const options = { extra, distance: distance ? Number(distance) : undefined };
    const measured = await measure(pair, play, out, options).catch((error) => {
        console.error(`the run failed, and its directory is left: ${own}`);
        throw error;
    });
    const summary = JSON.stringify(measured, null, 2);
    removeRun(own);
    writeReport(out, "summary.json", `${summary}\n`);
    console.log(summary);
}

if (import.meta.main) {
    await main();
    // `RustTestHarness.sendPrompt` leaves a timer of three minutes, which would hold the process open.
    process.exit(0);
}
