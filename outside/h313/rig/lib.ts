// lib.ts: the roads of seat h313's rig. One daemon (the tip's fixture daemon, release build) under a data root of its
// own; callers that stand where the real clients stand: the plugin's own tool and mark command through its kernel
// client (pcaller.ts, one process a caller), the gateway's tool mode and its plain mode over their standard streams
// (one `eidnara-host gateway` process a caller), and the operator's commands (`gateway --seed`, `workspace
// erase-record`), each one process a call.
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

export const REPO = resolve(import.meta.dir, "../../..");
export const BIN = process.env.H313_BIN ?? `${REPO}/target/release`;
export const HOST = `${BIN}/eidnara-host`;
export const FIXTURE = `${BIN}/examples/direct_host_fixture`;
export const SCRATCH = process.env.H313_SCRATCH ?? "";
if (SCRATCH === "") throw new Error("H313_SCRATCH names the seat's scratch directory");

export type Json = Record<string, unknown>;
export const now = (): number => Bun.nanoseconds();
export const sleep = (ms: number): Promise<void> => new Promise((done) => setTimeout(done, ms));

/** The environment of every process the rig starts: the data root and nothing of the login. */
export function envFor(root: string): Record<string, string> {
    return {
        PATH: "/opt/node/line-24/bin:/usr/bin:/bin",
        HOME: `${SCRATCH}/home`,
        XDG_CONFIG_HOME: `${SCRATCH}/cfg`,
        XDG_DATA_HOME: root,
    };
}

/** Lines of a child's standard output, handed out one at a time. */
export class Lines {
    private readonly lines: string[] = [];
    private ended = false;
    private wake: (() => void) | undefined;
    constructor(stream: ReadableStream<Uint8Array>) {
        void this.pump(stream);
    }
    private async pump(stream: ReadableStream<Uint8Array>): Promise<void> {
        const decoder = new TextDecoder();
        let rest = "";
        try {
            for await (const chunk of stream) {
                rest += decoder.decode(chunk, { stream: true });
                for (;;) {
                    const at = rest.indexOf("\n");
                    if (at < 0) break;
                    this.lines.push(rest.slice(0, at));
                    rest = rest.slice(at + 1);
                }
                this.wake?.();
            }
        } catch {
            // a killed child's pipe
        }
        this.ended = true;
        this.wake?.();
    }
    /** The next line, or null where the stream ended or `ms` passed first. */
    async next(ms: number): Promise<string | null> {
        const deadline = Date.now() + ms;
        for (;;) {
            const line = this.lines.shift();
            if (line !== undefined) return line;
            if (this.ended) return null;
            const left = deadline - Date.now();
            if (left <= 0) return null;
            await new Promise<void>((done) => {
                const timer = setTimeout(done, left);
                this.wake = () => {
                    clearTimeout(timer);
                    done();
                };
            });
            this.wake = undefined;
        }
    }
}

/** One operator command: its standard output, standard error and exit status. */
export async function command(root: string, args: string[], ms = 20_000): Promise<{ out: string; err: string; status: number | null }> {
    const child = Bun.spawn([HOST, ...args], { env: envFor(root), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const timer = setTimeout(() => child.kill("SIGKILL"), ms);
    const [out, err] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text()]);
    const status = await child.exited;
    clearTimeout(timer);
    return { out: out.trim(), err: err.trim(), status: child.signalCode === null ? status : null };
}

export const seedStatement = (project: string, write: Json): string =>
    JSON.stringify({ workspace: "ws-h313", directory: project, existing_project: true, write });
export const seedMemory = (summary: string): Json => ({
    category: "FACT",
    summary,
    rationale: "",
    source_kind: "assistant",
    lineage: "eidnara_memory",
});

/** The fixture daemon on one data root. The rig starts it, so the rig may end it. */
export class Daemon {
    private child: ReturnType<typeof Bun.spawn> | undefined;
    starts = 0;
    constructor(readonly root: string) {
        mkdirSync(root, { recursive: true, mode: 0o700 });
        mkdirSync(`${SCRATCH}/home`, { recursive: true });
        mkdirSync(`${SCRATCH}/cfg`, { recursive: true });
    }
    get connectionFile(): string {
        return `${this.root}/eidnara/run/connection.json`;
    }
    async start(): Promise<void> {
        this.starts += 1;
        const child = Bun.spawn([FIXTURE, "--state-root", this.root], {
            env: envFor(this.root),
            cwd: SCRATCH,
            stdin: "ignore",
            stdout: "pipe",
            stderr: Bun.file(`${this.root}.err`),
        });
        this.child = child;
        const lines = new Lines(child.stdout as ReadableStream<Uint8Array>);
        const ready = await lines.next(60_000);
        if (ready === null || !ready.includes('"status":"ready"')) throw new Error(`daemon not ready: ${ready}`);
        writeFileSync(`${this.root}/eidnara/portable-seeding.marker`, "");
        // A throwaway put in a workspace of its own, sent until the store behind a fresh daemon takes it.
        for (let i = 0; ; i += 1) {
            const warm = await command(this.root, ["gateway", "--seed", JSON.stringify({ workspace: "ws-warm", existing_project: false, write: { put: { name: "warm", memory: seedMemory("the warmup rule") } } })]);
            if (warm.out.includes("object_id")) break;
            if (i > 600) throw new Error(`store not ready: ${warm.err}`);
            await sleep(50);
        }
    }
    /** SIGKILL to the daemon that this rig started, and a wait until it is gone. */
    async kill(): Promise<void> {
        const child = this.child;
        if (child === undefined) return;
        child.kill("SIGKILL");
        await child.exited;
        this.child = undefined;
    }
}

/** A caller that holds the plugin's kernel client: the Pi or the OpenCode side of the memory tool and the mark command. */
export class PluginCaller {
    private child: ReturnType<typeof Bun.spawn>;
    private lines: Lines;
    private sent = 0;
    constructor(readonly root: string, connectionFile: string, readonly project: string, readonly session: string, actor: string) {
        this.child = Bun.spawn(["bun", `${import.meta.dir}/pcaller.ts`, connectionFile, project, session, actor], {
            env: { ...envFor(root), ...(process.env.H313_PLUGIN_SRC ? { H313_PLUGIN_SRC: process.env.H313_PLUGIN_SRC } : {}) },
            stdin: "pipe",
            stdout: "pipe",
            stderr: "ignore",
        });
        this.lines = new Lines(this.child.stdout as ReadableStream<Uint8Array>);
    }
    /** One request and its answer; null where no answer came within `ms` or the caller's process ended. */
    async call(request: Json, ms = 15_000): Promise<Json | null> {
        this.sent += 1;
        const id = this.sent;
        const stdin = this.child.stdin as { write(text: string): void; flush(): void };
        try {
            stdin.write(`${JSON.stringify({ id, ...request })}\n`);
            stdin.flush();
        } catch {
            return null;
        }
        for (;;) {
            const line = await this.lines.next(ms);
            if (line === null) return null;
            const answer = JSON.parse(line) as Json;
            if (answer.id === id) return answer;
        }
    }
    async close(): Promise<void> {
        this.child.kill("SIGKILL");
        await this.child.exited;
    }
}
export type Finding = { results: { key: string; revision: number; label?: string }[]; outcome: string; freshness?: string; gap?: string };

/** A caller that holds one `eidnara-host gateway` process: its tool mode ("tools") or its plain mode ("lines"). */
export class GatewayCaller {
    private child: ReturnType<typeof Bun.spawn>;
    private lines: Lines;
    private handle = "";
    private sent = 0;
    private constructor(readonly root: string, readonly mode: "tools" | "lines", bind: Json) {
        const args = mode === "tools" ? ["gateway", "--tools", JSON.stringify(bind)] : ["gateway"];
        this.child = Bun.spawn([HOST, ...args], { env: envFor(root), stdin: "pipe", stdout: "pipe", stderr: "ignore" });
        this.lines = new Lines(this.child.stdout as ReadableStream<Uint8Array>);
    }
    static async open(root: string, mode: "tools" | "lines", project: string, session: string): Promise<GatewayCaller> {
        const bind: Json = {
            request_id: "launch",
            versions: [1, 2],
            workspace: "ws-h313",
            principal: "h313",
            host_session: session,
            sources: ["memory"],
            operations: ["find", "read"],
            directory: project,
            existing_project: true,
        };
        const caller = new GatewayCaller(root, mode, bind);
        if (mode === "tools") {
            const hello = await caller.rpc("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h313", version: "0" } });
            if (hello === null) throw new Error("the tool mode did not answer initialize");
        } else {
            const bound = await caller.line({ bind });
            if (bound === null || typeof bound.handle !== "string") throw new Error(`no binding: ${JSON.stringify(bound)}`);
            caller.handle = bound.handle;
        }
        return caller;
    }
    private write(text: string): boolean {
        const stdin = this.child.stdin as { write(text: string): void; flush(): void };
        try {
            stdin.write(text);
            stdin.flush();
            return true;
        } catch {
            return false;
        }
    }
    private async rpc(method: string, params: Json, ms = 15_000): Promise<Json | null> {
        this.sent += 1;
        const id = this.sent;
        if (!this.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`)) return null;
        for (;;) {
            const line = await this.lines.next(ms);
            if (line === null) return null;
            const reply = JSON.parse(line) as Json;
            if (reply.id === id) return reply;
        }
    }
    private async line(request: Json, ms = 15_000): Promise<Json | null> {
        if (!this.write(`${JSON.stringify(request)}\n`)) return null;
        const line = await this.lines.next(ms);
        return line === null ? null : (JSON.parse(line) as Json);
    }
    /** The contract's answer to one Find or Read, whole; null where the gateway gave none. */
    private async ask(tool: "memory_find" | "memory_read", args: Json): Promise<Json | null> {
        if (this.mode === "tools") {
            const reply = await this.rpc("tools/call", { name: tool, arguments: args });
            const result = reply?.result as Json | undefined;
            return (result?.structuredContent as Json | undefined) ?? null;
        }
        this.sent += 1;
        const operation = tool === "memory_find" ? "find" : "read";
        return this.line({ [operation]: { request_id: `q-${this.sent}`, handle: this.handle, deadline_ms: 5000, ...args } });
    }
    find(query: string): Promise<Json | null> {
        return this.ask("memory_find", { query, sources: ["memory"], limit: 32 });
    }
    read(key: string, revision: number): Promise<Json | null> {
        return this.ask("memory_read", { source: "memory", key, revision });
    }
    async close(): Promise<void> {
        this.child.kill("SIGKILL");
        await this.child.exited;
    }
}
