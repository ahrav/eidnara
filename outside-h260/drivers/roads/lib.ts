// Start and stop a daemon on a data root of its own; copy the stopped root.
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { dialDaemon } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/dial";
import { payloadManifestDigest } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { KernelClient, type KernelTransport, deriveObjectId, sha256Hex } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/kernel-client/client";
import { EIDNARA_MEMORY_ACTOR, executeEidnaraMemory } from "/data/tsw/checkout/packages/opencode-plugin/src/tools/eidnara-memory/execute";

export const R = "/data/tsw/tmp/h260.FVfAD5/r";
export const OUT = join(R, "out");
export const TIP_PAYLOAD = "/data/tsw/checkout/packages/host-linux-x64-gnu";
export const BIN_PATH = "/opt/node/line-24/bin:/usr/bin:/bin";

export const log = (name: string, value: unknown): void =>
    console.log(`${new Date().toISOString()} ${name}: ${typeof value === "string" ? value : JSON.stringify(value)}`);

export interface Root {
    short: string;
    base: string;
    dataDir: string;
    cfg: string;
    env: Record<string, string>;
    connectionFile: string;
    payload: string;
}

/** Each daemon uses a separate home, configuration, cache, temporary directory, and data root under `<R>/<short>`. */
export function mkRoot(short: string, config?: Record<string, unknown>, payload = TIP_PAYLOAD): Root {
    const base = join(R, short);
    const dataDir = join(base, "d");
    const cfg = join(base, "cfg");
    for (const dir of [dataDir, cfg, join(cfg, "eidnara"), join(base, "home"), join(base, "cache"), join(base, "tmp")])
        mkdirSync(dir, { recursive: true, mode: 0o700 });
    if (Buffer.byteLength(dataDir) > 84) throw new Error(`data root over 84 bytes: ${dataDir}`);
    if (config) writeFileSync(join(cfg, "eidnara", "eidnara.jsonc"), JSON.stringify(config), { mode: 0o600 });
    const env = {
        PATH: BIN_PATH,
        XDG_DATA_HOME: dataDir,
        XDG_CONFIG_HOME: cfg,
        XDG_CACHE_HOME: join(base, "cache"),
        HOME: join(base, "home"),
        TMPDIR: join(base, "tmp"),
    };
    return { short, base, dataDir, cfg, env, connectionFile: join(dataDir, "eidnara/run/connection.json"), payload };
}

/** Runs the launcher of `payload` under the root's environment. */
export function launch(root: Root, args: string[], payload = root.payload, timeout = 300_000) {
    const result = spawnSync(join(payload, "payload/bin/eidnara-host"), args, { encoding: "utf8", env: root.env, timeout });
    return { status: result.status, stdout: (result.stdout ?? "").trim(), stderr: (result.stderr ?? "").trim() };
}

export function start(root: Root, payload = root.payload): void {
    const started = launch(root, ["start", "--payload-dir", payload, "--payload-manifest-digest", payloadManifestDigest(payload)], payload);
    log(`${root.short} start`, `exit ${started.status} ${started.stdout.slice(0, 300)} ${started.stderr.slice(0, 300)}`);
    if (started.status !== 0 || !started.stdout.includes('"ok":true')) throw new Error(`${root.short}: the daemon did not start`);
}

/** Runs the launcher's `stop`, repeats it while it answers `lifecycle_busy`, then polls `status` until it reads stopped. */
export async function stop(root: Root, payload = root.payload): Promise<void> {
    let stopped = launch(root, ["stop"], payload);
    for (let i = 0; i < 120 && stopped.stdout.includes('"reason":"lifecycle_busy"'); i += 1) {
        await Bun.sleep(500);
        stopped = launch(root, ["stop"], payload);
    }
    log(`${root.short} stop`, `exit ${stopped.status} ${stopped.stdout.slice(0, 300)} ${stopped.stderr.slice(0, 200)}`);
    if (stopped.status !== 0) throw new Error(`${root.short}: stop failed`);
    for (let i = 0; i < 120; i += 1) {
        const status = launch(root, ["status"], payload);
        if (/stopped/.test(status.stdout)) {
            log(`${root.short} status`, status.stdout.slice(0, 300));
            return;
        }
        await Bun.sleep(500);
    }
    throw new Error(`${root.short}: status did not read stopped`);
}

/** Copies a stopped root with `cp -a DATAROOT/. OUT/<name>/` and appends one line to `roots.jsonl`. */
export function deliver(root: Root, name: string, what: string, counts: Record<string, unknown> = {}): string {
    const target = join(OUT, name);
    if (existsSync(target)) throw new Error(`${target} exists`);
    mkdirSync(target, { recursive: true, mode: 0o700 });
    const copied = spawnSync("cp", ["-a", `${root.dataDir}/.`, `${target}/`], { encoding: "utf8" });
    if (copied.status !== 0) throw new Error(`cp -a failed: ${copied.stderr.slice(0, 300)}`);
    const size = spawnSync("du", ["-sb", target], { encoding: "utf8" }).stdout.split("\t")[0];
    const line = { name, path: target, source_root: root.dataDir, what, bytes: Number(size), at: new Date().toISOString(), ...counts };
    appendFileSync(join(OUT, "roots.jsonl"), `${JSON.stringify(line)}\n`);
    log(`delivered ${name}`, line);
    return target;
}

/** Runs `git init` in `dir` so that the directory is a repository of its own. */
export function mkRepo(dir: string): string {
    if (!existsSync(join(dir, ".git"))) {
        mkdirSync(dir, { recursive: true });
        spawnSync("git", ["init", "-q", dir], { env: { PATH: BIN_PATH, HOME: join(R, "home"), GIT_CONFIG_NOSYSTEM: "1" } });
    }
    return dir;
}

export interface Wire {
    sessionId: string;
    projectRoot: string;
    kernel: KernelClient;
    /** Sends one raw body on the route, with `session_id` set. */
    raw(body: Record<string, unknown>, timeoutMs?: number): Promise<any>;
    memory(action: "create" | "revise" | "archive", toolCallId: string, args: Record<string, unknown>): Promise<string>;
    objectId(toolCallId: string): string;
    close(): Promise<void>;
}

/** Opens one connection and one Context route for `sessionId` of `projectRoot`, and a `KernelClient` over that route. */
export async function openWire(root: Root, projectRoot: string, sessionId: string, harness = "opencode"): Promise<Wire> {
    const identity = { project_root: projectRoot, harness, session: sessionId };
    const client = await dialDaemon({ connectionFile: root.connectionFile, identity, targetKind: "tool_provider" } as any);
    const open = () => client.routeOpen({ kind: "tool_provider", module_id: "context" } as any, identity as any);
    let route = await open();
    const transport: KernelTransport = {
        connectionFileExists: () => existsSync(root.connectionFile),
        call: ({ body, timeoutMs, signal }) => client.request(route, body, { timeoutMs, signal } as any),
        ensureRoute: async () => {
            route = await open();
        },
    };
    const kernel = new KernelClient({ transport, enabled: true, sessionId, projectRoot, defaultDeadlineMs: 60_000 });
    return {
        sessionId,
        projectRoot,
        kernel,
        raw: (body, timeoutMs = 60_000) => client.request(route, { ...body, session_id: sessionId }, { timeoutMs } as any),
        memory: (action, toolCallId, args) =>
            executeEidnaraMemory({
                client: kernel,
                args: { ...args, action } as any,
                action,
                identity: { sessionId, toolCallId },
                actor: EIDNARA_MEMORY_ACTOR,
                disputeAdmitted: false,
            }).catch((error: unknown) => `Error: thrown ${String(error).slice(0, 300)}`),
        objectId: (toolCallId) => deriveObjectId("mem", sha256Hex(projectRoot), sessionId, toolCallId, "mem", "0"),
        close: async () => {
            await client.closeRoute(route).catch(() => undefined);
            await client.closeAsync().catch(() => undefined);
        },
    };
}

const NOUNS = ["pellam queue", "corvane ledger", "brindle export", "tamsin archive", "ostrel cache", "wendry index", "halvern relay", "quillon batch", "sorrel gateway", "maddox buffer", "tolven shard", "yarrow mirror"];
const VERBS = ["drains", "rotates", "compacts", "refreshes", "seals", "reloads", "settles", "rebalances"];
const TIMES = ["at six", "at noon", "on Tuesdays", "after each deploy", "before the nightly run", "every third hour", "on the first of the month", "when the bell test passes"];
export const CATEGORIES = ["PROJECT_RULES", "ARCHITECTURE", "CONSTRAINTS", "CONFIG_VALUES", "NAMING"] as const;

/** A made-up text for memory `i` of the root `tag`; each `i` gives another text. */
export function text(tag: string, i: number, corrected = false): string {
    const n = String(i).padStart(5, "0");
    const noun = NOUNS[i % NOUNS.length];
    const verb = VERBS[Math.floor(i / NOUNS.length) % VERBS.length];
    const time = TIMES[Math.floor(i / (NOUNS.length * VERBS.length)) % TIMES.length];
    return corrected
        ? `h260 ${tag} rule ${n} corrected: the ${noun} ${verb} ${time}, and its owner signs entry ${i * 7 + 3}`
        : `h260 ${tag} rule ${n}: the ${noun} ${verb} ${time}`;
}

/** Runs `jobs` with at most `width` in flight; returns the answers in order. */
export async function pool<T>(width: number, jobs: (() => Promise<T>)[]): Promise<T[]> {
    const out: T[] = new Array(jobs.length);
    let next = 0;
    await Promise.all(
        Array.from({ length: Math.min(width, jobs.length) }, async () => {
            for (;;) {
                const at = next;
                next += 1;
                if (at >= jobs.length) return;
                out[at] = await (jobs[at] as () => Promise<T>)();
            }
        }),
    );
    return out;
}

export interface Written {
    i: number;
    workspace: string;
    session: string;
    id: string;
    corrected?: string;
    retired?: boolean;
}

/**
 * Creates memories `from`..`to - 1` under the tag, memory i on wire i % wires.length, then revises those that `fix`
 * names and archives those that `retire` names. Each wire sends one request at a time.
 */
export async function writeMemories(
    wires: Wire[],
    tag: string,
    from: number,
    to: number,
    fix: (i: number) => boolean,
    retire: (i: number) => boolean,
): Promise<{ rows: Written[]; errors: string[] }> {
    const rows: Written[] = [];
    const errors: string[] = [];
    const good = (answer: string, what: string): boolean => {
        if (/"outcome":"(applied|already applied)"/.test(answer)) return true;
        errors.push(`${what}: ${answer.slice(0, 300)}`);
        return false;
    };
    await Promise.all(
        wires.map(async (wire, at) => {
            const mine: Written[] = [];
            for (let i = from; i < to; i += 1) {
                if (i % wires.length !== at) continue;
                const call = `call_${tag}_${i}`;
                const answer = await wire.memory("create", call, { category: CATEGORIES[i % CATEGORIES.length], content: text(tag, i) });
                if (good(answer, `create ${i}`)) mine.push({ i, workspace: wire.projectRoot, session: wire.sessionId, id: writtenId(answer) ?? wire.objectId(call) });
            }
            for (const row of mine) {
                if (fix(row.i)) {
                    const call = `call_${tag}_${row.i}_fix`;
                    const answer = await wire.memory("revise", call, { objectId: row.id, content: text(tag, row.i, true) });
                    if (good(answer, `revise ${row.i}`)) row.corrected = writtenId(answer) ?? wire.objectId(call);
                } else if (retire(row.i)) {
                    const answer = await wire.memory("archive", `call_${tag}_${row.i}_retire`, { objectId: row.id, reason: "h260 retired by the driver" });
                    if (good(answer, `archive ${row.i}`)) row.retired = true;
                }
            }
            rows.push(...mine);
        }),
    );
    rows.sort((a, b) => a.i - b.i);
    return { rows, errors };
}

/** Counts of a list of written memories. */
export function tallyOf(rows: Written[]): { created: number; corrected: number; retired: number } {
    return { created: rows.length, corrected: rows.filter((row) => row.corrected).length, retired: rows.filter((row) => row.retired).length };
}

/** Polls an ungated `kernel.read` on the wire until it answers `available`, which a store that is still opening does not. */
export async function ready(wire: Wire, timeoutMs = 180_000): Promise<void> {
    const deadline = Date.now() + timeoutMs;
    let last: unknown;
    while (Date.now() < deadline) {
        const read = await wire.kernel.read({ surface: "explicit_search", gated: false });
        last = read.state;
        if (read.state.kind === "available") return;
        await Bun.sleep(250);
    }
    throw new Error(`the kernel store did not open: ${JSON.stringify(last)}`);
}

/** The `objectId` member of a write's answer, which names the memory the write stored. */
export function writtenId(answer: string): string | undefined {
    try {
        const id = JSON.parse(answer).objectId;
        return typeof id === "string" ? id : undefined;
    } catch {
        return undefined;
    }
}
