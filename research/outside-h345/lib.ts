// Seat h345: a small driver over the repository's own e2e pieces. Research file; it enters no tree that a ticket lands.
import { type ChildProcessWithoutNullStreams, spawn, spawnSync } from "node:child_process";
import { mkdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-lifecycle/paths";
import { attachStrictJsonlReader } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/rpc-client";
import { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";

export const REPO = "/data/tsw/checkout";
const BIN_DIR = process.env.H345_BIN_DIR;
export const HOST_BIN = BIN_DIR ? join(BIN_DIR, "eidnara-host") : join(REPO, "target/debug/eidnara-host");
export const FIXTURE_BIN = BIN_DIR ? join(BIN_DIR, "direct_host_fixture") : join(REPO, "target/debug/examples/direct_host_fixture");

export type Json = Record<string, unknown>;

export async function startHost(dataDir: string, extra: Record<string, unknown> = {}): Promise<HermeticHostStack> {
    mkdirSync(dataDir, { recursive: true });
    const host = await HermeticHostStack.start({
        dataDir,
        fixtureBin: FIXTURE_BIN,
        startTimeoutMs: 180_000,
        ...extra,
    } as never);
    mkdirSync(managedSubtreePath(dataDir), { recursive: true });
    writeFileSync(join(managedSubtreePath(dataDir), "portable-seeding.marker"), "");
    return host;
}

export function gatewayEnv(dataDir: string): Record<string, string> {
    return { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: dataDir, HOME: process.env.HOME ?? "/home/tsw" };
}

export class Gateway {
    private readonly lines: string[] = [];
    private ended = false;
    private wake: (() => void) | undefined;
    stderr = "";
    private n = 0;
    handle = "";
    readonly child: ChildProcessWithoutNullStreams;

    constructor(dataDir: string, bin = HOST_BIN) {
        this.child = spawn(bin, ["gateway"], { env: gatewayEnv(dataDir) });
        attachStrictJsonlReader(this.child.stdout, (line) => {
            this.lines.push(line);
            this.wake?.();
        });
        this.child.stdout.on("end", () => {
            this.ended = true;
            this.wake?.();
        });
        this.child.stderr.on("data", (chunk: Buffer) => {
            this.stderr = (this.stderr + chunk.toString()).slice(-16384);
        });
        this.child.stdin.on("error", () => undefined);
    }

    async exchange(operation: string, body: Json): Promise<Json> {
        const request_id = `${operation}-${++this.n}`;
        this.child.stdin.write(`${JSON.stringify({ [operation]: { request_id, ...body } })}\n`);
        const answer = await this.nextLine(30_000);
        if (answer === null) throw new Error(`the gateway ended; standard error: ${this.stderr}`);
        return JSON.parse(answer) as Json;
    }

    /** Bind, sent again on the two retryable refusals. Returns the whole answer. */
    async bind(request: Json): Promise<Json> {
        let answer: Json = {};
        for (let attempt = 1; attempt <= 100; attempt++) {
            answer = await this.exchange("bind", request);
            if (typeof answer.handle === "string") {
                this.handle = answer.handle;
                return answer;
            }
            if (answer.refusal !== "daemon_unreachable" && answer.refusal !== "daemon_busy") return answer;
            await Bun.sleep(50);
        }
        return answer;
    }

    bindMapped(directory: string, workspace = "ws", principal = "p-1", host_session = "s-1"): Promise<Json> {
        return this.bind({
            versions: (process.env.H345_VERSIONS ?? "1,2").split(",").map(Number),
            workspace,
            principal,
            host_session,
            sources: ["memory"],
            operations: ["find", "read", "write"],
            directory,
            existing_project: true,
        });
    }

    put(write_id: string, summary: string): Promise<Json> {
        return this.exchange("write", {
            handle: this.handle,
            source: "memory",
            write_id,
            deadline_ms: 5000,
            put: { content: { category: "PROJECT_RULES", summary, rationale: "" } },
        });
    }

    find(query: string): Promise<Json> {
        return this.exchange("find", { handle: this.handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 });
    }

    read(key: string, revision: number): Promise<Json> {
        return this.exchange("read", { handle: this.handle, source: "memory", key, revision, deadline_ms: 5000 });
    }

    /** The summaries a Find for `query` leads to, each read whole. */
    async texts(query: string): Promise<string[]> {
        const found = await this.find(query);
        const out: string[] = [];
        for (const result of (found.results ?? []) as Json[]) {
            const read = await this.read(String(result.key), Number(result.revision));
            const content = read.content as Json | undefined;
            out.push(content ? String(content.summary) : `<${String(read.outcome ?? read.refusal)}>`);
        }
        return out.sort();
    }

    async close(): Promise<void> {
        this.child.stdin.end();
        await new Promise<void>((resolve) => {
            if (this.child.exitCode !== null) return resolve();
            const timer = setTimeout(() => {
                this.child.kill("SIGKILL");
                resolve();
            }, 10_000);
            this.child.once("exit", () => {
                clearTimeout(timer);
                resolve();
            });
        });
    }

    private async nextLine(timeoutMs: number): Promise<string | null> {
        const deadline = Date.now() + timeoutMs;
        while (this.lines.length === 0 && !this.ended) {
            const left = deadline - Date.now();
            if (left <= 0) throw new Error(`no answer line; standard error: ${this.stderr}`);
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.wake = () => {
                    clearTimeout(timer);
                    resolve();
                };
            });
            this.wake = undefined;
        }
        return this.lines.shift() ?? null;
    }
}

export function sh(command: string, cwd?: string): string {
    const run = spawnSync("sh", ["-c", command], { encoding: "utf8", cwd });
    if (run.status !== 0) throw new Error(`${command}: exit ${run.status}: ${run.stderr}`);
    return run.stdout.trim();
}

/** Device, inode and creation time of a directory, as `stat` of coreutils reads them. */
export function witness(path: string): string {
    try {
        return sh(`stat -c 'dev=%d ino=%i btime=%W' '${path}'`);
    } catch {
        return "absent";
    }
}

export function isDir(path: string): boolean {
    try {
        return statSync(path).isDirectory();
    } catch {
        return false;
    }
}

/** One seeding run, sent again while the store starts or no connection is free. Returns the receipt or the last error text. */
export function seed(dataDir: string, statement: Json, bin = HOST_BIN): { ok: boolean; receipt?: Json; stderr: string } {
    let stderr = "";
    for (let attempt = 1; attempt <= 600; attempt++) {
        const run = spawnSync(bin, ["gateway", "--seed", JSON.stringify(statement)], { encoding: "utf8", env: gatewayEnv(dataDir) });
        stderr = run.stderr;
        if (run.status === 0) return { ok: true, receipt: JSON.parse(run.stdout) as Json, stderr };
        if (!/store_starting|daemon_unreachable|daemon_busy/.test(run.stderr)) return { ok: false, stderr };
        Bun.sleepSync(200);
    }
    return { ok: false, stderr };
}

/** A project rule seeded into the project that `directory` maps to, as the host memory tool would file it. */
export function seedRule(dataDir: string, directory: string, name: string, summary: string, workspace = "ws"): { ok: boolean; receipt?: Json; stderr: string } {
    const memory = { category: "PROJECT_RULES", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" };
    return seed(dataDir, { workspace, directory, existing_project: true, write: { put: { name, memory } } });
}
