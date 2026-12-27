#!/usr/bin/env bun
/**
 * Sessions A and B represent one person working on one project and share a daemon fixture.
 * For each session, the script records every model request and the bytes sent as new in that request.
 * The acts are STATE, CORRECT, OPPOSITE and RETIRE. FOLD runs unless the caller passes `--no-fold`.
 *
 * Run from <tree>/packages/e2e-tests:
 *   bun scripts/pair-memory.ts --pair pi-pi|oc-oc|pi-oc --out <dir> [--no-fold] [--probe]
 * buildDirectHostFixture() honours EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<prebuilt direct_host_fixture>.
 */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

// The harness creates its directories under os.tmpdir() and its stale-process reaper scans
// os.tmpdir(). A subdirectory of the caller's TMPDIR limits that scan to this script's runs.
const callerTmp = process.env.TMPDIR;
if (!callerTmp) throw new Error("TMPDIR must be set (the scratch t/ directory)");
const ownTmp = join(callerTmp, "pm");
mkdirSync(ownTmp, { recursive: true });
process.env.TMPDIR = ownTmp;

import { canonicalJson } from "../src/canonical-json";
import type { MockProvider, MockResponse, MockUsage } from "../src/mock-provider/server";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

type Json = Record<string, unknown>;
type Label = "A" | "B" | "C";
type Pair = "pi-pi" | "oc-oc" | "pi-oc";

const WORDS = ["zorvex", "quilmar", "tabs-brimwick", "spaces-dunmore", "velmont"] as const;
type Word = (typeof WORDS)[number];

const RULE_TEXT: Record<Word, string> = {
    zorvex: "House rule zorvex: every ledger export of the harbour office is written under the outbox directory.",
    quilmar:
        "House rule quilmar: every ledger export of the harbour office is written under the dispatch directory.",
    "tabs-brimwick": "Layout rule tabs-brimwick: indent the harbour ledger templates with tabs.",
    "spaces-dunmore":
        "Layout rule spaces-dunmore: indent the harbour ledger templates with four spaces and never with tabs.",
    velmont: "House rule velmont: name every tide table after the pier it was measured at.",
};

const USAGE: MockUsage = { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 };
const CONTEXT_LIMIT = Number(argument("--context-limit") ?? 60_000);
const FOLD_USAGE: MockUsage = {
    input_tokens: Number(argument("--fold-tokens") ?? 40_000),
    output_tokens: 10,
    cache_creation_input_tokens: 0,
};
const SUMMARIZER_LATENCY_MS = argument("--summarizer-latency-ms") ?? "2500";
const DAEMON_CONFIG = {
    history_summarizer: { model: "fixture/deterministic" },
    memory: { auto_capture: false },
};

function sessionConfig(connectionFile: string): Json {
    return {
        history_summarizer: { model: "fixture/deterministic" },
        host: { connection_file: connectionFile },
        memory: {
            enabled: true,
            auto_promote: false,
            // `--no-auto-search` turns the search hint off, as a user's `memory.auto_search.enabled: false` does.
            auto_search: { enabled: !process.argv.includes("--no-auto-search") },
            git_commit_indexing: { enabled: false },
        },
        context_researcher: { disable: true },
    };
}

function memoryId(label: string): string {
    return `mem_${createHash("sha256").update(label).digest("hex").slice(0, 32)}`;
}

const FILLER = [
    "the harbour clerk counts the crates on the north quay before the tide turns",
    "a grey ferry waits beside the salt store while the foreman signs the tally",
    "the lamp keeper writes the swell height on a slate near the pilot house",
    "two porters carry the rope coils past the chandlery toward the dry dock",
    "the night watch rings the bell twice when the fog reaches the breakwater",
];

function padded(head: string, bytes: number, salt: number): string {
    let text = head;
    for (let i = 0; text.length < bytes; i += 1) {
        text += ` ${FILLER[(salt + i) % FILLER.length]};`;
    }
    return text.slice(0, bytes);
}

function promptText(label: Label, turn: number): string {
    const unique = `${label === "A" ? "ostrel" : "bandro"}${String(turn).padStart(2, "0")}wick`;
    return padded(`Step ${unique} of the harbour ledger task for session ${label}:`, 300, turn);
}

function answerText(label: Label, turn: number): string {
    return padded(`Answer ${turn} of session ${label}, noted as planned:`, 500, turn + 2);
}

interface WordHit {
    present: boolean;
    inM0: boolean;
    inProjectMemory: boolean;
    later: { index: number; blocks: string[] }[];
}

interface Rec {
    seq: number;
    session: Label;
    harness: "pi" | "opencode";
    index: number;
    act: string;
    turn: number;
    turnKind: string;
    messages: number;
    totalBytes: number;
    prevCount: number | null;
    k: number | null;
    newBytes: number;
    m0Changed: boolean | null;
    rebuilt: boolean;
    first: boolean;
    m0Bytes: number;
    m0HasSessionHistory: boolean;
    m0HasProjectMemory: boolean;
    historyBytes: number;
    systemBytes: number;
    systemChanged: boolean | null;
    words: Record<Word, WordHit>;
    wordsInSystem: Word[];
    /** Distinct flood rules in the request, those of them in the first message, and the notes of added memories served. */
    flood: number;
    floodInM0: number;
    addedNotes: number;
}

type Step = (body: Json) => MockResponse;

class Session {
    readonly recs: Rec[] = [];
    readonly queue: Step[] = [];
    readonly anomalies: string[] = [];
    prev: string[] | null = null;
    prevSystem: string | null = null;
    lastBody: Json = {};
    turns = 0;
    turnKind = "turn";
    id = "";
    constructor(
        readonly label: Label,
        readonly harness: "pi" | "opencode",
        readonly send: (text: string) => Promise<unknown>,
        readonly bashInput: (command: string) => Json,
    ) {}
}

const run = { seq: 0, act: "WARMUP", aux: 0, notes: [] as string[] };

type Plain = null | boolean | number | string | Plain[] | { [key: string]: Plain };

function strip(value: unknown): Plain {
    if (Array.isArray(value)) return value.map(strip);
    if (value && typeof value === "object") {
        const out: { [key: string]: Plain } = {};
        for (const [key, child] of Object.entries(value)) {
            if (key !== "cache_control") out[key] = strip(child);
        }
        return out;
    }
    return (value ?? null) as Plain;
}

function blocksHolding(message: unknown, word: string): string[] {
    const content = (message as { content?: unknown } | null)?.content;
    if (!Array.isArray(content)) return ["string"];
    return (content as Json[])
        .filter((block) => canonicalJson(strip(block)).includes(word))
        .map((block) => String(block.type ?? "unknown"));
}

function wordHits(messages: unknown[], texts: string[]): Record<Word, WordHit> {
    const m0 = texts[0] ?? "";
    const start = m0.lastIndexOf("<project-memory>");
    const end = m0.lastIndexOf("</project-memory>");
    const block = start >= 0 && end > start ? m0.slice(start, end) : "";
    const hits = {} as Record<Word, WordHit>;
    for (const word of WORDS) {
        const later = texts
            .map((text, index) => ({ text, index }))
            .filter(({ text, index }) => index > 0 && text.includes(word))
            .map(({ index }) => ({ index, blocks: blocksHolding(messages[index], word) }));
        const inM0 = m0.includes(word);
        hits[word] = {
            present: inM0 || later.length > 0,
            inM0,
            inProjectMemory: block.includes(word),
            later,
        };
    }
    return hits;
}

function historyBytes(m0: string): number {
    const start = m0.indexOf("<session-history>");
    const end = m0.indexOf("</session-history>");
    if (start < 0 || end < start) return 0;
    return Buffer.byteLength(m0.slice(start + "<session-history>".length, end));
}

function record(s: Session, body: Json): void {
    const messages = Array.isArray(body.messages) ? (body.messages as unknown[]) : [];
    const texts = messages.map((message) => canonicalJson(strip(message)));
    const sizes = texts.map((text) => Buffer.byteLength(text));
    const system = canonicalJson(strip(body.system ?? null));
    const prev = s.prev;
    let k = 0;
    if (prev) while (k < texts.length && k < prev.length && texts[k] === prev[k]) k += 1;
    const m0Changed = prev ? texts[0] !== prev[0] : null;
    const newBytes = sizes.slice(k).reduce((sum, size) => sum + size, 0);
    run.seq += 1;
    s.recs.push({
        seq: run.seq,
        session: s.label,
        harness: s.harness,
        index: s.recs.length,
        act: run.act,
        turn: s.turns,
        turnKind: s.turnKind,
        messages: texts.length,
        totalBytes: sizes.reduce((sum, size) => sum + size, 0),
        prevCount: prev ? prev.length : null,
        k: prev ? k : null,
        newBytes,
        m0Changed,
        rebuilt: prev !== null && (m0Changed === true || k < prev.length - 1),
        first: prev === null,
        m0Bytes: sizes[0] ?? 0,
        m0HasSessionHistory: (texts[0] ?? "").includes("<session-history>"),
        m0HasProjectMemory: (texts[0] ?? "").includes("<project-memory>"),
        historyBytes: historyBytes(texts[0] ?? ""),
        systemBytes: Buffer.byteLength(system),
        systemChanged: s.prevSystem === null ? null : system !== s.prevSystem,
        words: wordHits(messages, texts),
        wordsInSystem: WORDS.filter((word) => system.includes(word)),
        flood: new Set(texts.join("\n").match(/floodrule-\d\d/g) ?? []).size,
        floodInM0: new Set((texts[0] ?? "").match(/floodrule-\d\d/g) ?? []).size,
        addedNotes: texts.join("\n").split("<project-memory-added").length - 1,
    });
    s.prev = texts;
    s.prevSystem = system;
    s.lastBody = body;
}

/** Records the request under the session `pick` names and answers it with that session's next step. */
function route(
    mock: MockProvider,
    pick: (body: Json, headers: Record<string, string>) => Session | null,
): void {
    mock.addMatcher((body, headers) => {
        const s = pick(body, headers);
        if (s === null) {
            run.aux += 1;
            return null;
        }
        record(s, body);
        const step = s.queue.shift();
        if (step) return step(body);
        s.anomalies.push(`request ${s.recs.length - 1} had no scripted step`);
        return { text: "unscripted", usage: USAGE };
    });
    mock.setDefault({ text: "aux", usage: USAGE });
}

function toolUse(id: string, name: string, input: Json, usage: MockUsage): MockResponse {
    return { content: [{ type: "tool_use", id, name, input }], stop_reason: "tool_use", usage };
}

function toolResultText(body: Json, callId: string): string | null {
    for (const message of (body.messages ?? []) as { content?: unknown }[]) {
        if (!Array.isArray(message.content)) continue;
        for (const block of message.content as Json[]) {
            if (block.type !== "tool_result" || block.tool_use_id !== callId) continue;
            if (typeof block.content === "string") return block.content;
            return ((block.content ?? []) as Json[])
                .map((inner) => String(inner.text ?? ""))
                .join("\n");
        }
    }
    return null;
}

/** One typed prompt that the mock answers with one tool call and then a final text. */
async function drive(
    s: Session,
    kind: string,
    head: string,
    tool: string,
    input: Json,
    usage: MockUsage,
): Promise<string> {
    s.turns += 1;
    s.turnKind = kind;
    const before = s.recs.length;
    const callId = `toolu_pm_${s.label}_${s.turns}`;
    s.queue.length = 0;
    s.queue.push(
        () => toolUse(callId, tool, input, usage),
        () => ({ text: answerText(s.label, s.turns), usage }),
    );
    await s.send(head);
    if (s.recs[0]?.m0HasSessionHistory !== true) {
        throw new Error(
            `session ${s.label}: the first request holds no <session-history>, so the daemon did not transform it. ` +
                "The plugins refuse a daemon whose docs/host-wire-protocol.md differs from this tree's; see plugin.log.",
        );
    }
    const made = s.recs.length - before;
    if (made !== 2) s.anomalies.push(`turn ${s.turns} (${kind}) made ${made} requests`);
    const result = toolResultText(s.lastBody, callId);
    if (result === null) s.anomalies.push(`turn ${s.turns} (${kind}) returned no tool_result`);
    console.log(`[${run.act}] ${s.label} turn ${s.turns} ${kind}: ${made} requests`);
    return result ?? "";
}

function turn(s: Session, usage: MockUsage = USAGE, kind = "turn"): Promise<string> {
    const input = s.bashInput(`printf 'pm-${s.label}-${s.turns + 1}'`);
    return drive(s, kind, promptText(s.label, s.turns + 1), "bash", input, usage);
}

function memoryCall(s: Session, input: Json): Promise<string> {
    const head = padded(
        `Keep project memory current, note ${s.label}${s.turns + 1}mem:`,
        300,
        s.turns + 1,
    );
    return drive(s, `memory:${String(input.action)}`, head, "eidnara_memory", input, USAGE);
}

function objectIdOf(result: string): string {
    const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(result)?.[1];
    if (!id) throw new Error(`memory tool returned no object: ${result}`);
    return id;
}

interface World {
    stack: HermeticHostStack;
    a: Session;
    b: Session;
    workdir: string;
    logs(): string[];
    dispose(): Promise<void>;
}

const SESSION_HEADERS = ["x-opencode-session-id", "x-session-affinity", "x-session-id"];

async function startStack(dataDir: string): Promise<HermeticHostStack> {
    return HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        daemonConfig: DAEMON_CONFIG,
        daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_LATENCY_MS: SUMMARIZER_LATENCY_MS },
    });
}

async function openPi(label: Label, env: PiIsolatedEnv, connectionFile: string) {
    const pi = await PiTestHarness.create({
        env,
        eidnaraConfig: sessionConfig(connectionFile),
        modelContextLimit: CONTEXT_LIMIT,
    });
    const send = async (text: string) => {
        const result = await pi.sendPrompt(text);
        if (result.exitCode !== null || result.signalCode !== null) {
            throw new Error(
                `Pi ${label} exited (${result.exitCode ?? result.signalCode}): ${result.stderr}`,
            );
        }
        return result;
    };
    const s = new Session(label, "pi", send, (command) => ({ command }));
    route(pi.mock, () => s);
    s.id = String((await pi.getState()).sessionId ?? "");
    return { s, pi };
}

async function openOpenCode() {
    const { host: _host, ...config } = sessionConfig("");
    const h = await RustTestHarness.createWithHost(
        { modelContextLimit: CONTEXT_LIMIT, eidnaraConfig: config },
        (env) => startStack(env.dataDir),
    );
    const byId = new Map<string, Session>();
    route(h.mock, (body, headers) => {
        if (!JSON.stringify(body.system ?? "").includes("## Eidnara")) return null;
        const id = SESSION_HEADERS.map((name) => headers[name]).find(
            (value) => value !== undefined,
        );
        const s = id === undefined ? undefined : byId.get(id);
        if (!s) run.notes.push(`main OpenCode request of unknown session ${id ?? "(no header)"}`);
        return s ?? null;
    });
    const open = async (label: Label) => {
        const id = await h.createSession();
        const bash = (command: string) => ({ command, description: "print a marker" });
        const s = new Session(label, "opencode", (text) => h.sendPrompt(id, text), bash);
        s.id = id;
        byId.set(id, s);
        return s;
    };
    return { h, open };
}

function logLines(path: string): string[] {
    return existsSync(path) ? readFileSync(path, "utf8").split("\n").filter(Boolean) : [];
}

async function openWorld(pair: Pair): Promise<World> {
    if (pair === "pi-pi") {
        const env = createPiIsolatedEnv();
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        const stack = await startStack(dataDir);
        await awaitStore(stack, env.workdir);
        const first = await openPi("A", env, stack.connectionFile);
        const second = await openPi("B", env, stack.connectionFile);
        return {
            stack,
            a: first.s,
            b: second.s,
            workdir: env.workdir,
            logs: () => logLines(join(env.baseDir, "eidnara.log")),
            dispose: async () => {
                await first.pi.dispose().catch((error) => console.error(error));
                await second.pi.dispose().catch((error) => console.error(error));
                await stack.stop();
                rmSync(env.baseDir, { recursive: true, force: true });
            },
        };
    }
    const { h, open } = await openOpenCode();
    await awaitStore(h.host, h.env.workdir);
    if (pair === "oc-oc") {
        const a = await open("A");
        const b = await open("B");
        return {
            stack: h.host,
            a,
            b,
            workdir: h.env.workdir,
            logs: () => logLines(h.logPath),
            dispose: () => h.dispose(),
        };
    }
    const env = { ...createPiIsolatedEnv(), workdir: h.env.workdir };
    const first = await openPi("A", env, h.host.connectionFile);
    const b = await open("B");
    return {
        stack: h.host,
        a: first.s,
        b,
        workdir: h.env.workdir,
        logs: () => [...logLines(join(env.baseDir, "eidnara.log")), ...logLines(h.logPath)],
        dispose: async () => {
            await first.pi.dispose().catch((error) => console.error(error));
            rmSync(env.baseDir, { recursive: true, force: true });
            await h.dispose();
        },
    };
}

function wordState(rec: Rec | undefined): string {
    if (!rec) return "(no request)";
    return WORDS.map((word) => `${word}=${whereOf(rec.words[word])}`).join(" ");
}

/** The first request of a session that a new Pi process opens on the same project. */
async function freshPiView(env: PiIsolatedEnv, connectionFile: string): Promise<string> {
    const fresh = await openPi("A", env, connectionFile);
    try {
        await turn(fresh.s);
        return wordState(fresh.s.recs[0]);
    } finally {
        await fresh.pi.dispose();
    }
}

/** Shows how a tool-created rule, a code observation, a seed, a revise and an archive reach a new session. */
async function probe(out: string): Promise<void> {
    const env = createPiIsolatedEnv();
    const dataDir = join(env.baseDir, "host");
    mkdirSync(dataDir);
    const stack = await startStack(dataDir);
    const lines: string[] = [];
    const say = (line: string) => {
        lines.push(line);
        console.log(line);
    };
    try {
        await awaitStore(stack, env.workdir);
        const { s, pi } = await openPi("B", env, stack.connectionFile);
        const own = (entry: string) => entry.includes(`[${s.id}] rust pass:`);
        try {
            const view = () => freshPiView(env, stack.connectionFile);
            await turn(s);
            say(`m0 head: ${JSON.stringify(s.lastBody.messages).slice(0, 700)}`);
            const rule = { category: "PROJECT_RULES", content: RULE_TEXT.zorvex };
            const created = await memoryCall(s, { action: "create", ...rule });
            say(`tool create: ${created}`);
            const toolId = objectIdOf(created);
            say(`new session after tool create: ${await view()}`);
            const observed = await stack.memoryAdmission(toolId, "code_observed").catch(String);
            say(
                `memoryAdmission(code_observed) on the tool-created rule: ${JSON.stringify(observed)}`,
            );
            say(`new session after code_observed: ${await view()}`);
            const seedId = memoryId("probe-seed");
            const seeded = await stack.memorySeed(
                toolId,
                seedId,
                "PROJECT_RULES",
                RULE_TEXT.velmont,
            );
            say(`memorySeed: ${JSON.stringify(seeded)}`);
            say(`new session after seed: ${await view()}`);
            const revise = { action: "revise", objectId: seedId, category: "PROJECT_RULES" };
            const refused = await memoryCall(s, { ...revise, content: RULE_TEXT.quilmar });
            say(`tool revise of the seeded rule: ${refused}`);
            const revised = await memoryCall(s, {
                ...revise,
                objectId: toolId,
                content: RULE_TEXT.quilmar,
            });
            say(`tool revise of the tool-created rule: ${revised}`);
            say(`new session after revise: ${await view()}`);
            const second = memoryId("probe-seed-2");
            const third = memoryId("probe-seed-3");
            const anchor = objectIdOf(revised);
            await stack.memorySeed(anchor, second, "PROJECT_RULES", RULE_TEXT["tabs-brimwick"]);
            await stack.memorySeed(anchor, third, "PROJECT_RULES", RULE_TEXT["spaces-dunmore"]);
            say(`new session after two more seeds: ${await view()}`);
            const quarantined = await stack.memoryAdmission(seedId, "quarantine").catch(String);
            say(`memoryAdmission(quarantine) on the first seed: ${JSON.stringify(quarantined)}`);
            say(`new session after that: ${await view()}`);
            const archived = await memoryCall(s, { action: "archive", objectId: second });
            say(`tool archive of the second seed: ${archived}`);
            say(`new session after that: ${await view()}`);
            const rejected = await stack.memoryAdmission(third, "explicit_reject").catch(String);
            say(`memoryAdmission(explicit_reject) on the third seed: ${JSON.stringify(rejected)}`);
            say(`new session after that: ${await view()}`);
            const archivedTool = await memoryCall(s, { action: "archive", objectId: anchor });
            say(`tool archive of the revised tool-created rule: ${archivedTool}`);
            say(`new session after that: ${await view()}`);
            await turn(s);
            say(`own session at the end: ${wordState(s.recs.at(-1))}`);
        } finally {
            await pi.dispose();
        }
        const log = logLines(join(env.baseDir, "eidnara.log"));
        writeFileSync(join(out, "probe-plugin.log"), `${log.join("\n")}\n`);
        writeFileSync(join(out, "probe-host.log"), stack.hostLog());
        for (const line of log.filter(own)) say(line.slice(0, 190));
    } finally {
        writeFileSync(join(out, "probe.txt"), `${lines.join("\n")}\n`);
        await stack.stop();
        rmSync(env.baseDir, { recursive: true, force: true });
    }
}

interface Act {
    name: string;
    actor: Label;
    other: Label;
    word: Word | null;
    gone: Word | null;
    markSeq: number;
    otherTurnsAtMark: number;
    detail: Json;
}

interface Stored {
    candidate: string;
    seeded: string;
}

const acts: Act[] = [];
const stored: Partial<Record<Word, Stored>> = {};

function mark(
    name: string,
    actor: Session,
    other: Session,
    word: Word | null,
    gone: Word | null,
    detail: Json,
): void {
    const at = { markSeq: run.seq, otherTurnsAtMark: other.turns };
    acts.push({ name, actor: actor.label, other: other.label, word, gone, ...at, detail });
    console.log(
        `[${run.act}] act ${name} by ${actor.label}: ${JSON.stringify(detail).slice(0, 400)}`,
    );
}

/** The actor creates the rule through the tool; the fixture then admits a verified copy of the same text. */
async function store(
    w: World,
    name: string,
    actor: Session,
    other: Session,
    word: Word,
): Promise<void> {
    const rule = { category: "PROJECT_RULES", content: RULE_TEXT[word] };
    const tool = await memoryCall(actor, { action: "create", ...rule });
    const candidate = objectIdOf(tool);
    const seeded = memoryId(`pair-memory-${word}`);
    const admission = await w.stack.memorySeed(candidate, seeded, rule.category, rule.content);
    stored[word] = { candidate, seeded };
    mark(name, actor, other, word, null, { tool, admission, candidate, seeded });
}

/** The actor revises its tool-created rule; the fixture admits the new text and withdraws the old verified copy. */
async function correct(
    w: World,
    actor: Session,
    other: Session,
    from: Word,
    to: Word,
): Promise<void> {
    const old = stored[from];
    if (!old) throw new Error(`${from} was never stored`);
    const rule = { category: "PROJECT_RULES", content: RULE_TEXT[to] };
    const tool = await memoryCall(actor, { action: "revise", objectId: old.candidate, ...rule });
    const candidate = objectIdOf(tool);
    const seeded = memoryId(`pair-memory-${to}`);
    const admission = await w.stack.memorySeed(candidate, seeded, rule.category, rule.content);
    const withdrawal = await w.stack.memoryAdmission(old.seeded, "quarantine");
    stored[to] = { candidate, seeded };
    mark("CORRECT", actor, other, to, from, { tool, admission, withdrawal, candidate, seeded });
}

/** The actor archives the verified copy through the tool. */
async function retire(w: World, actor: Session, other: Session, word: Word): Promise<void> {
    const target = stored[word];
    if (!target) throw new Error(`${word} was never stored`);
    const tool = await memoryCall(actor, { action: "archive", objectId: target.seeded });
    const detail: Json = { tool, archived: target.seeded };
    if (!tool.includes('"outcome":"applied"')) {
        actor.anomalies.push(`archive of ${word} was not applied: ${tool}`);
        detail.withdrawal = await w.stack.memoryAdmission(target.seeded, "quarantine");
    }
    mark("RETIRE", actor, other, null, word, detail);
}

async function sessionStatus(w: World, s: Session): Promise<Json> {
    const identity = { project_root: w.workdir, harness: s.harness, session: s.id };
    const status: Json = await w.stack
        .contextRequest(identity, { method: "session.status", session_id: s.id })
        .catch((error) => ({ error: String(error) }));
    const keep = [
        "error",
        "usage",
        "history_segment_count",
        "history_summarizer",
        "coverage_ordinal",
        "row_version",
    ];
    return Object.fromEntries(keep.filter((key) => key in status).map((key) => [key, status[key]]));
}

/**
 * `--distance N`: B states one rule, A takes N typed turns with the note of it standing (the first of them
 * carries the note), then B retires the rule and A takes the turn that sees the withdrawal. It measures what
 * the withdrawal of a told row costs by its distance from the note.
 */
async function playDistance(w: World, distance: number): Promise<void> {
    const { a, b } = w;
    run.act = "WARMUP";
    for (const s of [a, a, a, b, b, b]) await turn(s);
    run.act = "STATE";
    await store(w, "STATE", b, a, "zorvex");
    for (let n = 0; n < distance; n += 1) await turn(a);
    await turn(b);
    run.act = "RETIRE";
    await retire(w, b, a, "zorvex");
    await turn(a);
    await turn(a);
    await turn(b);
    run.act = "CLOSING";
    await turn(a);
    await turn(b);
}

async function playActs(w: World, fold: boolean, foldInfo: Json): Promise<void> {
    const { a, b } = w;
    const turns = async (...order: Session[]) => {
        for (const s of order) await turn(s);
    };
    run.act = "WARMUP";
    await turns(a, a, a, b, b, b);
    run.act = "STATE";
    await store(w, "STATE", b, a, "zorvex");
    await turns(a, a, b);
    run.act = "CORRECT";
    await correct(w, b, a, "zorvex", "quilmar");
    await turns(a, a, b);
    run.act = "OPPOSITE";
    await store(w, "OPPOSITE-A", a, b, "tabs-brimwick");
    await store(w, "OPPOSITE-B", b, a, "spaces-dunmore");
    await turns(a, b, a, b);
    run.act = "RETIRE";
    await retire(w, b, a, "quilmar");
    await turns(a, a, b);
    const waits: Record<string, number> = {};
    const idle = async (before: string) => {
        const start = Date.now();
        while ((await w.stack.historySummarizerLive()) && Date.now() - start < 90_000)
            await Bun.sleep(100);
        waits[before] = Date.now() - start;
    };
    if (fold) {
        run.act = "FOLD";
        foldInfo.before = await sessionStatus(w, a);
        await turn(a, FOLD_USAGE, "turn:fold-usage");
        foldInfo.summarizerLiveBeforeWrite = await w.stack.historySummarizerLive();
        await store(w, "FOLD", b, a, "velmont");
        foldInfo.summarizerLiveAfterWrite = await w.stack.historySummarizerLive();
        foldInfo.afterWrite = await sessionStatus(w, a);
        foldInfo.summarizerWaitsMs = waits;
        for (const before of ["A turn 1 of 3", "A turn 2 of 3", "A turn 3 of 3"]) {
            await idle(before);
            await turn(a);
        }
        await turn(b);
        await idle("A closing turn");
        foldInfo.afterTurns = await sessionStatus(w, a);
    }
    run.act = "CLOSING";
    await turns(a, b);
    if (fold) foldInfo.atEnd = await sessionStatus(w, a);
    if (process.argv.includes("--extra")) await playExtra(w);
}

/** The session of another project and another home on the same daemon, where `--extra` opens one. */
let bystander: Session | null = null;

/**
 * The acts behind the script's own, for `--extra`: nine rules stored at once, twenty-five more, a
 * correction of a rule that a rebuilt block holds, and a session of another project on the same
 * daemon that must see none of this project's rows.
 */
async function playExtra(w: World): Promise<void> {
    const { a, b } = w;
    const anchor = (stored.velmont ?? stored["spaces-dunmore"])?.candidate;
    if (!anchor) throw new Error("no stored rule to anchor the flood");
    const flood = async (from: number, count: number) => {
        for (let n = from; n < from + count; n += 1) {
            const word = `floodrule-${String(n).padStart(2, "0")}`;
            const text = `Flood rule ${word}: keep the made-up setting number ${n} as it is.`;
            await w.stack.memorySeed(
                anchor,
                memoryId(`pair-memory-${word}`),
                "PROJECT_RULES",
                text,
            );
        }
    };
    run.act = "FLOOD9";
    await flood(0, 9);
    await turn(a);
    await turn(a);
    await turn(b);
    run.act = "FLOOD25";
    await flood(9, 25);
    await turn(a);
    await turn(b);
    await turn(a);
    run.act = "BLOCKLINE";
    // The rule that every build's block of A holds by now: the fold of A composed it into the block.
    const old = stored.velmont?.seeded ?? memoryId("pair-memory-floodrule-00");
    const text =
        "Use the velmont-corrected release train for every hotfix, as corrected in the extra act.";
    await w.stack.memorySeed(
        anchor,
        memoryId("pair-memory-velmont-corrected"),
        "PROJECT_RULES",
        text,
    );
    await w.stack.memoryAdmission(old, "quarantine");
    await turn(a);
    await turn(b);
    await turn(a);
    if (a.harness !== "pi") return;
    run.act = "BYSTANDER";
    const env = createPiIsolatedEnv();
    const other = await openPi("C", env, w.stack.connectionFile);
    bystander = other.s;
    try {
        await turn(other.s);
        await turn(other.s);
    } finally {
        await other.pi.dispose().catch((error) => console.error(error));
        rmSync(env.baseDir, { recursive: true, force: true });
    }
}
function whereOf(hit: WordHit): string {
    const later = hit.later.map(({ index, blocks }) => `m${index}[${blocks.join("+")}]`);
    const first = hit.inProjectMemory ? "m0:project-memory" : hit.inM0 ? "m0" : "";
    return [first, ...later].filter(Boolean).join(",") || "-";
}

function totals(recs: Rec[]): Json {
    const sum = (list: Rec[]) => list.reduce((bytes, rec) => bytes + rec.newBytes, 0);
    const rebuilt = recs.filter((rec) => rec.rebuilt);
    return {
        requests: recs.length,
        rebuilt: rebuilt.length,
        rebuiltNewBytes: sum(rebuilt),
        newBytesAllRequests: sum(recs),
        firstRequestBytes: sum(recs.filter((rec) => rec.first)),
        newBytesAfterFirstRequest: sum(recs.filter((rec) => !rec.first)),
        rebuiltRequests: rebuilt.map(
            (rec) => `${rec.session}${rec.index}:${rec.act}:${rec.newBytes}`,
        ),
    };
}

function arrival(act: Act, other: Session): Json {
    const after = other.recs.filter((rec) => rec.seq > act.markSeq);
    const at = (rec: Rec | undefined, word: Word): Json =>
        rec
            ? {
                  turnsAfterAct: rec.turn - act.otherTurnsAtMark,
                  requestIndex: rec.index,
                  duringAct: rec.act,
                  newBytes: rec.newBytes,
                  rebuilt: rec.rebuilt,
                  where: whereOf(rec.words[word]),
              }
            : { never: true, turnsObserved: other.turns - act.otherTurnsAtMark };
    const out: Json = { act: act.name, actor: act.actor, otherSession: act.other };
    const { word, gone } = act;
    if (word) {
        out.word = word;
        out.shows = at(
            after.find((rec) => rec.words[word].present),
            word,
        );
    }
    if (gone) {
        const before = other.recs.filter((rec) => rec.seq <= act.markSeq).at(-1);
        out.oldWord = gone;
        out.oldWordShownBeforeAct = before?.words[gone].present ?? false;
        out.oldWordGone = at(
            after.find((rec) => !rec.words[gone].present),
            gone,
        );
    }
    return out;
}

function passLines(w: World): { label: string; line: string }[] {
    const sessions = [w.a, w.b];
    return w
        .logs()
        .filter((line) => line.includes("rust pass:"))
        .sort((x, y) =>
            x.slice(0, 26) < y.slice(0, 26) ? -1 : x.slice(0, 26) > y.slice(0, 26) ? 1 : 0,
        )
        .map((line) => ({
            label: sessions.find((s) => line.includes(`[${s.id}]`))?.label ?? "?",
            line,
        }));
}

function passCounts(
    lines: { label: string; line: string }[],
    label: string,
): Record<string, number> {
    const counts: Record<string, number> = {};
    for (const { line } of lines.filter((entry) => entry.label === label)) {
        const field = (name: string) => new RegExp(`\\s${name}=(\\S+)`).exec(line)?.[1] ?? "?";
        const key = `${field("decision")} reason=${field("reason")} project_memory_epoch=${field("project_memory_epoch")}`;
        counts[key] = (counts[key] ?? 0) + 1;
    }
    return counts;
}

function noSummaryCounts(w: World, s: Session): Record<string, number> {
    const counts: Record<string, number> = {};
    for (const line of w.logs()) {
        if (!line.includes(`[${s.id}] fact pass `)) continue;
        const key = /"no_summary":"([^"]*)"/.exec(line)?.[1] ?? "(none)";
        counts[key] = (counts[key] ?? 0) + 1;
    }
    return counts;
}

function writeOutputs(
    out: string,
    pair: Pair,
    w: World,
    foldInfo: Json,
    error: string | null,
): void {
    const sessions = [w.a, w.b];
    const all = sessions.flatMap((s) => s.recs).sort((x, y) => x.seq - y.seq);
    const passes = passLines(w);
    writeFileSync(
        join(out, "requests.jsonl"),
        `${all.map((rec) => JSON.stringify(rec)).join("\n")}\n`,
    );
    const header =
        "seq\tsession\tindex\tact\tturn\tkind\tmessages\ttotalBytes\tprevCount\tk\tnewBytes\tm0Changed\trebuilt\twords";
    const rows = all.map((rec) =>
        [
            rec.seq,
            rec.session,
            rec.index,
            rec.act,
            rec.turn,
            rec.turnKind,
            rec.messages,
            rec.totalBytes,
            rec.prevCount ?? "",
            rec.k ?? "",
            rec.newBytes,
            rec.m0Changed ?? "",
            rec.first ? "first" : rec.rebuilt,
            wordState(rec),
        ].join("\t"),
    );
    writeFileSync(join(out, "requests.tsv"), `${[header, ...rows].join("\n")}\n`);
    writeFileSync(
        join(out, "passes.log"),
        `${passes.map((p) => `${p.label} ${p.line}`).join("\n")}\n`,
    );
    writeFileSync(join(out, "plugin.log"), `${w.logs().join("\n")}\n`);
    writeFileSync(join(out, "host.log"), w.stack.logFile());
    const last = (s: Session) => s.recs.at(-1);
    const finalWords = Object.fromEntries(
        sessions.map((s) => [
            s.label,
            Object.fromEntries(
                WORDS.map((word) => [word, last(s) ? whereOf((last(s) as Rec).words[word]) : "-"]),
            ),
        ]),
    );
    const inBlock = (s: Session, word: Word) => last(s)?.words[word].inProjectMemory === true;
    const summary = {
        pair,
        fixture: process.env.EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN ?? "(built by the harness)",
        config: {
            contextLimit: CONTEXT_LIMIT,
            foldInputTokens: FOLD_USAGE.input_tokens,
            summarizerLatencyMs: SUMMARIZER_LATENCY_MS,
            daemonConfig: DAEMON_CONFIG,
            sessionConfig: sessionConfig("<the stack's connection file>"),
        },
        error,
        sessions: Object.fromEntries(
            sessions.map((s) => [
                s.label,
                {
                    harness: s.harness,
                    id: s.id,
                    typedTurns: s.turns,
                    ...totals(s.recs),
                    foldedHistoryFromRequest:
                        s.recs.find((rec) => rec.historyBytes > 0)?.index ?? null,
                    passes: passCounts(passes, s.label),
                    passFactsNoSummary: noSummaryCounts(w, s),
                    anomalies: s.anomalies,
                },
            ]),
        ),
        total: totals(all),
        acts: acts.map((act) => arrival(act, act.other === "A" ? w.a : w.b)),
        finalWords,
        endStateAsExpected: sessions.every(
            (s) =>
                (["tabs-brimwick", "spaces-dunmore", "velmont"] as Word[]).every((word) =>
                    inBlock(s, word),
                ) &&
                !inBlock(s, "zorvex") &&
                !inBlock(s, "quilmar"),
        ),
        fold: foldInfo,
        auxRequests: run.aux,
        notes: run.notes,
        actDetails: acts,
    };
    // `--dump-last` keeps the last request of each session whole, to read a note as a provider gets it.
    if (process.argv.includes("--dump-last")) {
        for (const s of sessions)
            writeFileSync(join(out, `last-${s.label}.json`), JSON.stringify(s.lastBody));
    }
    if (bystander) {
        const lines = bystander.recs.map((rec) => JSON.stringify(rec)).join("\n");
        writeFileSync(join(out, "bystander.jsonl"), `${lines}\n`);
    }
    writeFileSync(join(out, "summary.json"), `${JSON.stringify(summary, null, 2)}\n`);
    console.log(JSON.stringify({ sessions: summary.sessions, total: summary.total }, null, 1));
    for (const act of summary.acts) console.log(JSON.stringify(act));
    console.log(
        `finalWords ${JSON.stringify(finalWords)} endStateAsExpected=${summary.endStateAsExpected}`,
    );
}

function argument(name: string): string | undefined {
    const at = process.argv.indexOf(name);
    return at < 0 ? undefined : process.argv[at + 1];
}

async function main(): Promise<void> {
    const pair = argument("--pair") as Pair | undefined;
    const out = argument("--out");
    if (!out || !pair || !["pi-pi", "oc-oc", "pi-oc"].includes(pair)) {
        throw new Error(
            "usage: bun scripts/pair-memory.ts --pair pi-pi|oc-oc|pi-oc --out <dir> [--no-fold] [--probe]",
        );
    }
    const rust = detectRustModePrereqs();
    const pi = detectPiPrereqs();
    if (!rust.ok) throw new Error(`rust prerequisites: ${rust.skipReason}`);
    if (pair !== "oc-oc" && !pi.ok) throw new Error(`pi prerequisites: ${pi.skipReason}`);
    mkdirSync(out, { recursive: true });
    console.log(`fixture: ${await buildDirectHostFixture()}`);
    if (process.argv.includes("--probe")) return probe(out);
    const w = await openWorld(pair);
    const foldInfo: Json = {};
    let error: string | null = null;
    try {
        console.log(
            `sessions: A ${w.a.harness} ${w.a.id}, B ${w.b.harness} ${w.b.id}, project ${w.workdir}`,
        );
        const distance = argument("--distance");
        if (distance !== undefined) await playDistance(w, Number(distance));
        else await playActs(w, !process.argv.includes("--no-fold"), foldInfo);
        await Bun.sleep(1_000);
    } catch (failure) {
        error = failure instanceof Error ? (failure.stack ?? failure.message) : String(failure);
        console.error(error);
    } finally {
        try {
            writeOutputs(out, pair, w, foldInfo, error);
        } finally {
            await w.dispose();
        }
    }
    if (error !== null) process.exit(1);
}

await main();
process.exit(0);
