// Outside seat h499 (explore, fields): the rig. One daemon of the build under test on a data root of its own,
// gateways as child processes that speak the contract's JSON lines, and the instants of each line on one clock.
//
// Adapted from `research-outside/h478-result-set/rig.ts` of the outside seat h478 (branch
// `eid-outside/eid-1/outside-h478-fields`): the start of a daemon on a development payload and the line-by-line
// gateway are its; the instants of a call, a host session for each gateway and the `basis` of a write are this seat's.
//
// The build is `eidnara-host` made with `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release -p daemon
// --bin eidnara-host --locked`: the release profile's optimization with debug assertions on, which takes a
// development payload (what `crates/daemon/tests/portable_build.rs` starts). With `H499_PAYLOAD_DIR` and
// `H499_PAYLOAD_DIGEST` the rig starts the production payload they name, which a plain release build takes. No model
// call and no harness take part.
import { spawn, spawnSync, type ChildProcessWithoutNullStreams } from "node:child_process";
import { mkdirSync, writeFileSync, chmodSync, rmSync, existsSync } from "node:fs";
import { join } from "node:path";

export const HOST = process.env.H499_HOST ?? "";
export const SCRATCH = process.env.H499_SCRATCH ?? "";
if (HOST === "") throw new Error("H499_HOST names the build's eidnara-host");
if (SCRATCH === "") throw new Error("H499_SCRATCH names the seat's scratch directory");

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
function payloadDir(): string {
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

/** Starts a daemon on a new data root named `name` under the scratch and returns the root. */
export function startDaemon(name: string): string {
    const root = join(SCRATCH, name);
    if (Buffer.byteLength(root) > 84) throw new Error(`the data root's path is over 84 bytes: ${root}`);
    for (const dir of [join(SCRATCH, "home"), join(SCRATCH, "config")]) mkdirSync(dir, { recursive: true });
    mkdirSync(root, { mode: 0o700 });
    const [dir, digest] = [process.env.H499_PAYLOAD_DIR, process.env.H499_PAYLOAD_DIGEST];
    const payload = dir && digest ? [dir, "--payload-manifest-digest", digest] : [payloadDir()];
    const started = host(root, ["start", "--payload-dir", ...payload]);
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
    /** `performance.now()` at the write of the request line and at the read of the answer line. */
    sentAt: number;
    answeredAt: number;
    ms: number;
}

export interface Pair {
    key: string;
    revision: number;
}

let gateways = 0;

export class Gateway {
    private proc: ChildProcessWithoutNullStreams;
    private buffer = "";
    private waiting = new Map<string, (line: string) => void>();
    private count = 0;
    private writes = 0;
    readonly name = `g${++gateways}`;
    handle = "";
    log: string[] = [];
    ended: Promise<number | null>;

    constructor(root: string) {
        this.proc = spawn(HOST, ["gateway"], { env: envOf(root), stdio: ["pipe", "pipe", "pipe"] });
        this.proc.stdout.setEncoding("utf8");
        this.proc.stdout.on("data", (chunk: string) => {
            const at0 = performance.now();
            this.buffer += chunk;
            let at: number;
            while ((at = this.buffer.indexOf("\n")) >= 0) {
                const line = this.buffer.slice(0, at);
                this.buffer = this.buffer.slice(at + 1);
                const id = JSON.parse(line).request_id as string;
                const taker = this.waiting.get(id);
                this.waiting.delete(id);
                if (taker) taker(`${at0}\t${line}`);
            }
        });
        this.proc.stderr.setEncoding("utf8");
        this.proc.stderr.on("data", (chunk: string) => this.log.push(chunk));
        this.ended = new Promise((done) => this.proc.on("exit", (code) => done(code)));
    }

    /** Sends one request line and waits for its answer. */
    call(operation: string, body: Record<string, unknown>): Promise<Called> {
        const id = `${this.name}-${operation[0]}${++this.count}`;
        const line = JSON.stringify({ [operation]: { request_id: id, ...body } }) + "\n";
        return new Promise((done) => {
            let sentAt = 0;
            this.waiting.set(id, (stamped) => {
                const tab = stamped.indexOf("\t");
                const answeredAt = Number(stamped.slice(0, tab));
                const answer = stamped.slice(tab + 1);
                done({ answer: JSON.parse(answer), line: answer, sentAt, answeredAt, ms: answeredAt - sentAt });
            });
            sentAt = performance.now();
            this.proc.stdin.write(line);
        });
    }

    async bind(workspace: string, principal: string, operations = ["find", "read", "write"]): Promise<any> {
        const bound = await this.call("bind", {
            versions: [1, 2],
            workspace,
            principal,
            host_session: `s-${this.name}-${process.pid}`,
            sources: ["memory"],
            operations,
        });
        if (typeof bound.answer.handle !== "string") throw new Error(`bind: ${JSON.stringify(bound.answer)}`);
        this.handle = bound.answer.handle;
        return bound.answer;
    }

    find(query: string, limit: number): Promise<Called> {
        return this.call("find", { handle: this.handle, query, sources: ["memory"], limit, deadline_ms: 5000 });
    }

    read(key: string, revision: number): Promise<Called> {
        return this.call("read", { handle: this.handle, source: "memory", key, revision, deadline_ms: 5000 });
    }

    /** A `write`; `basis`, where given, is the prototype's member: the pairs the write was made from. */
    write(form: Record<string, unknown>, basis?: Pair[]): Promise<Called> {
        const write_id = `w-${process.pid}-${this.name}-${++this.writes}-${Math.random().toString(16).slice(2)}`;
        const more = basis === undefined ? {} : { basis };
        return this.call("write", { handle: this.handle, source: "memory", write_id, deadline_ms: 5000, ...more, ...form });
    }

    put(summary: string, basis?: Pair[]): Promise<Called> {
        return this.write({ put: { content: { category: "FACT", summary, rationale: "" } } }, basis);
    }

    correct(key: string, revision: number, summary: string, basis?: Pair[]): Promise<Called> {
        return this.write({ correct: { key, revision, content: { category: "FACT", summary, rationale: "" } } }, basis);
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
export async function bound(root: string, workspace: string, principal: string): Promise<Gateway> {
    const gateway = new Gateway(root);
    await gateway.bind(workspace, principal);
    return gateway;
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

export function quantile(values: number[], q: number): number {
    const sorted = [...values].sort((a, b) => a - b);
    if (sorted.length === 0) return NaN;
    const at = Math.min(sorted.length - 1, Math.max(0, Math.ceil(q * sorted.length) - 1));
    return sorted[at];
}

export const median = (values: number[]): number => quantile(values, 0.5);

export const sleep = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

/** Waits `ms` milliseconds on the event loop's clock without a timer's 1 ms floor. */
export async function spin(ms: number): Promise<void> {
    const until = performance.now() + ms;
    while (performance.now() < until) await new Promise<void>((done) => setImmediate(done));
}

/** A generator of numbers in [0, 1) from a seed (mulberry32), so a run's instants can be made again. */
export function seeded(seed: number): () => number {
    let state = seed >>> 0;
    return () => {
        state = (state + 0x6d2b79f5) >>> 0;
        let t = state;
        t = Math.imul(t ^ (t >>> 15), t | 1);
        t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}
