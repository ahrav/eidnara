// Rig of the outside seat h338: drives a staged release build of eidnara-host under data roots of the seat's own.
// Everything runs through rig/host.sh, which clears the environment and names the seat's own HOME and configuration directory.
import { mkdirSync, rmSync, writeFileSync, existsSync, readFileSync } from "node:fs";

export const SCR = "/data/tsw/tmp/h338.uGLxpp";
export const HOST = `${SCR}/rig/host.sh`;
export const BUILD = process.env.H338_BUILD ?? "build";
export const DIGEST = readFileSync(`${SCR}/rig/digest-${BUILD}.txt`, "utf8").trim();
export const WORDS = "quorvane zintrel mavrick";

export async function host(root: string, args: string[]): Promise<{ code: number; out: string; err: string }> {
    const proc = Bun.spawn([HOST, root, ...args], { stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [out, err, code] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
    return { code, out, err };
}

export async function startDaemon(root: string, fresh = true): Promise<void> {
    if (fresh) {
        rmSync(`${SCR}/${root}`, { recursive: true, force: true });
        mkdirSync(`${SCR}/${root}`, { mode: 0o700 });
    }
    const started = await host(root, ["start", "--payload-dir", `${SCR}/${BUILD}`, "--payload-manifest-digest", DIGEST]);
    if (started.code !== 0 || !started.out.includes('"state":"running"')) throw new Error(`start ${root}: ${started.out} ${started.err}`);
    writeFileSync(`${SCR}/${root}/eidnara/portable-seeding.marker`, "");
}

export async function stopDaemon(root: string, remove = false): Promise<void> {
    for (let i = 0; i < 60; i++) {
        const stopped = await host(root, ["stop"]);
        if (stopped.out.includes('"ok":true')) break;
        await Bun.sleep(500);
    }
    if (remove) rmSync(`${SCR}/${root}`, { recursive: true, force: true });
}

export interface Pair { object_id: string; revision: number }

export async function seed(root: string, statement: unknown): Promise<Pair> {
    for (let i = 0; i < 200; i++) {
        const ran = await host(root, ["gateway", "--seed", JSON.stringify(statement)]);
        if (ran.code === 0) return JSON.parse(ran.out) as Pair;
        if (!ran.err.includes("store_starting")) throw new Error(`seed: ${ran.err}`);
        await Bun.sleep(100);
    }
    throw new Error("seed: the store did not start");
}

export async function seedMany(root: string, statements: unknown[], concurrency = 12): Promise<Pair[]> {
    const pairs: Pair[] = new Array(statements.length);
    let next = 0;
    const worker = async () => {
        while (next < statements.length) {
            const mine = next++;
            pairs[mine] = await seed(root, statements[mine]);
        }
    };
    await Promise.all(Array.from({ length: concurrency }, worker));
    return pairs;
}

export function memory(summary: string, category = "DECISION", source_kind = "assistant") {
    return { category, summary, rationale: "", source_kind, lineage: "eidnara_memory" };
}

export function put(workspace: string, name: string, summary: string, own?: string, category = "DECISION") {
    const statement: Record<string, unknown> = { workspace, existing_project: false, write: { put: { name, memory: memory(summary, category, own ? "user" : "assistant") } } };
    if (own) Object.assign(statement, { author: own, own: true });
    return statement;
}

/** One process that reads lines on standard input and writes one answer line for each. */
export class Lines {
    proc: ReturnType<typeof Bun.spawn>;
    private buffer = "";
    private lines: string[] = [];
    private waiting: ((line: string | null) => void)[] = [];
    private ended = false;
    stderr: Promise<string>;
    constructor(root: string, args: string[]) {
        this.proc = Bun.spawn([HOST, root, ...args], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
        this.stderr = new Response(this.proc.stderr as ReadableStream).text();
        void this.pump();
    }
    private async pump() {
        const decoder = new TextDecoder();
        for await (const chunk of this.proc.stdout as ReadableStream<Uint8Array>) {
            this.buffer += decoder.decode(chunk, { stream: true });
            let at: number;
            while ((at = this.buffer.indexOf("\n")) >= 0) {
                const line = this.buffer.slice(0, at);
                this.buffer = this.buffer.slice(at + 1);
                const taker = this.waiting.shift();
                if (taker) taker(line); else this.lines.push(line);
            }
        }
        this.ended = true;
        for (const taker of this.waiting.splice(0)) taker(null);
    }
    write(value: unknown) {
        const stdin = this.proc.stdin as import("bun").FileSink;
        stdin.write(`${JSON.stringify(value)}\n`);
        stdin.flush();
    }
    line(): Promise<string | null> {
        const have = this.lines.shift();
        if (have !== undefined) return Promise.resolve(have);
        if (this.ended) return Promise.resolve(null);
        return new Promise((resolve) => this.waiting.push(resolve));
    }
    /** Writes one line and reads one: the answer and the wall time between the two, in milliseconds. */
    async exchange(value: unknown): Promise<{ answer: any; ms: number }> {
        const from = performance.now();
        this.write(value);
        const line = await this.line();
        const ms = performance.now() - from;
        if (line === null) throw new Error(`the output ended: ${await this.stderr}`);
        return { answer: JSON.parse(line), ms };
    }
    async close(): Promise<number> {
        (this.proc.stdin as import("bun").FileSink).end();
        return await this.proc.exited;
    }
}

/** A gateway in line mode with one binding of version 2. */
export class Gateway extends Lines {
    handle = "";
    private n = 0;
    static async bound(root: string, workspace: string, principal: string, sources: string[], reach: { source: string; workspace: string }[], args: string[] = []): Promise<Gateway> {
        const gateway = new Gateway(root, ["gateway", ...args]);
        const bind = { bind: { request_id: "b", versions: [2], workspace, principal, host_session: `s-${principal}`, sources, operations: ["find", "read", "reach", "end"] } };
        const { answer } = await gateway.exchange(bind);
        if (typeof answer.handle !== "string") throw new Error(`bind: ${JSON.stringify(answer)}`);
        gateway.handle = answer.handle;
        if (reach.length > 0) {
            const reached = await gateway.exchange({ reach: { request_id: "r", handle: gateway.handle, sources: reach } });
            if (reached.answer.outcome !== "reached") throw new Error(`reach: ${JSON.stringify(reached.answer)}`);
        }
        return gateway;
    }
    find(query: string, sources: string[], limit: number, deadline_ms: number, candidates?: unknown[]) {
        const body: Record<string, unknown> = { request_id: `f${++this.n}`, handle: this.handle, query, sources, limit, deadline_ms };
        if (candidates) body.candidates = candidates;
        return this.exchange({ find: body });
    }
    read(source: string, key: string, revision: number, deadline_ms = 5000) {
        return this.exchange({ read: { request_id: `g${++this.n}`, handle: this.handle, source, key, revision, deadline_ms } });
    }
    end(source?: string) {
        const body: Record<string, unknown> = { request_id: `e${++this.n}`, handle: this.handle };
        if (source) body.source = source;
        return this.exchange({ end: body });
    }
}

/** A gateway in tool mode, spoken to in the Model Context Protocol's lines. */
export class Tools extends Lines {
    private n = 0;
    static async launched(root: string, bind: Record<string, unknown>, args: string[] = []): Promise<Tools> {
        const tools = new Tools(root, ["gateway", "--tools", JSON.stringify(bind), ...args]);
        const hello = await tools.exchange({ jsonrpc: "2.0", id: 0, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h338", version: "0" } } });
        if (!hello.answer.result) throw new Error(`initialize: ${JSON.stringify(hello.answer)}`);
        tools.write({ jsonrpc: "2.0", method: "notifications/initialized" });
        return tools;
    }
    async find(query: string, sources: string[], limit: number): Promise<{ answer: any; ms: number; raw: any }> {
        const { answer, ms } = await this.exchange({ jsonrpc: "2.0", id: ++this.n, method: "tools/call", params: { name: "memory_find", arguments: { query, sources, limit } } });
        return { answer: answer.result?.structuredContent ?? answer, ms, raw: answer };
    }
}

export function median(values: number[]): number {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.floor(sorted.length / 2)];
}

export function fmt(ms: number): string {
    return ms < 10 ? ms.toFixed(2) : ms.toFixed(1);
}

export { existsSync };
