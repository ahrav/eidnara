/**
 * Outside seat h271: two named people on one project and one data root in OpenCode, and the roads from the first
 * person's ten preferences to what the second person's session is given.
 *
 *   TMPDIR=<scratch> bun outside-h271/opencode.ts <out-dir> [phases]
 */

import { Database } from "bun:sqlite";
import { spawn, spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    MOCK_MODEL_ID,
    openCodeChildEnv,
    type SpawnedOpencode,
    spawnOpencode,
    stopChild,
} from "../src/opencode-runner/spawn";
import { ballastProse } from "../src/ballast";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    capturePrompt,
    flatten,
    noteHitsIn,
    PREFS,
    install,
    MEMORY_CONFIG,
    memoryBlock,
    newScript,
    type Script,
    storedSummaries,
    storeRows,
    tokensIn,
    toolResult,
    USAGE,
} from "./lib";
import { makeGateway, phases } from "./phases";

const MODEL_REF = `mock-anthropic/${MOCK_MODEL_ID}`;
const outDir = process.argv[2] ?? ".";
const only = (process.argv[3] ?? "").split(",").filter(Boolean);
/** A phase runs where the run names it; with no phase named, every road of both harnesses runs and the Pi-only extras do not. */
const runs = (phase: string): boolean =>
    only.includes(phase) || (only.length === 0 && !["review", "move", "reach", "fold", "ownrevise", "notes", "samename"].includes(phase));
mkdirSync(outDir, { recursive: true });
const RECORDS = join(outDir, "records.jsonl");
const record = (entry: Record<string, unknown>): void =>
    appendFileSync(RECORDS, `${JSON.stringify({ at: new Date().toISOString(), harness: "opencode", ...entry })}\n`);

const root = realpathSync(mkdtempSync(join(tmpdir(), "h271o-")));
const dataDir = join(root, "data");
const workdir = join(root, "work");
mkdirSync(dataDir, { recursive: true });
mkdirSync(workdir, { recursive: true });
spawnSync("git", ["init", "-q", workdir]);

interface Client {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
    };
}

interface Person {
    key: string;
    principal: string | undefined;
    env: IsolatedEnv;
    mock: MockProvider;
    baseURL: string;
    script: Script;
    /** Whether the person's summarizer is the fixture's own model under a small window, so that a fold runs. */
    folds?: boolean;
    oc?: SpawnedOpencode;
    client?: Client;
    session?: string;
    logPath: string;
}

async function person(key: string, principal: string | undefined): Promise<Person> {
    const env = createIsolatedEnv();
    env.workdir = workdir;
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    mock.setDefault({ text: "Noted.", usage: USAGE });
    const script = newScript();
    install(mock, script);
    record({ kind: "person", key, principal: principal ?? null });
    return { key, principal, env, mock, baseURL, script, logPath: join(outDir, `eidnara-${key}.log`) };
}

const fixture = await buildDirectHostFixture();
const stack = await HermeticHostStack.start({
    dataDir,
    fixtureBin: fixture,
    startTimeoutMs: 120_000,
    daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory: { auto_capture: true } },
});
const commit = spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout.trim();
record({ kind: "start", commit, fixture, dataDir, workdir });

async function stop(p: Person): Promise<void> {
    await p.oc?.kill().catch(() => undefined);
    p.oc = undefined;
    p.client = undefined;
}

/** Begins a new OpenCode session of the person in the shared project, on the person's own server. */
async function open(p: Person): Promise<string> {
    if (!p.oc) {
        p.oc = await spawnOpencode({
            mockProviderURL: p.baseURL,
            existingEnv: p.env,
            userHostConnectionFile: stack.connectionFile,
            mockApiKey: p.mock.inboundKey,
            ...(p.folds ? { modelContextLimit: 30_000 } : {}),
            eidnaraConfig: {
                history_summarizer: { model: p.folds ? "fixture/deterministic" : MODEL_REF },
                ...(p.folds ? { execute_threshold_percentage: 25, protected_tags: 1 } : {}),
                memory: MEMORY_CONFIG,
                ...(p.principal === undefined ? {} : { principal: p.principal }),
            },
            extraEnv: { EIDNARA_LOG_PATH: p.logPath },
        });
        const { createOpencodeClient } = await import("@opencode-ai/sdk");
        p.client = createOpencodeClient({ baseUrl: p.oc.url }) as unknown as Client;
    }
    const { data } = await (p.client as Client).session.create({ query: { directory: workdir } });
    if (!data) throw new Error(`OpenCode began no session\n${p.oc.stderr().slice(-2000)}`);
    p.session = data.id;
    record({ kind: "session", person: p.key, session: p.session });
    return p.session;
}

async function prompt(p: Person, text: string): Promise<void> {
    const { error } = await (p.client as Client).session.prompt({
        path: { id: p.session },
        body: { model: { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }, parts: [{ type: "text", text }] },
    });
    if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${p.oc?.stderr().slice(-2000)}`);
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
    // OpenCode offers a typed message once its session is idle, so a drain behind typed messages waits for an offer.
    const expectOffered = label === "tool" ? 0 : 1;
    const before = p.script.offered.length;
    for (let turn = 0; ; turn += 1) {
        await Bun.sleep(3_000);
        const open = waiting();
        if (open === 0 && p.script.offered.length - before >= expectOffered) break;
        if (turn === 12) {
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

/** The first request of a new session of the person: its block, and the sentences it holds outside the block. */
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

/** What the documented list command prints for the person: one `opencode run --command` under the person's own files. */
async function list(p: Person, label: string, arg: string): Promise<string> {
    const child = spawn("opencode", ["run", "--command", "eidnara-memory-mark", "--", "list", ...(arg ? [arg] : [])], {
        cwd: workdir,
        env: openCodeChildEnv(p.env, { fixtureKey: true, extraEnv: { EIDNARA_LOG_PATH: p.logPath, PWD: workdir } }),
        stdio: ["ignore", "pipe", "pipe"],
    });
    let output = "";
    child.stdout.on("data", (chunk) => {
        output += String(chunk);
    });
    child.stderr.on("data", (chunk) => {
        output += String(chunk);
    });
    const exited = new Promise<void>((resolve) => {
        child.once("exit", () => resolve());
        child.once("error", () => resolve());
    });
    await Promise.race([exited, Bun.sleep(60_000)]);
    await stopChild(child);
    await Bun.sleep(100);
    child.stdout.destroy();
    child.stderr.destroy();
    const text = Bun.stripANSI(output);
    record({ kind: "list", person: p.key, label, arg, tokens: tokensIn(text), hits: noteHitsIn(text), text });
    return text;
}


/** Every request the person's provider was sent so far that holds one of the sentences, by the kind of request. */
function providerLedger(p: Person, label: string): void {
    const seen = new Map<string, Set<string>>();
    for (const request of p.mock.requests()) {
        const hits = noteHitsIn(flatten(request.body));
        if (hits.length === 0) continue;
        const system = flatten(request.body.system).slice(0, 60).replace(/\s+/g, " ");
        const kind = capturePrompt(request.body) !== undefined ? "capture extraction" : `other: ${system}`;
        const set = seen.get(kind) ?? new Set<string>();
        for (const token of hits) set.add(token);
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

/**
 * A session of the first person under a window of 30,000 tokens, whose summarizer is the fixture's own and answers
 * with the text it was shown: she types her ten preferences, the window fills, a fold runs, and the next request
 * shows what the history holds of them.
 */
async function fold(): Promise<void> {
    const F = await person("F", "ana");
    F.folds = true;
    people.push(F);
    await stack.backendSuccess();
    await stack.scriptCases(Array.from({ length: 8 }, () => "echo"));
    await open(F);
    for (const pref of PREFS) await prompt(F, pref.text);
    const usage = (input: number, cache: number) => ({ input_tokens: input, output_tokens: 20, cache_creation_input_tokens: cache });
    for (let turn = 1; turn <= 10; turn += 1) {
        F.mock.setDefault({ text: `fold turn ${turn}`, usage: usage(3_000 * turn, 1_000) });
        await prompt(F, `fold turn ${turn}: ${ballastProse(2_000)}`);
    }
    F.mock.setDefault({ text: "fold trigger", usage: usage(27_000, 2_000) });
    await prompt(F, `fold trigger: ${ballastProse(2_000)}`);
    F.mock.setDefault({ text: "fold follow-up", usage: usage(500, 0) });
    await prompt(F, "a follow-up that starts the summarizer's run");
    let counters: unknown;
    for (const deadline = Date.now() + 120_000; Date.now() < deadline; await Bun.sleep(250)) {
        counters = await stack.backendCounters();
        if ((counters as { completed: number }).completed >= 1) break;
    }
    const probe = "What is left to do here? (probe F after-fold)";
    await prompt(F, probe);
    await prompt(F, `${probe} again`);
    const asked = F.mock
        .requests()
        .filter((request) => Array.isArray(request.body.tools) && flatten(request.body.messages).includes(`${probe} again`))
        .at(-1);
    const text = flatten(asked?.body.messages);
    const start = text.indexOf("<session-history>");
    const end = text.lastIndexOf("</session-history>");
    const history = start < 0 || end < 0 ? "" : text.slice(start, end);
    record({
        kind: "fold",
        counters,
        historyBytes: history.length,
        inHistory: noteHitsIn(history),
        inRequest: noteHitsIn(text),
        history: history.slice(0, 6000),
        stored: storedSummaries(dataDir),
    });
}

const A0 = await person("A0", undefined);
// With `H271_NONAME=1` the first person types her ten sentences under no name, as the default configuration has it.
const A = await person("A", process.env.H271_NONAME === "1" ? undefined : "ana");
const B = await person("B", "ben");
const people = [A0, A, B];

try {
    await awaitStore(stack, workdir);
    await phases<Person>({
        A0,
        A,
        B,
        open,
        end: stop,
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
        fold,
    });
} catch (error) {
    record({ kind: "FAILED", error: error instanceof Error ? (error.stack ?? error.message) : String(error), hostLog: stack.hostLog().slice(-3000), stderr: people.map((p) => p.oc?.stderr().slice(-1500)) });
} finally {
    writeFileSync(join(outDir, "host.log"), stack.hostLog());
    for (const p of people) {
        writeFileSync(join(outDir, `requests-${p.key}.json`), JSON.stringify(p.mock.requests().map((request) => request.body)));
        await stop(p);
        await p.mock.stop();
    }
    if (process.env.H271_KEEP !== "1") await stack.stop().catch((error) => console.error("the daemon did not stop:", error));
}
console.log(`opencode run written to ${outDir}; data root ${dataDir}`);
process.exit(0);
