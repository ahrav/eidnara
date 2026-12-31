// Outside seat h478 (explore, fields): the rig. One daemon of the build under test on a data root of its own,
// gateways as child processes that speak the contract's JSON lines, and the byte and time account of each line.
//
// The build is this checkout's `eidnara-host`, made with `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build
// --release -p daemon --bin eidnara-host --locked`: the release profile's optimization with debug assertions on,
// since a development payload (what the crate's own `portable_build` tests start) is taken by such a build alone
// and the production payload's inputs are not to be had on this host.
import { spawn, spawnSync, type ChildProcessWithoutNullStreams } from "node:child_process";
import { mkdirSync, writeFileSync, chmodSync, rmSync, existsSync } from "node:fs";
import { join } from "node:path";

export const HOST = process.env.H478_HOST ?? "/data/tsw/checkout/target/release/eidnara-host";
export const SCRATCH = process.env.H478_SCRATCH ?? "";
if (SCRATCH === "") throw new Error("H478_SCRATCH names the seat's scratch directory");

/** The environment of every process the rig starts: a home and a configuration directory of the seat's own. */
export function envOf(root: string): Record<string, string> {
    return {
        HOME: join(SCRATCH, "home"),
        XDG_CONFIG_HOME: join(SCRATCH, "config"),
        XDG_DATA_HOME: root,
        PATH: "/usr/bin:/bin",
        EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
        EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
    };
}

/** A development payload, as `crates/daemon/tests/portable_build.rs` lays one out. */
export function payloadDir(): string {
    const dir = join(SCRATCH, "payload");
    if (!existsSync(join(dir, "bin/tool"))) {
        mkdirSync(join(dir, "bin"), { recursive: true });
        writeFileSync(join(dir, "bin/tool"), "#dev-binary-bytes");
        chmodSync(join(dir, "bin/tool"), 0o700);
        writeFileSync(join(dir, "notices.txt"), "dev notices");
    }
    return dir;
}

export function host(root: string, args: string[]): { status: number | null; out: string; err: string } {
    const run = spawnSync(HOST, args, { env: envOf(root), stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" });
    return { status: run.status, out: run.stdout, err: run.stderr };
}

/**
 * The arguments of a start: a development payload, or with `H478_PAYLOAD_DIR` and `H478_PAYLOAD_DIGEST` the production
 * payload they name, which a plain release build takes.
 */
export function startArgs(): string[] {
    const [dir, digest] = [process.env.H478_PAYLOAD_DIR, process.env.H478_PAYLOAD_DIGEST];
    if (dir && digest) return ["start", "--payload-dir", dir, "--payload-manifest-digest", digest];
    return ["start", "--payload-dir", payloadDir()];
}

/** Starts a daemon on a new data root named `name` under the scratch and returns the root. */
export function startDaemon(name: string): string {
    const root = join(SCRATCH, name);
    for (const dir of [join(SCRATCH, "home"), join(SCRATCH, "config")]) mkdirSync(dir, { recursive: true });
    mkdirSync(root, { mode: 0o700 });
    const started = host(root, startArgs());
    if (started.status !== 0) throw new Error(`start failed: ${started.out} ${started.err}`);
    return root;
}

/** Stops the daemon of `root` and removes the root. */
export function endDaemon(root: string, keep = false): void {
    const stopped = host(root, ["stop"]);
    if (stopped.status !== 0) console.error(`stop: ${stopped.out} ${stopped.err}`);
    if (!keep) rmSync(root, { recursive: true, force: true });
}

export interface Called {
    answer: any;
    /** The answer's line as the gateway wrote it, without its line feed. */
    line: string;
    /** Milliseconds from the write of the request line to the read of the answer line. */
    ms: number;
    /** Bytes of the request line and of the answer line, each with its line feed. */
    sent: number;
    received: number;
}

export class Gateway {
    private proc: ChildProcessWithoutNullStreams;
    private buffer = "";
    private waiting = new Map<string, (line: string) => void>();
    private count = 0;
    handle = "";
    log: string[] = [];
    ended: Promise<number | null>;

    constructor(root: string, args: string[] = []) {
        this.proc = spawn(HOST, ["gateway", ...args], { env: envOf(root), stdio: ["pipe", "pipe", "pipe"] });
        this.proc.stdout.setEncoding("utf8");
        this.proc.stdout.on("data", (chunk: string) => {
            this.buffer += chunk;
            let at: number;
            while ((at = this.buffer.indexOf("\n")) >= 0) {
                const line = this.buffer.slice(0, at);
                this.buffer = this.buffer.slice(at + 1);
                const id = JSON.parse(line).request_id as string;
                const taker = this.waiting.get(id);
                this.waiting.delete(id);
                if (taker) taker(line);
            }
        });
        this.proc.stderr.setEncoding("utf8");
        this.proc.stderr.on("data", (chunk: string) => this.log.push(chunk));
        this.ended = new Promise((done) => this.proc.on("exit", (code) => done(code)));
    }

    /** Sends one request line and waits for its answer. */
    call(operation: string, body: Record<string, unknown>): Promise<Called> {
        const id = `${operation[0]}${++this.count}`;
        const line = JSON.stringify({ [operation]: { request_id: id, ...body } }) + "\n";
        return new Promise((done) => {
            const began = performance.now();
            this.waiting.set(id, (answer) => {
                const ms = performance.now() - began;
                done({
                    answer: JSON.parse(answer),
                    line: answer,
                    ms,
                    sent: Buffer.byteLength(line),
                    received: Buffer.byteLength(answer) + 1,
                });
            });
            this.proc.stdin.write(line);
        });
    }

    async bind(
        workspace: string,
        principal: string,
        operations = ["find", "read", "write"],
        more: Record<string, unknown> = {},
    ): Promise<any> {
        const bound = await this.call("bind", {
            versions: [1, 2],
            workspace,
            principal,
            host_session: `s-${workspace}-${principal}`,
            sources: ["memory"],
            operations,
            ...more,
        });
        if (typeof bound.answer.handle !== "string") throw new Error(`bind: ${JSON.stringify(bound.answer)}`);
        this.handle = bound.answer.handle;
        return bound.answer;
    }

    find(query: string, limit: number, more: Record<string, unknown> = {}): Promise<Called> {
        return this.call("find", { handle: this.handle, query, sources: ["memory"], limit, deadline_ms: 5000, ...more });
    }

    read(key: string, revision: number): Promise<Called> {
        return this.call("read", { handle: this.handle, source: "memory", key, revision, deadline_ms: 5000 });
    }

    private writes = 0;
    write(form: Record<string, unknown>): Promise<Called> {
        const write_id = `w-${process.pid}-${Date.now()}-${++this.writes}-${Math.random().toString(16).slice(2)}`;
        return this.call("write", { handle: this.handle, source: "memory", write_id, deadline_ms: 5000, ...form });
    }

    put(summary: string, category = "FACT", rationale = ""): Promise<Called> {
        return this.write({ put: { content: { category, summary, rationale } } });
    }

    correct(key: string, revision: number, summary: string, category = "FACT", rationale = ""): Promise<Called> {
        return this.write({ correct: { key, revision, content: { category, summary, rationale } } });
    }

    retire(key: string, revision: number): Promise<Called> {
        return this.write({ retire: { key, revision } });
    }

    async close(): Promise<number | null> {
        this.proc.stdin.end();
        return this.ended;
    }
}

/** A bound gateway on `root`. */
export async function bound(
    root: string,
    workspace: string,
    principal: string,
    args: string[] = [],
    more: Record<string, unknown> = {},
): Promise<Gateway> {
    const gateway = new Gateway(root, args);
    await gateway.bind(workspace, principal, ["find", "read", "write"], more);
    return gateway;
}

export function median(values: number[]): number {
    const sorted = [...values].sort((a, b) => a - b);
    const mid = sorted.length >> 1;
    return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

/** Starts a daemon as [`startDaemon`] does and waits until its store takes a write, in a workspace of the wait's own. */
export async function startedDaemon(name: string): Promise<string> {
    const root = startDaemon(name);
    const gateway = await bound(root, "ws-ready", "p-ready");
    for (let tries = 0; tries < 600; tries++) {
        const put = await gateway.put("the store takes a write");
        if (put.answer.outcome === "written") {
            await gateway.close();
            return root;
        }
        await new Promise((done) => setTimeout(done, 200));
    }
    throw new Error("the store took no write within 120 s");
}
