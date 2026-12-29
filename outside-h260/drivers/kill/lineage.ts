import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { dialDaemon } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/dial";
import { payloadManifestDigest } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { KernelClient, type KernelTransport } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client";
import { executeEidnaraMemory } from "/data/tsw/checkout/packages/opencode-plugin/src/tools/eidnara-memory/execute";

const K = "/data/tsw/tmp/h260.FVfAD5/k";
const L = process.argv[2] ?? "1";
const KILLS = Number(process.argv[3] ?? 28);
const DEADLINE = Number(process.argv[4] ?? Date.now() + 45 * 60_000);
const AUTO_CAPTURE = process.env.H260_AUTO_CAPTURE !== "0";
const USE_OPENCODE = process.env.H260_OPENCODE !== "0";
const base = join(K, `L${L}`);
const dataDir = join(base, "d");
const cfg = join(base, "cfg");
const home = join(base, "home");
const out = join(K, "out", `L${L}`);
const payload = "/data/tsw/checkout/packages/host-linux-x64-gnu";
const launcher = join(payload, "payload/bin/eidnara-host");
const admissionGenerator = "/data/tsw/checkout/target/debug/examples/search_admission_records";
const connectionFile = join(dataDir, "eidnara/run/connection.json");
const lifecycleFile = join(dataDir, "eidnara/run/host-lifecycle.json");
if (Buffer.byteLength(dataDir) > 84) throw new Error(`the data root's path is longer than 84 bytes: ${dataDir}`);

for (const dir of [base, dataDir, cfg, join(cfg, "eidnara"), home, join(base, "cache"), join(base, "t"), join(base, "adm")])
    mkdirSync(dir, { recursive: true, mode: 0o700 });
mkdirSync(out, { recursive: true });
const daemonConfig = { source_capture: { enabled: true }, memory: { auto_capture: AUTO_CAPTURE } };
writeFileSync(join(cfg, "eidnara", "eidnara.jsonc"), JSON.stringify(daemonConfig), { mode: 0o600 });

const launcherEnv: Record<string, string> = {
    PATH: "/usr/bin:/bin",
    XDG_DATA_HOME: dataDir,
    XDG_CONFIG_HOME: cfg,
    XDG_CACHE_HOME: join(base, "cache"),
    HOME: home,
    TMPDIR: join(base, "t"),
    EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
};
const log = (name: string, value: unknown) =>
    console.log(`${new Date().toISOString()} L${L} ${name}: ${typeof value === "string" ? value : JSON.stringify(value)}`);
const rand = (low: number, high: number) => low + Math.floor(Math.random() * (high - low + 1));
const within = <T>(promise: Promise<T>, ms: number, what: string): Promise<T> =>
    Promise.race([promise, new Promise<T>((_, reject) => setTimeout(() => reject(new Error(`${what}: no answer in ${ms} ms`)), ms))]);

interface Ran {
    status: number | null;
    stdout: string;
    stderr: string;
}
async function run(cmd: string[], env: Record<string, string>, timeoutMs = 300_000): Promise<Ran> {
    const child = Bun.spawn(cmd, { env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const timer = setTimeout(() => child.kill("SIGKILL"), timeoutMs);
    const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    clearTimeout(timer);
    return { status, stdout, stderr };
}
const lifecycle = (args: string[]) => run([launcher, ...args], launcherEnv);
function answerOf(ran: Ran): string {
    try {
        const parsed = JSON.parse(ran.stdout);
        return `exit ${ran.status} ok=${parsed.ok} state=${parsed.state} reason=${parsed.reason}`;
    } catch {
        return `exit ${ran.status} ${ran.stdout.trim().slice(0, 160)} ${ran.stderr.trim().slice(0, 160)}`;
    }
}
const digest = payloadManifestDigest(payload);
const start = () => lifecycle(["start", "--payload-dir", payload, "--payload-manifest-digest", digest]);
let stopTries = { first: "", tries: 0 };
async function stop(): Promise<Ran> {
    const until = Date.now() + 150_000;
    let stopped = await lifecycle(["stop"]);
    stopTries = { first: answerOf(stopped), tries: 1 };
    const reportsStopped = (ran: Ran) => ran.stdout.includes('"ok":true') && ran.stdout.includes('"state":"stopped"');
    while (!reportsStopped(stopped) && Date.now() < until) {
        await Bun.sleep(500);
        stopped = await lifecycle(["stop"]);
        stopTries.tries += 1;
    }
    return stopped;
}

function daemonPid(): number | undefined {
    try {
        const record = JSON.parse(readFileSync(lifecycleFile, "utf8"));
        if (typeof record.pid !== "number" || record.phase !== "running") return undefined;
        const cmdline = readFileSync(`/proc/${record.pid}/cmdline`, "utf8");
        return cmdline.includes("eidnara-host") ? record.pid : undefined;
    } catch {
        return undefined;
    }
}
async function gone(pid: number): Promise<boolean> {
    for (let i = 0; i < 800 && existsSync(`/proc/${pid}`); i += 1) await Bun.sleep(25);
    return !existsSync(`/proc/${pid}`);
}

async function copyRoot(tag: string): Promise<string> {
    const target = join(out, tag);
    mkdirSync(target, { recursive: true });
    const copied = await run(["cp", "-a", "--reflink=auto", `${dataDir}/.`, `${target}/`], { PATH: "/usr/bin:/bin" });
    if (copied.status !== 0) log(`copy ${tag}`, `exit ${copied.status} ${copied.stderr.slice(0, 300)}`);
    return target;
}

const CONTEXT = { kind: "tool_provider", module_id: "context" };
const MAX_ROUTES = 12;

class Wire {
    private client: Promise<any> | undefined;
    private routes = new Map<string, any>();

    private connection(): Promise<any> {
        if (!this.client) {
            const dialing = dialDaemon({ connectionFile } as any);
            this.client = dialing;
            dialing.catch(() => {
                if (this.client === dialing) this.client = undefined;
            });
        }
        return this.client;
    }

    private async route(session: string, projectRoot: string): Promise<any> {
        const key = `${projectRoot}\u0000${session}`;
        const held = this.routes.get(key);
        if (held) {
            this.routes.delete(key);
            this.routes.set(key, held);
            return held;
        }
        const client = await this.connection();
        const opened = await client.routeOpen(CONTEXT as any, { project_root: projectRoot, harness: "opencode", session } as any);
        this.routes.set(key, opened);
        if (this.routes.size > MAX_ROUTES) {
            const [oldestKey, oldest] = this.routes.entries().next().value as [string, any];
            this.routes.delete(oldestKey);
            client.closeRoute(oldest).catch(() => undefined);
        }
        return opened;
    }

    async open(session: string, projectRoot: string): Promise<void> {
        await this.route(session, projectRoot);
    }

    async request(session: string, projectRoot: string, body: Record<string, unknown>, timeoutMs = 10_000): Promise<any> {
        const route = await this.route(session, projectRoot);
        const client = await this.connection();
        try {
            return await client.request(route, body, { timeoutMs } as any);
        } catch (error) {
            if (String(error).includes("not live")) this.routes.delete(`${projectRoot}\u0000${session}`);
            throw error;
        }
    }

    forget(session: string, projectRoot: string): void {
        const key = `${projectRoot}\u0000${session}`;
        const held = this.routes.get(key);
        this.routes.delete(key);
        if (held) this.client?.then((client) => client.closeRoute(held)).catch(() => undefined);
    }

    async reset(): Promise<void> {
        const dialing = this.client;
        this.client = undefined;
        this.routes.clear();
        if (dialing) await within(dialing.then((client) => client.closeAsync()), 5_000, "close").catch(() => undefined);
    }

    transport(): KernelTransport {
        return {
            connectionFileExists: () => existsSync(connectionFile),
            call: (args) => this.request(args.sessionId, args.projectRoot, args.body as Record<string, unknown>, args.timeoutMs ?? 10_000),
            ensureRoute: async (args) => this.forget(args.sessionId, args.projectRoot),
        };
    }
}

async function serving(projectRoot: string, timeoutMs = 90_000): Promise<string> {
    const until = Date.now() + timeoutMs;
    const session = `h260-L${L}-probe`;
    let last = "";
    while (Date.now() < until) {
        const probe = new Wire();
        try {
            const status = await within(probe.request(session, projectRoot, { method: "session.status", session_id: session }, 5_000), 15_000, "session.status");
            return `served; search_admission=${JSON.stringify(status?.search_admission ?? null)}`;
        } catch (error) {
            last = String(error).slice(0, 200);
            await Bun.sleep(200);
        } finally {
            await probe.reset();
        }
    }
    return `not served within ${timeoutMs} ms: ${last}`;
}

async function installSearchAdmission(): Promise<string> {
    const records = join(base, "adm");
    const written = await run([admissionGenerator, join(payload, "payload/model/gte-modernbert-base-f32/manifest.json"), records], launcherEnv);
    if (written.status !== 0) return `records were not written: exit ${written.status} ${written.stderr.slice(0, 200)}`;
    const installed = await lifecycle(["install-search-admission", join(records, "runtime-manifest.json"), join(records, "campaign-evidence.json")]);
    return `exit ${installed.status} ${installed.stdout.trim().slice(0, 80)} ${installed.stderr.trim().slice(0, 200)}`;
}

const pa = join(base, "pa");
const pb = join(base, "pb");
for (const repo of [pa, pb]) {
    if (!existsSync(join(repo, ".git"))) {
        mkdirSync(repo, { recursive: true });
        await run(["git", "init", "-q", repo], launcherEnv);
    }
}

interface Memory {
    id: string;
    root: string;
    revisions: number;
    retired: boolean;
}
type Counters = Record<string, number>;
const RUN = Date.now().toString(36);
const NOUNS = ["pellam queue", "brindle export", "tamsin archive", "corvane ledger", "ostrel cache", "midden index", "larch mirror", "quillon batch"];
const DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
const CATEGORIES = ["PROJECT_RULES", "ARCHITECTURE", "CONSTRAINTS", "CONFIG_VALUES", "NAMING"];
const EIDNARA_CONFIG = { memory: { auto_capture: AUTO_CAPTURE }, source_capture: { enabled: true } };
const pick = <T>(items: readonly T[]): T => items[rand(0, items.length - 1)] as T;
const pad = (n: number) => String(n).padStart(3, "0");

const typed: string[] = [];
const redo: string[] = [];
const memories: Memory[] = [];
const wire = new Wire();
let harness: any;
let notes = 0;
let calls = 0;

function text(k: number): string {
    notes += 1;
    return `h260 L${L} k${pad(k)} note ${notes}: the ${pick(NOUNS)} was slow on ${pick(DAYS)}, I only mention it.`;
}

async function memory(action: "create" | "revise" | "archive", session: string, root: string, args: Record<string, unknown>): Promise<any> {
    calls += 1;
    const toolCallId = `h260-L${L}-${RUN}-call-${calls}`;
    const client = new KernelClient({ transport: wire.transport(), enabled: true, sessionId: session, projectRoot: root, defaultDeadlineMs: 8_000 });
    const answer = await executeEidnaraMemory({
        client,
        args: { action, ...args },
        action,
        identity: { sessionId: session, toolCallId },
        actor: "agent:opencode",
        disputeAdmitted: false,
    } as any);
    let parsed: any;
    try {
        parsed = JSON.parse(answer);
    } catch {
        throw new Error(answer.slice(0, 160));
    }
    if (parsed?.outcome !== "applied" && parsed?.outcome !== "already applied") throw new Error(answer.slice(0, 160));
    return parsed;
}

async function readRows(session: string, root: string): Promise<number> {
    const client = new KernelClient({ transport: wire.transport(), enabled: true, sessionId: session, projectRoot: root, defaultDeadlineMs: 8_000 });
    const read: any = await client.read({ surface: "explicit_search", gated: false });
    if (read.state?.kind !== "available") throw new Error(`read: ${JSON.stringify(read.state).slice(0, 120)}`);
    return Array.isArray(read.rows) ? read.rows.length : 0;
}

async function makeHarness(): Promise<any> {
    const env = { configDir: join(base, "oc/config"), dataDir, cacheDir: join(base, "oc/cache"), workdir: pa };
    mkdirSync(join(base, "oc"), { recursive: true, mode: 0o700 });
    for (const dir of [env.configDir, env.cacheDir]) mkdirSync(dir, { recursive: true });
    const host = { connectionFile, hostLog: () => "", stop: async () => undefined };
    return await RustTestHarness.createWithHost({ env, modelContextLimit: 1_000_000, eidnaraConfig: EIDNARA_CONFIG } as any, async () => host as any);
}

async function typeSession(k: number, prompts: number, live: () => boolean, op: Op): Promise<void> {
    const session = await op("type.session", () => within(harness.createSession(pa), 15_000, "createSession"));
    if (typeof session !== "string") {
        await Bun.sleep(300);
        return;
    }
    let ok = 0;
    for (let n = 0; n < prompts && live(); n += 1) {
        const sent = await op("type.prompt", () => harness.sendPrompt(session, text(k), { timeoutMs: 25_000 }));
        if (sent !== undefined) ok += 1;
    }
    if (ok > 0) typed.push(session);
}

type Op = <T>(name: string, body: () => Promise<T>) => Promise<T | undefined>;
interface Load {
    started: number;
    done: Counters;
    failed: Counters;
    inflight: Counters;
    errors: Record<string, string>;
    op: Op;
    live: () => boolean;
    end: () => Promise<void>;
    halt: () => void;
}

function beginLoad(k: number, withDeletes: boolean): Load {
    let stopped = false;
    const done: Counters = {};
    const failed: Counters = {};
    const inflight: Counters = {};
    const errors: Record<string, string> = {};
    const live = () => !stopped;
    const op: Op = async (name, body) => {
        inflight[name] = (inflight[name] ?? 0) + 1;
        try {
            const value = await body();
            done[name] = (done[name] ?? 0) + 1;
            return value;
        } catch (error) {
            failed[name] = (failed[name] ?? 0) + 1;
            errors[name] = String(error).replace(/\s+/g, " ").slice(0, 140);
            return undefined;
        } finally {
            inflight[name] = (inflight[name] ?? 1) - 1;
        }
    };
    const loops: Promise<void>[] = [];
    const loop = (body: () => Promise<void>, low: number, high: number) =>
        loops.push(
            (async () => {
                while (live()) {
                    await body().catch(() => undefined);
                    await Bun.sleep(rand(low, high));
                }
            })(),
        );
    const writerOf = (root: string) => `h260-L${L}-w-k${pad(k)}-${root === pa ? "a" : "b"}`;
    const readerOf = (root: string) => `h260-L${L}-r-${root === pa ? "a" : "b"}`;

    if (harness) for (let i = 0; i < 3; i += 1) loop(() => typeSession(k, 2, live, op), 20, 120);

    const write = async () => {
            const roll = Math.random();
            const alive = memories.filter((m) => !m.retired);
            if (roll < 0.32 && alive.length > 0) {
                const target = pick(alive);
                const answer = await op("revise", () => memory("revise", writerOf(target.root), target.root, { objectId: target.id, content: text(k), reason: "h260 correction" }));
                if (answer?.objectId) {
                    target.id = answer.objectId;
                    target.revisions += 1;
                } else if ((errors.revise ?? "").includes("not found")) target.retired = true;
            } else if (roll < 0.47 && alive.length > 6) {
                const target = pick(alive);
                const answer = await op("archive", () => memory("archive", writerOf(target.root), target.root, { objectId: target.id, reason: "h260 retirement" }));
                if (answer !== undefined || (errors.archive ?? "").includes("not found")) target.retired = true;
            } else {
                const ofTyped = typed.length > 0 && Math.random() < 0.5;
                const root = ofTyped || Math.random() < 0.6 ? pa : pb;
                const session = ofTyped ? pick(typed) : writerOf(root);
                const answer = await op("create", () => memory("create", session, root, { content: text(k), category: pick(CATEGORIES), reason: "h260 load" }));
                if (answer?.objectId) memories.push({ id: answer.objectId, root, revisions: 0, retired: false });
            }
        };
    loop(write, 5, 60);
    loop(write, 5, 60);

    loop(
        async () => {
            const root = Math.random() < 0.7 ? pa : pb;
            await op("read", () => readRows(readerOf(root), root));
            await op("status", () => wire.request(readerOf(pa), pa, { method: "session.status", session_id: readerOf(pa) }, 5_000));
            if (typed.length > 0) {
                const session = pick(typed);
                await op("capture.status", () => wire.request(session, pa, { method: "memory.capture.status", session_id: session }, 5_000));
            }
        },
        40,
        200,
    );

    if (withDeletes)
        loop(
            async () => {
                const again = redo.length > 0 && Math.random() < 0.5;
                if (!again && typed.length <= 4) return;
                const session = (again ? redo.shift() : typed.shift()) as string;
                const answer = await op(again ? "delete.again" : "delete", () => wire.request(session, pa, { method: "session.delete", session_id: session }, 10_000));
                wire.forget(session, pa);
                if (answer === undefined) redo.push(session);
            },
            100,
            400,
        );

    return {
        started: Date.now(),
        done,
        failed,
        inflight,
        errors,
        op,
        live,
        halt: () => {
            stopped = true;
        },
        end: async () => {
            stopped = true;
            await within(Promise.allSettled(loops), 8_000, "the load's end").catch(() => undefined);
        },
    };
}

const modeOf = (k: number) => (k % 5 === 0 ? "delete" : k % 7 === 0 ? "start" : "random");
const nonzero = (counters: Counters): Counters => Object.fromEntries(Object.entries(counters).filter(([, n]) => n > 0));
let settleError = "";
const plainOp: Op = async (_name, body) => {
    try {
        return await body();
    } catch (error) {
        settleError = String(error).replace(/\s+/g, " ").slice(0, 300);
        return undefined;
    }
};

async function reviveHarness(): Promise<string> {
    if (!USE_OPENCODE) return "off";
    try {
        if (!harness) harness = await within(makeHarness(), 400_000, "the harness");
        else await within(harness.restart({ eidnaraConfig: EIDNARA_CONFIG }), 330_000, "opencode restart");
        return "up";
    } catch (error) {
        return `failed: ${String(error).replace(/\s+/g, " ").slice(0, 400)}`;
    }
}

async function stopHarness(): Promise<void> {
    if (!harness) return;
    await within(harness.opencode.kill(), 30_000, "opencode kill").catch((error: unknown) => log("opencode kill", String(error).slice(0, 200)));
}

async function settle(k: number): Promise<void> {
    if (!harness) return;
    await typeSession(k, 2, () => true, plainOp);
    for (let tries = 0; typed.length < 4 && tries < 6; tries += 1) await typeSession(k, 2, () => true, plainOp);
}

async function admitted(limitMs: number): Promise<string> {
    const until = Date.now() + limitMs;
    const session = `h260-L${L}-probe`;
    let state = "";
    do {
        state = await wire.request(session, pa, { method: "session.status", session_id: session }, 5_000).then(
            (status) => JSON.stringify(status?.search_admission ?? null),
            (error) => `no answer: ${String(error).slice(0, 80)}`,
        );
        if (state.includes('"admitted"')) break;
        await Bun.sleep(500);
    } while (Date.now() < until);
    return state;
}

async function cycle(k: number, number: number): Promise<boolean> {
    const mode = modeOf(number);
    const tag = `k${pad(number)}`;
    const record: Record<string, any> = { lineage: Number(L), kill: number, mode };
    const marks: Record<string, number> = {};
    let last = Date.now();
    const mark = (name: string) => {
        marks[name] = Date.now() - last;
        last = Date.now();
    };
    let load: Load;
    const started = mode === "start" ? ((record.opencode = await reviveHarness()), await start()) : await start();
    const startReturned = Date.now();
    record.start = answerOf(started);
    mark("start");
    if (mode === "start") {
        load = beginLoad(number, true);
        await Bun.sleep(rand(0, 1000));
    } else {
        record.served_before_load = await serving(pa);
        record.opencode = await reviveHarness();
        await settle(number);
        record.admission_before_load = await admitted(6_000);
        mark("prepare");
        load = beginLoad(number, mode === "random");
        await Bun.sleep(mode === "random" ? rand(0, 3000) : rand(400, 1500));
    }
    let pid = daemonPid();
    let aimed: Promise<unknown> | undefined;
    if (mode === "delete" && pid !== undefined) {
        const victim = typed.shift() ?? redo.shift() ?? `h260-L${L}-none-k${pad(number)}`;
        await wire.open(victim, pa).catch(() => undefined);
        pid = daemonPid();
        const sent = Date.now();
        aimed = load.op("delete.aimed", () => wire.request(victim, pa, { method: "session.delete", session_id: victim }, 15_000));
        await Bun.sleep(rand(0, 30));
        record.delete = { session: victim, kill_ms_after_send: Date.now() - sent };
        redo.push(victim);
    }
    if (pid === undefined) {
        load.halt();
        log(`${tag} no daemon to kill`, { start: record.start, errors: load.errors });
        await stopHarness();
        await load.end();
        await wire.reset();
        log(`${tag} stop`, answerOf(await stop()));
        return false;
    }
    const inFlight = nonzero(load.inflight);
    const doneBefore = { ...load.done };
    const failedBefore = { ...load.failed };
    const killedAt = Date.now();
    process.kill(pid, "SIGKILL");
    record.pid = pid;
    record.killed_at_ms = killedAt - load.started;
    record.kill_ms_after_start_returned = killedAt - startReturned;
    record.pid_gone = await gone(pid);
    load.halt();
    mark("burst_and_kill");
    await stopHarness();
    mark("opencode_stop");
    record.before = await copyRoot(`${tag}-before`);
    mark("copy_before");
    await load.end();
    if (aimed) record.delete.answer = await within(aimed, 16_000, "delete").then((answer) => (answer === undefined ? `none: ${load.errors["delete.aimed"] ?? ""}` : JSON.stringify(answer).slice(0, 200)), String);
    await wire.reset();
    record.load = { in_flight_at_kill: inFlight, done_before_kill: doneBefore, failed_before_kill: failedBefore, errors: load.errors };
    record.state = { typed_sessions: typed.length, deletes_to_send_again: redo.length, memories_live: memories.filter((m) => !m.retired).length, memories_retired: memories.filter((m) => m.retired).length, corrections: memories.reduce((sum, m) => sum + m.revisions, 0) };
    const restartBegan = Date.now();
    mark("load_end");
    const restarted = await start();
    record.restart = answerOf(restarted);
    record.restart_ms = Date.now() - restartBegan;
    mark("restart");
    record.served = await serving(pa);
    mark("serve");
    const second = daemonPid();
    await Bun.sleep(3_000);
    record.served_before_stop = await serving(pa, 10_000);
    mark("idle");
    record.stop = answerOf(await stop());
    if (stopTries.tries > 1) record.stop_tries = { ...stopTries };
    record.stopped_pid_gone = second === undefined ? null : await gone(second);
    mark("stop");
    record.after = await copyRoot(`${tag}-after`);
    mark("copy_after");
    record.timings_ms = marks;
    record.at = new Date().toISOString();
    appendFileSync(join(K, "out", "kills.jsonl"), `${JSON.stringify(record)}\n`);
    log(tag, { mode, killed_at_ms: record.killed_at_ms, restart: record.restart, served: record.served, stop: record.stop, in_flight: inFlight });
    return true;
}

let terminate = false;
process.on("SIGTERM", () => {
    terminate = true;
});

async function main(): Promise<void> {
    log("begin", { dataDir, kills: KILLS, deadline: new Date(DEADLINE).toISOString(), auto_capture: AUTO_CAPTURE, opencode: USE_OPENCODE });
    log("start", answerOf(await start()));
    log("search admission install", await installSearchAdmission());
    let served = await serving(pa);
    for (let i = 0; i < 45 && !served.includes('"admitted"'); i += 1) {
        await Bun.sleep(1_000);
        served = await serving(pa, 10_000);
    }
    log("serving", served);
    log("opencode", await reviveHarness());
    await settle(0);
    log("typed", { sessions: typed.length, error: settleError });
    const warm = beginLoad(0, false);
    await Bun.sleep(4_000);
    await warm.end();
    log("warm", { done: warm.done, failed: warm.failed, errors: warm.errors });
    await stopHarness();
    await wire.reset();
    log("stop", answerOf(await stop()));

    let number = 1;
    while (existsSync(join(out, `k${pad(number)}-before`))) number += 1;
    let pairs = 0;
    let misses = 0;
    while (pairs < KILLS && misses < 8 && !terminate && Date.now() < DEADLINE) {
        const made = await cycle(pairs + 1, number).catch((error) => {
            log(`k${pad(number)} failed`, String(error?.stack ?? error).slice(0, 600));
            return false;
        });
        if (made) pairs += 1;
        else {
            misses += 1;
            await stopHarness();
            await wire.reset();
            await stop().catch(() => undefined);
        }
        number += 1;
    }
    log("end", { pairs, misses, terminate, past_deadline: Date.now() >= DEADLINE });
}

try {
    await main();
} catch (error) {
    log("failed", String((error as Error)?.stack ?? error).slice(0, 1200));
} finally {
    await stopHarness();
    await within(Promise.resolve(harness?.mock?.stop?.()), 5_000, "mock stop").catch(() => undefined);
    await wire.reset();
    log("final stop", answerOf(await stop()));
}
process.exit(0);
