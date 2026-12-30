// The contract's gateway as a host drives it: one process, one binding, request lines in, answer lines out.
// Two forms: the lines of the contract (versions 1 and 2) and the tool mode (Model Context Protocol).
import type { ChildProcessWithoutNullStreams } from "node:child_process";
import { type Host, spawnGateway, type Ws, wsFields } from "./host";

export type Json = Record<string, unknown>;

class Lines {
    private buf = "";
    private lines: string[] = [];
    private wake: (() => void) | undefined;
    ended = false;
    stderr = "";
    constructor(readonly child: ChildProcessWithoutNullStreams) {
        child.stdout.on("data", (chunk: Buffer) => {
            this.buf += chunk.toString("utf8");
            for (let at = this.buf.indexOf("\n"); at >= 0; at = this.buf.indexOf("\n")) {
                this.lines.push(this.buf.slice(0, at));
                this.buf = this.buf.slice(at + 1);
            }
            this.wake?.();
        });
        child.stdout.on("end", () => {
            this.ended = true;
            this.wake?.();
        });
        child.stderr.on("data", (chunk: Buffer) => {
            this.stderr = (this.stderr + chunk.toString("utf8")).slice(-8000);
        });
        child.stdin.on("error", () => undefined);
    }
    send(value: unknown): void {
        this.child.stdin.write(`${JSON.stringify(value)}\n`);
    }
    async next(timeoutMs = 30000): Promise<Json> {
        const until = Date.now() + timeoutMs;
        while (this.lines.length === 0) {
            if (this.ended) throw new Error(`gateway ended; stderr: ${this.stderr}`);
            const left = until - Date.now();
            if (left <= 0) throw new Error(`no answer line; stderr: ${this.stderr}`);
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.wake = () => {
                    clearTimeout(timer);
                    resolve();
                };
            });
        }
        return JSON.parse(this.lines.shift() as string) as Json;
    }
    async close(): Promise<void> {
        this.child.stdin.end();
        await new Promise<void>((resolve) => {
            if (this.child.exitCode !== null) return resolve();
            const timer = setTimeout(() => {
                this.child.kill("SIGKILL");
                resolve();
            }, 5000);
            this.child.on("exit", () => {
                clearTimeout(timer);
                resolve();
            });
        });
    }
}

export interface BindSpec {
    ws: Ws;
    versions: number[];
    principal: string;
    sources?: string[];
    operations?: string[];
}

function bindBody(spec: BindSpec, id: string): Json {
    return {
        request_id: id,
        versions: spec.versions,
        ...wsFields(spec.ws),
        principal: spec.principal,
        host_session: `hs-${spec.principal}`,
        sources: spec.sources ?? ["memory", "host_records"],
        operations: spec.operations ?? ["find", "read"],
    };
}

export interface Session {
    version: number;
    find(query: string, sources: string[], limit: number, candidates?: unknown[]): Promise<Json>;
    read(source: string, key: string, revision: number): Promise<Json>;
    reach(entries: { source: string; ws: Ws }[]): Promise<Json>;
    close(): Promise<void>;
}

const DEADLINE_MS = 5000;

/** A gateway that speaks the contract's lines, bound once. */
export async function openLines(host: Host, spec: BindSpec): Promise<Session> {
    const io = new Lines(spawnGateway(host, []));
    let n = 0;
    let bound: Json = {};
    for (let attempt = 0; attempt < 100; attempt++) {
        io.send({ bind: bindBody(spec, `b-${attempt}`) });
        bound = await io.next();
        if (typeof bound.handle === "string") break;
        if (bound.refusal !== "daemon_unreachable" && bound.refusal !== "daemon_busy") throw new Error(`Bind refused: ${JSON.stringify(bound)}`);
        await Bun.sleep(20);
    }
    const handle = bound.handle as string;
    if (typeof handle !== "string") throw new Error(`Bind stayed refused: ${JSON.stringify(bound)}`);
    const call = async (operation: string, body: Json): Promise<Json> => {
        const request_id = `r-${++n}`;
        io.send({ [operation]: { request_id, handle, ...body } });
        const answer = await io.next();
        if (answer.request_id !== request_id) throw new Error(`answer of another request: ${JSON.stringify(answer)}`);
        return answer;
    };
    return {
        version: bound.version as number,
        find: (query, sources, limit, candidates) => call("find", { query, sources, limit, deadline_ms: DEADLINE_MS, ...(candidates ? { candidates } : {}) }),
        read: (source, key, revision) => call("read", { source, key, revision, deadline_ms: DEADLINE_MS }),
        reach: (entries) => call("reach", { sources: entries.map((entry) => ({ source: entry.source, ...wsFields(entry.ws) })) }),
        close: () => io.close(),
    };
}

/** A gateway in its tool mode: the binding is made at the launch, and each call is one tool call. */
export async function openTools(host: Host, spec: BindSpec): Promise<Session> {
    const io = new Lines(spawnGateway(host, ["--tools", JSON.stringify(bindBody(spec, "launch"))]));
    let n = 0;
    io.send({ jsonrpc: "2.0", id: 0, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h315-laws", version: "0" } } });
    const hello = await io.next();
    if (hello.error !== undefined || hello.result === undefined) throw new Error(`tool mode did not initialize: ${JSON.stringify(hello)} ${io.stderr}`);
    io.send({ jsonrpc: "2.0", method: "notifications/initialized" });
    const call = async (name: string, args: Json): Promise<Json> => {
        const id = ++n;
        io.send({ jsonrpc: "2.0", id, method: "tools/call", params: { name, arguments: args } });
        const answer = await io.next();
        if (answer.id !== id) throw new Error(`answer of another call: ${JSON.stringify(answer)}`);
        const result = answer.result as Json | undefined;
        if (!result || typeof result.structuredContent !== "object") throw new Error(`tool call gave no structured answer: ${JSON.stringify(answer).slice(0, 600)}`);
        return result.structuredContent as Json;
    };
    return {
        version: Math.max(...spec.versions),
        find: (query, sources, limit, candidates) => {
            if (candidates) throw new Error("the tool mode takes no candidates");
            return call("memory_find", { query, sources, limit });
        },
        read: (source, key, revision) => call("memory_read", { source, key, revision }),
        reach: () => Promise.reject(new Error("the tool mode sends no reach")),
        close: () => io.close(),
    };
}
