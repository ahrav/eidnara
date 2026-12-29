#!/usr/bin/env bun
/**
 * Seat h282 (explore, fields): the product's stored times under a wall clock that moves.
 *
 * Real Pi and OpenCode sessions with the built plugins, the daemon's fixture build and the repository's scripted
 * Bedrock peer, as `standing-rules-pi` and `standing-rules-opencode` start them. Each child process (the daemon, Pi,
 * OpenCode) preloads `libh282clock.so` and reads its wall clock from a file of its own, which this driver steps; the
 * monotonic clocks pass through, and the host's clock is never set. The driver itself and the peer read the host's clock.
 *
 *     cc -shared -fPIC -O2 -o <dir>/libh282clock.so scripts/h282/h282clock.c -ldl -lpthread
 *     bun scripts/h282-clock-walk.ts --case <name> --out <dir>/<name> --lib <dir>/libh282clock.so
 *     bun scripts/h282/digest.ts <dir>/<name>
 *
 * The plugins' bundles and the daemon's fixture are of one wire document, or Pi answers `incompatible_daemon`:
 * `bun run --cwd ../opencode-plugin build && bun run --cwd ../pi-plugin build` ahead of the first case.
 *
 * `<dir>/obs.jsonl` gets one record for each observation: the capture status, the rows of the capture queue, what
 * memory holds, the daemon's log since the observation before, and what Pi showed. Run from `packages/e2e-tests`.
 */

import { Database } from "bun:sqlite";
import { spawn } from "node:child_process";
import {
    appendFileSync,
    closeSync,
    existsSync,
    mkdirSync,
    openSync,
    rmSync,
    writeFileSync,
    writeSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import type { Caller, ConverseRequest } from "../src/bedrock-peer/answers";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { childEnv, createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor } from "../src/standing-rules";

const { values: args } = parseArgs({
    options: { case: { type: "string" }, out: { type: "string" }, lib: { type: "string" } },
});
if (!args.case || !args.out || !args.lib) throw new Error("--case, --out and --lib are needed");
const OUT = resolve(args.out);
const LIB = resolve(args.lib);
mkdirSync(OUT, { recursive: true });

export const MIN = 60_000;
export const HOUR = 60 * MIN;
export const DAY = 24 * HOUR;

/** One child's wall clock: the host's and `ms`, written in place so that a mapped reader never sees a short file. */
export class Clock {
    ms = 0;
    private readonly fd: number;
    constructor(
        readonly name: string,
        readonly file: string,
    ) {
        writeFileSync(file, "0".padEnd(23, " ").concat("\n"));
        this.fd = openSync(file, "r+");
    }
    set(ms: number): void {
        this.ms = ms;
        writeSync(this.fd, String(ms).padEnd(23, " ").concat("\n"), 0);
    }
    add(ms: number): void {
        this.set(this.ms + ms);
    }
    env(tz?: string): Record<string, string> {
        return { LD_PRELOAD: LIB, H282_CLOCK_FILE: this.file, ...(tz ? { TZ: tz } : {}) };
    }
    close(): void {
        closeSync(this.fd);
    }
}

export const clocks = {
    daemon: new Clock("daemon", join(OUT, "clock-daemon")),
    pi: new Clock("pi", join(OUT, "clock-pi")),
    oc: new Clock("oc", join(OUT, "clock-oc")),
};
/** Steps every child's clock by `ms`: what a sleep, a time server or `date -s` does to a machine. */
export const stepAll = (ms: number): void => {
    for (const clock of Object.values(clocks)) clock.add(ms);
};

const obsPath = join(OUT, "obs.jsonl");
export const note = (record: Record<string, unknown>): void => {
    appendFileSync(
        obsPath,
        `${JSON.stringify({ host_at: new Date().toISOString(), ...record })}\n`,
    );
};
export const say = (text: string): void => {
    console.log(`[${new Date().toISOString().slice(11, 19)}] ${text}`);
};

/** What the scripted extractor quotes, and the made-up word that follows each text through the store. */
export const TEXTS = {
    a1: "Name every temporary file with the prefix zq17.",
    a2: "Write every changelog entry in the past tense, marked wq22.",
    b1: "Keep every migration script under the folder db/steps-ob31.",
    w1: "Run the linter with the flag --strict-wm41 before each commit.",
    w2: "Tag each release with the suffix -rc-wm42 first.",
    w3: "Store every fixture under the folder fx-wm43.",
    c1: "Name every temporary file with the prefix kv88.",
    d1: "Sort the imports of each module by name, rule dn51.",
    d2: "Keep each log line under 120 characters, rule dn52.",
    d3: "Give each test a name that states its outcome, rule dn53.",
} as const;
/** `c1` corrects `a1`: the extractor names the stored memory that holds this word as the one it replaces. */
const CORRECTS: Record<string, string> = { [TEXTS.c1]: "zq17" };

interface PromptMemory extends Record<string, unknown> {
    id?: string;
    can_replace?: boolean;
}
/** The extractor's answer to one capture prompt: each typed sentence of `TEXTS` as the user's rule. */
function extraction(prompt: string): string {
    let parsed: {
        messages?: { id: string; role: string; text: string }[];
        existing_memories?: PromptMemory[];
    } = {};
    try {
        parsed = JSON.parse(prompt.slice(prompt.indexOf("{")));
    } catch {
        parsed = {};
    }
    const existing = parsed.existing_memories ?? [];
    const decisions = (parsed.messages ?? []).map((source) => ({
        message_id: source.id,
        memories: Object.values(TEXTS)
            .filter((quote) => source.role === "user" && source.text.includes(quote))
            .map((quote) => {
                const word = CORRECTS[quote];
                const target =
                    word === undefined
                        ? undefined
                        : existing.find(
                              (memory) =>
                                  JSON.stringify(memory).includes(word) &&
                                  memory.can_replace !== false,
                          );
                return {
                    category: "PROJECT_RULES",
                    content: quote,
                    quote,
                    speaker: "user",
                    ...(target?.id ? { replaces: target.id } : {}),
                };
            }),
    }));
    return JSON.stringify({ version: 1, decisions });
}

export interface World {
    product: BedrockProduct;
    host: HermeticHostStack;
    dataDir: string;
    piEnv: PiIsolatedEnv;
    ocEnv: IsolatedEnv;
    pi: PiRpcClient | undefined;
    piSession: { id: string; file: string | undefined } | undefined;
    piShown: string[];
    oc: SpawnedOpencode | undefined;
    ocSession: string | undefined;
    logAt: number;
    prompts: number;
}

/** While it is shut, the provider gives the extractor no answer: the request is kept back until the gate opens. */
export const gate = {
    isShut: false,
    waiting: [] as (() => void)[],
    shut(): void {
        this.isShut = true;
    },
    open(): void {
        this.isShut = false;
        for (const release of this.waiting.splice(0)) release();
    },
};

/** Runs `start`, which spawns the daemon from this process's environment, with the daemon's clock in it. */
async function underDaemonClock<T>(tz: string | undefined, start: () => Promise<T>): Promise<T> {
    const saved = { ...process.env };
    Object.assign(process.env, clocks.daemon.env(tz));
    try {
        return await start();
    } finally {
        for (const key of ["LD_PRELOAD", "H282_CLOCK_FILE", "TZ"]) {
            if (saved[key] === undefined) delete process.env[key];
            else process.env[key] = saved[key];
        }
    }
}

/** Ends the daemon and starts it anew on the same data root, under its clock as it reads now. */
export async function restartDaemon(world: World): Promise<void> {
    await underDaemonClock(undefined, () => world.host.restartHost());
    world.logAt = 0;
    note({ act: "daemon-restarted", daemon_clock_ms: clocks.daemon.ms });
}

export async function startWorld(tz?: string): Promise<World> {
    const product = await startBedrockProduct();
    product.peers.live.holds = (captured: CapturedBedrockRequest) =>
        captured.caller === "memory_capture" && gate.isShut
            ? new Promise<void>((release) => gate.waiting.push(release))
            : undefined;
    product.peers.live.says = (caller: Caller, request: ConverseRequest) => {
        if (caller !== "memory_capture") return undefined;
        appendFileSync(join(OUT, "capture-prompts.jsonl"), `${JSON.stringify(request.lastUser)}\n`);
        return extraction(request.lastUser);
    };
    // One project and one data root for both harnesses: the daemon stands on OpenCode's data directory, as
    // `standing-rules-opencode` has it, and Pi works in OpenCode's working directory, as `pair-memory` has it.
    const ocEnv = createIsolatedEnv();
    const dataDir = ocEnv.dataDir;
    const fixture = await buildDirectHostFixture();
    const host = await underDaemonClock(tz, () => product.startHost(dataDir, fixture));
    return {
        product,
        host,
        dataDir,
        piEnv: { ...createPiIsolatedEnv(), workdir: ocEnv.workdir },
        ocEnv,
        pi: undefined,
        piSession: undefined,
        piShown: [],
        oc: undefined,
        ocSession: undefined,
        logAt: 0,
        prompts: 0,
    };
}

const eidnaraConfig = (hasChain: boolean, host: HermeticHostStack): Record<string, unknown> => ({
    host: { connection_file: host.connectionFile },
    execute_threshold_percentage: 25,
    ...(hasChain ? { history_summarizer: { model: MODEL_REF } } : {}),
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
});

/** Starts Pi over the project: a new session, the session of `file`, or a fork of it. One Pi process a session. */
export async function openPi(
    world: World,
    options: { chain?: boolean; file?: string; fork?: boolean; tz?: string } = {},
): Promise<string> {
    await world.pi?.shutdown();
    const { live, sentinel } = world.product.peers;
    const rpc = new PiRpcClient({
        mockProviderURL: sentinel.http1Url,
        env: world.piEnv,
        extraEnv: { PWD: world.piEnv.workdir, ...clocks.pi.env(options.tz) },
        modelContextLimit: 30_000,
        bedrock: {
            baseUrl: live.h2Url,
            model: MODEL,
            env: AWS_ENV,
            anthropicSentinelUrl: sentinel.http1Url,
        },
        eidnaraConfig: eidnaraConfig(options.chain ?? true, world.host),
        ...(options.file ? { sessionFile: options.file } : {}),
        ...(options.fork ? { isFork: true } : {}),
    });
    rpc.onEvent((event) => {
        if (event.type !== "extension_ui_request") return;
        if (event.method === "setStatus" && event.statusText === undefined) return;
        world.piShown.push(JSON.stringify(event).slice(0, 900));
    });
    await rpc.start();
    world.pi = rpc;
    const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>(
        "get_state",
    );
    if (typeof data?.sessionId !== "string")
        throw new Error(`Pi began no session\n${rpc.getStderr().slice(-2000)}`);
    world.piSession = { id: data.sessionId, file: data.sessionFile };
    note({ act: "open-pi", session: world.piSession, options });
    return data.sessionId;
}

/** Types `text` into the open Pi session and waits for the turn's end. */
export async function sayPi(world: World, text: string): Promise<void> {
    const rpc = world.pi;
    if (!rpc) throw new Error("no Pi session is open");
    const timeoutMs = 180_000;
    const end = rpc.waitForEvent((event) => event.type === "agent_end", {
        timeoutMs,
        label: "agent_end",
    });
    end.catch(() => undefined);
    const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs });
    if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
    await end;
    world.prompts += 1;
    note({ act: "say-pi", text, pi_clock_ms: clocks.pi.ms });
}

interface OpencodeClient {
    session: {
        command(args: unknown): Promise<{ error?: unknown; response?: { status?: number } }>;
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
    };
}
let opencodeClient: OpencodeClient | undefined;

/** Starts OpenCode's server over the project where none runs, and begins a session. */
export async function openOc(
    world: World,
    options: { chain?: boolean; tz?: string } = {},
): Promise<string> {
    const { live, sentinel } = world.product.peers;
    if (!world.oc) {
        world.oc = await spawnOpencode({
            mockProviderURL: sentinel.http1Url,
            existingEnv: world.ocEnv,
            userHostConnectionFile: world.host.connectionFile,
            modelContextLimit: 30_000,
            bedrock: {
                baseURL: live.http1Url,
                region: CREDENTIALS.region,
                model: MODEL,
                anthropicSentinelURL: sentinel.http1Url,
            },
            eidnaraConfig: {
                execute_threshold_percentage: 25,
                protected_tags: 1,
                ...((options.chain ?? true) ? { history_summarizer: { model: MODEL_REF } } : {}),
                memory: { auto_capture: true, auto_search: { enabled: false } },
            },
            extraEnv: { ...AWS_ENV, ...clocks.oc.env(options.tz) },
        });
        const { createOpencodeClient } = await import("@opencode-ai/sdk");
        opencodeClient = createOpencodeClient({
            baseUrl: world.oc.url,
        }) as unknown as OpencodeClient;
    }
    const { data } = await (opencodeClient as OpencodeClient).session.create({
        query: { directory: world.ocEnv.workdir },
        signal: AbortSignal.timeout(180_000),
    });
    if (!data) throw new Error(`OpenCode began no session\n${world.oc.stderr().slice(-2000)}`);
    world.ocSession = data.id;
    note({ act: "open-oc", session: data.id, options });
    return data.id;
}

export async function sayOc(world: World, text: string): Promise<void> {
    const { error } = await (opencodeClient as OpencodeClient).session.prompt({
        path: { id: world.ocSession },
        signal: AbortSignal.timeout(180_000),
        body: {
            model: { providerID: "amazon-bedrock", modelID: MODEL },
            parts: [{ type: "text", text }],
        },
    });
    if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}`);
    world.prompts += 1;
    note({ act: "say-oc", text, oc_clock_ms: clocks.oc.ms });
}

/** One `pi -p` of a command of the plugin in the project, under Pi's clock: what it writes on standard error. */
export async function piCommand(world: World, command: string): Promise<string> {
    if (PI_CLI === null) throw new Error("Pi is not installed");
    const bedrock = { model: MODEL, env: AWS_ENV };
    const child = spawn(
        "node",
        [
            PI_CLI,
            "--no-extensions",
            "--extension",
            world.piEnv.pluginDir,
            "--no-skills",
            "--no-prompt-templates",
            "--no-themes",
            "--model",
            `amazon-bedrock/${MODEL}`,
            "-p",
            command,
        ],
        {
            cwd: world.piEnv.workdir,
            env: childEnv(world.piEnv, {
                bedrock,
                extraEnv: { PWD: world.piEnv.workdir, ...clocks.pi.env() },
            }),
            stdio: ["ignore", "pipe", "pipe"],
        },
    );
    let out = "";
    child.stdout.on("data", (chunk) => {
        out += String(chunk);
    });
    child.stderr.on("data", (chunk) => {
        out += String(chunk);
    });
    const closed = new Promise<void>((done) => child.once("close", () => done()));
    const ended = await Promise.race([
        closed.then(() => true),
        Bun.sleep(60_000).then(() => false),
    ]);
    if (!ended) child.kill("SIGKILL");
    await closed;
    return `[exit ${child.exitCode}${ended ? "" : ", killed after 60 s"}]\n${out}`;
}

function queueRows(dataDir: string): Record<string, unknown>[] {
    const store = join(dataDir, "eidnara", "context", "store.db");
    if (!existsSync(store)) return [];
    const db = new Database(store, { readonly: true });
    try {
        const rows = db
            .query("SELECT rowid AS row, * FROM memory_capture_jobs ORDER BY rowid")
            .all() as Record<string, unknown>[];
        return rows.map((row) =>
            Object.fromEntries(
                Object.entries(row).map(([key, value]) =>
                    typeof value === "string" && value.length > 96
                        ? [key, `${value.slice(0, 72)}… (${value.length} chars)`]
                        : [key, value],
                ),
            ),
        );
    } catch (error) {
        return [{ error: String(error) }];
    } finally {
        db.close();
    }
}

/** What memory holds of the project: each row's text with its visibility, in the order `kernel.read` serves. */
async function stored(world: World, session: string): Promise<unknown> {
    const identity = { project_root: world.piEnv.workdir, harness: "pi", session };
    try {
        const read = await world.host.contextRequest(identity, {
            method: "kernel.read",
            session_id: session,
            project_root: identity.project_root,
            surface: "explicit_search",
            gated: false,
        });
        const rows = (read.rows ?? []) as {
            object?: { domain_id?: unknown; object_id?: unknown };
            visibility?: unknown;
            created_commit_seq?: unknown;
            decision?: { payload?: { summary?: unknown } } | null;
        }[];
        if (!Array.isArray(read.rows)) return { state: read.state ?? read };
        return rows
            .filter(({ object }) => object?.domain_id === "memory")
            .map(({ visibility, decision, created_commit_seq }) => ({
                text: decision?.payload?.summary,
                visibility,
                seq: created_commit_seq,
            }));
    } catch (error) {
        return { error: String(error) };
    }
}

/** One observation of every surface, written to `obs.jsonl` under `label`. */
export async function observe(world: World, label: string): Promise<Record<string, unknown>> {
    const session = world.piSession?.id ?? world.ocSession ?? "none";
    const identity = { project_root: world.piEnv.workdir, harness: "pi", session };
    const status = await world.host
        .contextRequest(identity, { method: "memory.capture.status", session_id: session })
        .catch((error) => ({ error: String(error) }));
    const log = world.host.hostLog();
    const record = {
        label,
        clocks_ms: { daemon: clocks.daemon.ms, pi: clocks.pi.ms, oc: clocks.oc.ms },
        status,
        queue: queueRows(world.dataDir),
        stored: await stored(world, session),
        daemon_log: log
            .slice(world.logAt)
            .split("\n")
            .filter((line) => line.length > 0 && !line.includes("eidnara-pass-timing"))
            .slice(-40),
        pi_shown: world.piShown.splice(0),
        peer_callers: world.product.peers.live.requests.reduce<Record<string, number>>(
            (count, { caller }) => {
                count[String(caller)] = (count[String(caller)] ?? 0) + 1;
                return count;
            },
            {},
        ),
    };
    world.logAt = log.length;
    note(record);
    say(`observed ${label}: status ${JSON.stringify(status).slice(0, 300)}`);
    return record;
}

const WORDS = /zq17|wq22|ob31|wm4[123]|kv88|dn5[123]/;

/** The `<project-memory>` block of the first request of a new session, by the lines that hold a made-up word. */
export async function block(world: World, label: string, via: "pi" | "oc"): Promise<string[]> {
    const ask = `What is left to do here? (${label}, ${world.prompts})`;
    const { live, sentinel } = world.product.peers;
    if (via === "oc") {
        await openOc(world);
        await sayOc(world, ask);
    } else {
        const rpc = new PiRpcClient({
            mockProviderURL: sentinel.http1Url,
            env: world.piEnv,
            extraEnv: { PWD: world.piEnv.workdir, ...clocks.pi.env() },
            modelContextLimit: 30_000,
            bedrock: {
                baseUrl: live.h2Url,
                model: MODEL,
                env: AWS_ENV,
                anthropicSentinelUrl: sentinel.http1Url,
            },
            keepsConfigs: true,
        });
        await rpc.start();
        try {
            const end = rpc.waitForEvent((event) => event.type === "agent_end", {
                timeoutMs: 180_000,
                label: "end",
            });
            end.catch(() => undefined);
            await rpc.sendCommand("prompt", { message: ask }, { timeoutMs: 180_000 });
            await end;
        } finally {
            await rpc.shutdown();
        }
        world.prompts += 1;
    }
    const request: CapturedBedrockRequest | undefined = requestsFor(live, ask).at(-1);
    const text = request ? memoryBlock(request) : "";
    const lines = text.split("\n").filter((line) => WORDS.test(line));
    note({
        act: "block",
        label,
        via,
        got_request: request !== undefined,
        block_chars: text.length,
        lines,
    });
    say(`block ${label} via ${via}: ${lines.length} lines of ${text.length} chars`);
    return lines;
}

/** Waits until the capture queue of the open session's project holds nothing pending, or `ms` are over. */
export async function settle(world: World, ms = 120_000): Promise<boolean> {
    const until = Date.now() + ms;
    const session = world.piSession?.id ?? world.ocSession ?? "none";
    const identity = { project_root: world.piEnv.workdir, harness: "pi", session };
    while (Date.now() < until) {
        const status = await world.host
            .contextRequest(identity, { method: "memory.capture.status", session_id: session })
            .catch(() => ({ pending: -1 }));
        if (Number(status.pending) === 0) return true;
        await Bun.sleep(1_000);
    }
    return false;
}

/** Waits for the daemon's pass, which runs every 30 s of elapsed time whatever the wall clock reads. */
export const pass = async (passes = 1): Promise<void> => {
    await Bun.sleep(passes * 32_000);
};

export async function stopWorld(world: World): Promise<void> {
    await world.pi?.shutdown().catch(() => undefined);
    await world.oc?.kill().catch(() => undefined);
    await world.host.stop().catch(() => undefined);
    await world.product.stop();
    for (const dir of [
        world.piEnv.baseDir,
        world.ocEnv.dataDir,
        world.ocEnv.workdir,
        world.ocEnv.configDir,
    ])
        rmSync(dir, { recursive: true, force: true });
    for (const clock of Object.values(clocks)) clock.close();
}

type Case = (world: World) => Promise<void>;
export const CASES: Record<string, Case> = {
    /** Does a session whose configuration names no chain leave its messages waiting, and does every surface answer? */
    async smoke(world) {
        await openPi(world);
        await sayPi(world, TEXTS.a1);
        say(`settled: ${await settle(world)}`);
        await observe(world, "a1 typed with a chain");
        await openPi(world, { chain: false });
        await sayPi(world, TEXTS.w1);
        say(`settled: ${await settle(world, 20_000)}`);
        await observe(world, "w1 typed with no chain");
        note({ act: "status", text: await piCommand(world, "/eidnara-status") });
        await block(world, "smoke", "pi");
        await block(world, "smoke", "oc");
        await observe(world, "end");
    },
    /** What the queue holds of a message while the provider gives the extractor no answer, over emulated hours. */
    async gate(world) {
        await openPi(world);
        await sayPi(world, TEXTS.a1);
        say(`settled: ${await settle(world)}`);
        gate.shut();
        await sayPi(world, TEXTS.w1);
        for (let at = 10; at <= 30; at += 10) {
            await Bun.sleep(10_000);
            await observe(world, `gate shut for ${at} s`);
        }
        note({ act: "status", text: await piCommand(world, "/eidnara-status") });
        stepAll(61 * MIN);
        await sayPi(world, "Go on.");
        await observe(world, "+61 min and a turn");
        await pass();
        await observe(world, "+61 min, a turn and a pass");
        stepAll(61 * MIN);
        await sayPi(world, "Go on again.");
        await pass();
        await observe(world, "+122 min, two turns and two passes");
        gate.open();
        await Bun.sleep(3_000);
        await sayPi(world, "And on.");
        say(`settled: ${await settle(world, 30_000)}`);
        await observe(world, "gate open and a turn");
        note({ act: "status", text: await piCommand(world, "/eidnara-status") });
    },
    control: (world) => walk(world, {}),
    sleep8d: (world) => walk(world, { move: 8 * DAY }),
    back1d: (world) => walk(world, { move: -DAY, returns: true }),
    back1y: (world) => walk(world, { move: -365 * DAY, returns: true }),
    fwd40d: (world) => walk(world, { move: 40 * DAY, returns: true }),
    /** The daemon is started anew behind the move, under the moved clock. */
    "back1d-restart": (world) => walk(world, { move: -DAY, returns: true, restarts: true }),
    "q-fwd40d-restart": (world) =>
        queueWalk(world, { move: 40 * DAY, returns: true, restarts: true }),
    /** OpenCode is started under a clock an hour ahead of the daemon and Pi, or an hour behind them. */
    "oc-ahead-1h": (world) => walk(world, { ocOffset: HOUR }),
    "oc-behind-1h": (world) => walk(world, { ocOffset: -HOUR }),
    "pi-behind-1h": (world) => walk(world, { piOffset: -HOUR }),
    "q-control": (world) => queueWalk(world, {}),
    "q-sleep8d": (world) => queueWalk(world, { move: 8 * DAY }),
    "q-fwd40d": (world) => queueWalk(world, { move: 40 * DAY, returns: true }),
    "q-fwd8d": (world) => queueWalk(world, { move: 8 * DAY, returns: true }),
    /** Capture turned off in the user's file, a line typed, capture turned on, a line typed. */
    "off-control": (world) => offWalk(world, 0),
    /** The same, and the clock set back a day once capture is on again. */
    "off-then-back1d": (world) => offWalk(world, -DAY),
    /** The store's open prunes session roots that were idle for thirty days: two starts of the daemon under a moved clock. */
    "roots-control": (world) => rootsWalk(world, 0),
    "roots-fwd40d": (world) => rootsWalk(world, 40 * DAY),
    /** The summarizer's cooldown behind a failed fold: 60 s by the wall clock, honoured up to an hour ahead. */
    "cooldown-control": (world) => cooldownWalk(world, 0),
    "cooldown-back30min": (world) => cooldownWalk(world, -30 * MIN),
    "cooldown-back1d": (world) => cooldownWalk(world, -DAY),
    "offer-control": (world) => offerWalk(world, {}),
    /** Three days pass between the typing and the session's next start: a sleep. */
    "offer-sleep3d": (world) => offerWalk(world, { between: 3 * DAY }),
    /** The clock stands three days ahead at the session's next start and is put right at the one behind it. */
    "offer-fwd3d-back": (world) => offerWalk(world, { between: 3 * DAY, returns: true }),
    /** The message is typed under a clock that stands three days behind, or one day, and that is put right then. */
    "offer-typed-3d-behind": (world) => offerWalk(world, { before: -3 * DAY }),
    "offer-typed-1d-behind": (world) => offerWalk(world, { before: -DAY }),
    "fork-control": (world) => forkWalk(world, 0),
    /** The fork is made while the clock stands a day ahead, so that the clock put right stands behind its header. */
    "fork-behind-header": (world) => forkWalk(world, DAY),
    /** The zone changes between the two days: the daemon and OpenCode keep theirs, each new Pi process has the new one. */
    zone: (world) => walk(world, { zones: ZONES }),
};

/** What OpenCode answers to one of the plugin's commands in the open session: the text a person reads. */
export async function ocCommand(world: World, command: string, argument = ""): Promise<string> {
    if (!opencodeClient || !world.ocSession) return "[no OpenCode session]";
    const { error, response } = await opencodeClient.session.command({
        path: { id: world.ocSession },
        body: { command, arguments: argument, model: `amazon-bedrock/${MODEL}` },
        signal: AbortSignal.timeout(60_000),
    });
    return `[status ${response?.status}] ${typeof error === "string" ? error : JSON.stringify(error)}`;
}

/** Honolulu is 10 hours behind UTC and Kiritimati 14 ahead: the same instant, and the local date a day on. */
const ZONES: [string, string] = ["Pacific/Honolulu", "Pacific/Kiritimati"];

interface Walk {
    zones?: [string, string];
    /** The step of every clock between the two days of use. */
    move?: number;
    /** Whether the clock is put right again at the end, by the same step the other way. */
    returns?: boolean;
    ocOffset?: number;
    piOffset?: number;
    /** Whether the daemon is started anew behind the move. */
    restarts?: boolean;
}

/** One made-up day of use, a move of the clock, and a day of use behind it. Every act is the same for every move. */
async function walk(world: World, plan: Walk): Promise<void> {
    note({ act: "plan", plan });
    clocks.oc.add(plan.ocOffset ?? 0);
    clocks.pi.add(plan.piOffset ?? 0);
    // Day A.
    await openPi(world, { tz: plan.zones?.[0] });
    await sayPi(world, TEXTS.a1);
    await sayPi(world, TEXTS.a2);
    await openOc(world, { tz: plan.zones?.[0] });
    await sayOc(world, TEXTS.b1);
    say(`settled: ${await settle(world)}`);
    await observe(world, "A1 a1 a2 (Pi) and b1 (OpenCode) typed");
    gate.shut();
    await sayPi(world, TEXTS.w1);
    await Bun.sleep(2_000);
    await observe(world, "A2 w1 typed in Pi while the provider gives no answer");
    // The move.
    stepAll(plan.move ?? 0);
    if (plan.restarts) await restartDaemon(world);
    if (plan.zones) {
        await openPi(world, { file: world.piSession?.file, tz: plan.zones[1] });
        await sayPi(world, "Back at the desk.");
    }
    await pass();
    await observe(world, "B0 the move, and the daemon's first pass behind it");
    await sayPi(world, TEXTS.c1);
    await sayPi(world, TEXTS.d1);
    await Bun.sleep(2_000);
    await observe(
        world,
        "B1 c1 (corrects a1) and d1 typed in the open Pi session, provider silent",
    );
    note({ act: "status", at: "B1", text: await ocCommand(world, "eidnara-status") });
    stepAll(61 * MIN);
    await sayPi(world, "Go on with the task.");
    await pass();
    await observe(world, "B2 61 minutes later by the clock, a turn and a pass");
    gate.open();
    await sayPi(world, "Go on with the next step.");
    say(`settled: ${await settle(world, 60_000)}`);
    await sayOc(world, TEXTS.d2);
    say(`settled: ${await settle(world, 60_000)}`);
    await observe(world, "B3 the provider answers again; d2 typed in OpenCode");
    note({ act: "status", at: "B3", text: await ocCommand(world, "eidnara-status") });
    await block(world, "B4", "pi");
    await block(world, "B4", "oc");
    // The clock is put right, or goes on.
    if (plan.returns) stepAll(-(plan.move ?? 0));
    stepAll(61 * MIN);
    await openPi(world, { tz: plan.zones?.[1] });
    await sayPi(world, TEXTS.d3);
    say(`settled: ${await settle(world, 60_000)}`);
    await pass();
    await observe(
        world,
        plan.returns
            ? "C1 the clock put right, 61 minutes on; d3 typed in a new Pi session"
            : "C1 61 minutes on; d3 typed in a new Pi session",
    );
    note({ act: "status", at: "C1", text: await ocCommand(world, "eidnara-status") });
    await block(world, "C2", "pi");
    await block(world, "C2", "oc");
    await observe(world, "C3 end");
}

/**
 * The deadlines of the capture queue: a message that waits because the provider gives no answer, a move of the clock,
 * an hour of work in the open session behind it, and the first day's session opened again at the end. An attempt on a
 * silent provider holds the queue's one lease for its 90 seconds, so each ask of the queue is 95 seconds from the last.
 */
async function queueWalk(world: World, plan: Walk): Promise<void> {
    note({ act: "plan", plan });
    await openPi(world);
    const dayA = world.piSession?.file;
    await sayPi(world, TEXTS.a1);
    await sayPi(world, TEXTS.a2);
    say(`settled: ${await settle(world)}`);
    await observe(world, "A1 a1 a2 typed in Pi and read");
    gate.shut();
    await sayPi(world, TEXTS.w1);
    await Bun.sleep(95_000);
    await observe(world, "A2 w1 typed; the provider gave the extractor no answer for 90 s");
    stepAll(plan.move ?? 0);
    if (plan.restarts) await restartDaemon(world);
    await pass();
    await observe(world, "B0 the move, and the daemon's first pass behind it");
    await sayPi(world, TEXTS.c1);
    await Bun.sleep(2_000);
    await observe(
        world,
        "B1 c1 (corrects a1) typed in the open session: the first ask of the queue behind the move",
    );
    stepAll(61 * MIN);
    await Bun.sleep(95_000);
    await sayPi(world, "Go on with the task.");
    await pass();
    await observe(world, "B2 61 minutes of work later: a second ask, and a pass");
    gate.open();
    await Bun.sleep(95_000);
    await sayPi(world, "Go on with the next step.");
    say(`settled: ${await settle(world, 60_000)}`);
    await observe(world, "B3 the provider answers again");
    await block(world, "B4", "pi");
    if (plan.returns) stepAll(-(plan.move ?? 0));
    stepAll(61 * MIN);
    await openPi(world, { file: dayA });
    await sayPi(world, TEXTS.d3);
    say(`settled: ${await settle(world, 60_000)}`);
    await pass();
    await observe(
        world,
        plan.returns
            ? "C1 the clock put right, 61 minutes on: the first day's session opened again, d3 typed"
            : "C1 61 minutes on: the first day's session opened again, d3 typed",
    );
    await block(world, "C2", "pi");
    await observe(world, "C3 end");
}

/**
 * A message typed in a fork while the clock stands behind the fork's header. The first session's file is gone, so the
 * adapter tells what the fork inherited by the times alone, and the daemon gives no answer while the message is typed, so
 * that the fork's next start is what offers it.
 */
async function forkWalk(world: World, ahead: number): Promise<void> {
    note({ act: "plan", plan: { ahead } });
    stepAll(ahead);
    await openPi(world);
    await sayPi(world, TEXTS.a1);
    say(`settled: ${await settle(world)}`);
    const parent = world.piSession?.file;
    await openPi(world, { file: parent, fork: true });
    const fork = world.piSession?.file;
    await sayPi(world, TEXTS.a2);
    say(`settled: ${await settle(world)}`);
    await observe(world, "F1 a1 typed in the first session, the fork made, a2 typed in the fork");
    stepAll(-ahead);
    if (parent) rmSync(parent, { force: true });
    await world.host.pauseHost();
    const began = Date.now();
    await sayPi(world, TEXTS.d1).catch((error) =>
        note({ act: "turn-failed", error: String(error).slice(0, 600) }),
    );
    note({
        act: "typed-with-the-daemon-stopped",
        ms: Date.now() - began,
        fork,
        stderr: world.pi?.getStderr().slice(-1500),
    });
    await world.pi?.shutdown();
    await world.host.resumeHost();
    await Bun.sleep(2_000);
    await observe(
        world,
        "F2 d1 typed in the fork while the daemon was stopped; the first session's file is gone",
    );
    await openPi(world, { file: fork });
    await sayPi(world, "Go on with the task.");
    say(`settled: ${await settle(world, 60_000)}`);
    await observe(world, "F3 the fork opened again, and a turn");
    note({ act: "pi-stderr", text: world.pi?.getStderr().slice(-2500) });
    await block(world, "F4", "pi");
    await observe(world, "F5 end");
}

/**
 * The 48 hours in which an adapter offers a typed message: d1 is typed while the daemon gives no answer, so that the
 * session's next start is what offers it, and the clock moves between the two.
 */
async function offerWalk(
    world: World,
    plan: { before?: number; between?: number; returns?: boolean },
): Promise<void> {
    note({ act: "plan", plan });
    await openPi(world);
    const file = world.piSession?.file;
    await sayPi(world, TEXTS.a1);
    say(`settled: ${await settle(world)}`);
    stepAll(plan.before ?? 0);
    await world.host.pauseHost();
    await sayPi(world, TEXTS.d1).catch((error) =>
        note({ act: "turn-failed", error: String(error).slice(0, 600) }),
    );
    await world.pi?.shutdown();
    await world.host.resumeHost();
    stepAll(-(plan.before ?? 0));
    await Bun.sleep(2_000);
    await observe(
        world,
        "O1 a1 read; d1 typed while the daemon was stopped, and the session closed",
    );
    stepAll(plan.between ?? 0);
    await openPi(world, { file });
    await sayPi(world, "Go on with the task.");
    say(`settled: ${await settle(world, 60_000)}`);
    await observe(world, "O2 the session opened again behind the move, and a turn");
    if (plan.returns) {
        stepAll(-(plan.between ?? 0));
        await openPi(world, { file });
        await sayPi(world, "Go on with the next step.");
        say(`settled: ${await settle(world, 60_000)}`);
        await observe(world, "O3 the clock put right, the session opened once more, and a turn");
    }
    await block(world, "O4", "pi");
    await observe(world, "O5 end");
}

/**
 * What is said while capture is off is not read later either. The user's file of the daemon turns capture off, w2 is typed
 * under the no, the file turns it on again, the clock moves, and w3 is typed under the yes.
 */
async function offWalk(world: World, moveBehindTheYes: number): Promise<void> {
    note({ act: "plan", plan: { moveBehindTheYes } });
    const file = join(world.dataDir, "fixture-config", "eidnara", "eidnara.jsonc");
    const configure = async (isOn: boolean): Promise<void> => {
        const config = {
            history_summarizer: { module_model: MODEL_REF },
            memory: { auto_capture: isOn },
        };
        writeFileSync(file, JSON.stringify(config));
        // A line typed up to a second behind the file's change counts as typed ahead of it.
        await Bun.sleep(1_500);
        note({ act: "settings", auto_capture: isOn });
    };
    await openPi(world);
    await sayPi(world, TEXTS.a1);
    say(`settled: ${await settle(world)}`);
    await configure(false);
    await sayPi(world, TEXTS.w2);
    await Bun.sleep(1_500);
    await observe(
        world,
        "N1 a1 read; capture turned off in the user's file; w2 typed under the no",
    );
    await configure(true);
    stepAll(moveBehindTheYes);
    await sayPi(world, TEXTS.w3);
    say(`settled: ${await settle(world, 60_000)}`);
    await sayPi(world, "Go on with the task.");
    say(`settled: ${await settle(world, 60_000)}`);
    await observe(
        world,
        "N2 capture turned on again, the move, w3 typed under the yes, and a further turn",
    );
    await openPi(world, { file: world.piSession?.file });
    await sayPi(world, "Go on with the next step.");
    say(`settled: ${await settle(world, 60_000)}`);
    await observe(
        world,
        "N3 the session opened again, which offers what the daemon did not take, and a turn",
    );
    await block(world, "N4", "pi");
    await observe(world, "N5 end");
}

/**
 * Two sessions of a first day; the clock moves; the daemon is started anew, the second session has a turn, and the
 * daemon is started anew once more. What each open of the store says of the session roots is in the daemon's log.
 */
async function rootsWalk(world: World, move: number): Promise<void> {
    note({ act: "plan", plan: { move } });
    await openPi(world);
    const first = world.piSession?.file;
    await sayPi(world, TEXTS.a1);
    await openPi(world);
    await sayPi(world, TEXTS.a2);
    say(`settled: ${await settle(world)}`);
    await observe(world, "R1 two sessions of the first day, a1 and a2 read");
    stepAll(move);
    await restartDaemon(world);
    await Bun.sleep(3_000);
    await observe(world, "R2 the move, and the daemon started anew");
    await sayPi(world, TEXTS.d1);
    say(`settled: ${await settle(world, 60_000)}`);
    await restartDaemon(world);
    await Bun.sleep(3_000);
    await observe(
        world,
        "R3 a turn of the second session under the moved clock, and the daemon started anew once more",
    );
    stepAll(-move);
    await openPi(world, { file: first });
    await sayPi(world, TEXTS.d3);
    say(`settled: ${await settle(world, 60_000)}`);
    await observe(world, "R4 the clock put right, the first session opened again, d3 typed");
    await block(world, "R5", "pi");
    await observe(world, "R6 end");
}

/**
 * A session under pressure whose first fold fails: the summarizer's answer is no summary, so the firing is abandoned
 * and a cooldown of 60 s is stored as a time of the wall clock. Then the clock moves, 61 s pass, a turn; 30 minutes
 * pass, a turn. Each observation counts the requests that the summarizer has sent.
 */
async function cooldownWalk(world: World, move: number): Promise<void> {
    note({ act: "plan", plan: { move } });
    const { live, closure } = world.product.peers;
    let fails = true;
    closure.says = (caller: Caller) =>
        caller === "history_summarizer" && fails ? "no summary" : undefined;
    const ballast = "ballast words ".repeat(400);
    const folds = () =>
        closure.requests.filter(({ caller }) => caller === "history_summarizer").length;
    const sessionStatus = async (label: string): Promise<void> => {
        const session = world.piSession?.id ?? "none";
        const identity = { project_root: world.piEnv.workdir, harness: "pi", session };
        const status = await world.host
            .contextRequest(identity, { method: "session.status", session_id: session })
            .catch((error) => ({ error: String(error) }));
        note({ act: "session-status", label, summarizer_requests: folds(), status });
        say(
            `${label}: summarizer requests ${folds()}, segments ${JSON.stringify((status as Record<string, unknown>).history_segment_count)}`,
        );
    };
    await openPi(world);
    live.conversationInputTokens = 3_000;
    await sayPi(world, "What is left to do here?");
    for (let turn = 1; turn <= 10; turn += 1) await sayPi(world, `filler turn ${turn}: ${ballast}`);
    live.conversationInputTokens = 27_000;
    await sayPi(world, `the turn that fills the window: ${ballast}`);
    // The pass of the next turn is what starts the fold.
    await sayPi(world, "behind the full window: go on.");
    for (let waited = 0; waited < 60 && folds() === 0; waited += 1) await Bun.sleep(1_000);
    await Bun.sleep(5_000);
    fails = false;
    await sessionStatus("K1 the window is full and the first fold failed");
    stepAll(move);
    stepAll(61_000);
    await sayPi(world, "behind the failure, turn 1: go on.");
    await Bun.sleep(15_000);
    await sessionStatus("K2 the move, 61 s on, and a turn");
    stepAll(30 * MIN);
    await sayPi(world, "behind the failure, turn 2: go on.");
    await Bun.sleep(15_000);
    await sessionStatus("K3 30 minutes on, and a turn");
    stepAll(31 * MIN);
    await sayPi(world, "behind the failure, turn 3: go on.");
    await Bun.sleep(15_000);
    await sessionStatus("K4 31 minutes on, and a turn");
    await observe(world, "K5 end");
}

if (import.meta.main) {
    const run = CASES[args.case as string];
    if (!run) throw new Error(`no case ${args.case}; one of ${Object.keys(CASES).join(", ")}`);
    say(`case ${args.case}, out ${OUT}`);
    const world = await startWorld(args.case === "zone" ? ZONES[0] : undefined);
    try {
        await run(world);
        say("case ended");
    } catch (error) {
        note({
            act: "failed",
            error: String(error instanceof Error ? error.stack : error).slice(0, 4000),
        });
        say(`case failed: ${String(error).slice(0, 2000)}`);
        process.exitCode = 1;
    } finally {
        await stopWorld(world);
    }
}
