/**
 * Outside seat h271: two named people on one project and one data root in Pi, and the roads from the first person's
 * ten preferences to what the second person's session is given.
 *
 *   TMPDIR=<scratch> bun outside-h271/pi.ts <out-dir> [phases]
 */

import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    capturePrompt,
    flatten,
    noteHitsIn,
    install,
    MEMORY_CONFIG,
    memoryBlock,
    newScript,
    type Script,
    storeRows,
    tokensIn,
    toolResult,
    USAGE,
} from "./lib";
import { moveToSecondRoot, reachRoad } from "./move";
import { makeGateway, phases } from "./phases";

const MODEL_REF = "anthropic/claude-haiku-4-5";
const outDir = process.argv[2] ?? ".";
const only = (process.argv[3] ?? "").split(",").filter(Boolean);
/** A phase runs where the run names it; with no phase named, every road of both harnesses runs and the Pi-only extras do not. */
const runs = (phase: string): boolean =>
    only.includes(phase) || (only.length === 0 && !["review", "move", "reach", "fold", "ownrevise", "notes", "samename"].includes(phase));
mkdirSync(outDir, { recursive: true });
const RECORDS = join(outDir, "records.jsonl");
const record = (entry: Record<string, unknown>): void =>
    appendFileSync(RECORDS, `${JSON.stringify({ at: new Date().toISOString(), harness: "pi", ...entry })}\n`);

const root = realpathSync(mkdtempSync(join(tmpdir(), "h271p-")));
const dataDir = join(root, "data");
const workdir = join(root, "work");
mkdirSync(dataDir, { recursive: true });
mkdirSync(workdir, { recursive: true });
spawnSync("git", ["init", "-q", workdir]);

interface Person {
    key: string;
    principal: string | undefined;
    env: PiIsolatedEnv;
    mock: MockProvider;
    baseURL: string;
    script: Script;
    rpc?: PiRpcClient;
    session?: string;
}

async function person(key: string, principal: string | undefined): Promise<Person> {
    const env = createPiIsolatedEnv();
    env.workdir = workdir;
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    mock.setDefault({ text: "Noted.", usage: USAGE });
    const script = newScript();
    install(mock, script);
    record({ kind: "person", key, principal: principal ?? null });
    return { key, principal, env, mock, baseURL, script };
}

const fixture = await buildDirectHostFixture();
const stack = await HermeticHostStack.start({
    dataDir,
    fixtureBin: fixture,
    startTimeoutMs: 120_000,
    daemonConfig: {
        history_summarizer: { module_model: MODEL_REF },
        memory: { auto_capture: true },
        // The review of sessions is off unless the run asks for it; the fixture's own model answers it.
        ...(process.env.H271_REVIEW === "1"
            ? { memory_reviewer: { enabled: true, model: "fixture/deterministic" } }
            : {}),
    },
});
const commit = spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout.trim();
record({ kind: "start", commit, fixture, dataDir, workdir });

async function close(p: Person): Promise<void> {
    await p.rpc?.shutdown().catch(() => undefined);
    p.rpc = undefined;
}

/** Begins a new Pi session of the person in the shared project. */
async function open(p: Person): Promise<string> {
    await close(p);
    const rpc = new PiRpcClient({
        env: p.env,
        mockProviderURL: p.baseURL,
        eidnaraConfig: {
            host: { connection_file: stack.connectionFile },
            history_summarizer: { model: MODEL_REF },
            memory: MEMORY_CONFIG,
            ...(p.principal === undefined ? {} : { principal: p.principal }),
            // The person's own file turns the review of sessions on, which turns source capture on with it.
            ...(process.env.H271_REVIEW === "1"
                ? { memory_reviewer: { enabled: true, model: "fixture/deterministic" } }
                : {}),
        },
    });
    await rpc.start();
    const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state");
    if (typeof data?.sessionId !== "string") throw new Error(`Pi began no session\n${rpc.getStderr().slice(-2000)}`);
    p.rpc = rpc;
    p.session = data.sessionId;
    record({ kind: "session", person: p.key, session: p.session });
    return p.session;
}

async function prompt(p: Person, text: string): Promise<void> {
    const rpc = p.rpc as PiRpcClient;
    const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs: 180_000, label: "agent_end" });
    const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 180_000 });
    if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
    await end;
}

/** The rows of the capture queue that still wait, for any session. */
function waiting(): number {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        return (
            db
                .query<{ n: number }, []>(
                    "SELECT count(*) AS n FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL",
                )
                .get()?.n ?? 0
        );
    } finally {
        db.close();
    }
}

/** Waits until the person's typed messages are read; a further turn brings a drain that an earlier one left. */
async function drain(p: Person, label: string): Promise<void> {
    for (let turn = 0; ; turn += 1) {
        await Bun.sleep(2_500);
        const open = waiting();
        if (open === 0) break;
        if (turn === 10) {
            record({ kind: "note", text: `${open} capture rows still wait behind ${turn} further turns (${label})` });
            break;
        }
        await prompt(p, "Thanks.");
    }
    record({ kind: "rows", label, rows: storeRows(dataDir) });
}

let calls = 0;
/** Has the person's model call one tool once, and returns what the harness sent back as its result. */
async function tool(p: Person, label: string, name: string, input: Record<string, unknown>): Promise<string> {
    calls += 1;
    const id = `toolu_h271_${p.key}_${calls}`;
    p.script.pending = { tool: name, input, id };
    await prompt(p, "Please do the next step.");
    const asked = p.script.pending === undefined;
    p.script.pending = undefined;
    const text = asked ? (toolResult(p.mock.requests(), id) ?? "(no result)") : "(the tool was not published)";
    record({ kind: "tool", person: p.key, label, name, input, tokens: tokensIn(text), hits: noteHitsIn(text), text });
    return text;
}

/** The first request of a new session of the person: its block, and the tokens it holds outside the block. */
async function block(p: Person, label: string): Promise<string> {
    await open(p);
    const probe = `What is left to do here? (probe ${p.key} ${label})`;
    await prompt(p, probe);
    const asked = p.mock
        .requests()
        .filter((request) => capturePrompt(request.body) === undefined && Array.isArray(request.body.tools))
        .filter((request) => flatten(request.body.messages).includes(probe))
        .at(-1);
    const text = memoryBlock(asked?.body);
    const outside = noteHitsIn(flatten(asked?.body).replace(text, ""));
    record({ kind: "block", person: p.key, label, found: asked !== undefined, tokens: tokensIn(text), hits: noteHitsIn(text), outside, text });
    return text;
}

/** What the documented list command shows the person. */
async function list(p: Person, label: string, arg: string): Promise<string> {
    const rpc = p.rpc as PiRpcClient;
    const shown = rpc
        .waitForEvent((event) => event.type === "extension_ui_request" && flatten(event).includes("Eidnara Memory"), {
            timeoutMs: 20_000,
            label: "the list",
        })
        .then((event) => flatten(event))
        .catch(() => "(no answer)");
    await rpc.sendCommand("prompt", { message: `/eidnara-memory-mark list ${arg}`.trim() }, { timeoutMs: 60_000 });
    const text = await shown;
    record({ kind: "list", person: p.key, label, arg, tokens: tokensIn(text), hits: noteHitsIn(text), text });
    return text;
}


/** Every request the person's provider was sent so far that holds a token, by the kind of request. */
function providerLedger(p: Person, label: string): void {
    const seen = new Map<string, Set<string>>();
    for (const request of p.mock.requests()) {
        const text = flatten(request.body);
        const tokens = noteHitsIn(text);
        if (tokens.length === 0) continue;
        const system = flatten(request.body.system).slice(0, 60).replace(/\s+/g, " ");
        const kind = capturePrompt(request.body) !== undefined ? "capture extraction" : `other: ${system}`;
        const set = seen.get(kind) ?? new Set<string>();
        for (const token of tokens) set.add(token);
        seen.set(kind, set);
    }
    record({
        kind: "provider",
        person: p.key,
        label,
        requests: p.mock.requests().length,
        byKind: Object.fromEntries([...seen].map(([kind, set]) => [kind, [...set].sort()])),
        offered: p.script.offered,
    });
}

const HOST_BIN = join(import.meta.dir, "../../../target/debug/eidnara-host");

const A0 = await person("A0", undefined);
// With `H271_NONAME=1` the first person types her ten sentences under no name, as the default configuration has it.
const A = await person("A", process.env.H271_NONAME === "1" ? undefined : "ana");
const B = await person("B", "ben");
const twin = await person("T", "ana");
const people = [A0, A, B, twin];

try {
    await awaitStore(stack, workdir);
    await phases<Person>({
        A0,
        A,
        B,
        twin,
        open,
        end: close,
        prompt,
        drain,
        tool,
        block,
        list,
        ledger: providerLedger,
        gateway: makeGateway({ hostBin: HOST_BIN, dataDir, home: root, workdir, record }),
        record,
        rows: () => storeRows(dataDir),
        runs,
        review: () => stack.reviewDrain(300_000),
        move: () => moveToSecondRoot({ hostBin: HOST_BIN, fixture, dataDir, home: root, workdir, record }),
        reach: () => reachRoad({ hostBin: HOST_BIN, dataDir, home: root, workdir, record }),
    });
} catch (error) {
    record({ kind: "FAILED", error: error instanceof Error ? (error.stack ?? error.message) : String(error), hostLog: stack.hostLog().slice(-3000), stderr: people.map((p) => p.rpc?.getStderr().slice(-1500)) });
} finally {
    writeFileSync(join(outDir, "host.log"), stack.hostLog());
    for (const p of people) {
        await close(p);
        writeFileSync(join(outDir, `requests-${p.key}.json`), JSON.stringify(p.mock.requests().map((request) => request.body)));
        await p.mock.stop();
    }
    if (process.env.H271_KEEP !== "1") await stack.stop().catch((error) => console.error("the daemon did not stop:", error));
}
console.log(`pi run written to ${outDir}; data root ${dataDir}`);
process.exit(0);
