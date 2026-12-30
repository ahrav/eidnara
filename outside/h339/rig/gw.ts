// Seat h339: the roads of a person beside the two harnesses. The operator's seeding statement (`eidnara-host gateway
// --seed`), the gateway's tool mode (`eidnara-host gateway --tools '<bind>'`, the Model Context Protocol on standard
// input and output, as a harness with tool access alone speaks it), and the operator's commands of `eidnara-host`.
// The tool client descends from seat h320's `outside/h320-twins/tools.ts`.
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { hostBin, sleep } from "./lib";

export type Env = Record<string, string>;

export interface Written {
    ok: boolean;
    key: string;
    revision: number;
    out: string;
    status: number | null;
}

/** One seeding statement, as the README's block sends it. */
export function seed(env: Env, statement: Record<string, unknown>): Written {
    const done = spawnSync(hostBin(), ["gateway", "--seed", JSON.stringify(statement)], { env, encoding: "utf8", timeout: 60_000 });
    const out = `${done.stdout ?? ""}${done.stderr ?? ""}`.trim();
    try {
        const parsed = JSON.parse((done.stdout ?? "").trim().split("\n").at(-1) ?? "") as { object_id?: string; revision?: number };
        if (parsed.object_id) return { ok: true, key: parsed.object_id, revision: parsed.revision ?? 0, out, status: done.status };
    } catch {
        /* a refusal is no JSON */
    }
    return { ok: false, key: "", revision: 0, out, status: done.status };
}

export function put(env: Env, workspace: string, name: string, summary: string, more: Record<string, unknown> = {}): Written {
    const memory = { category: "FACT", summary, rationale: "", source_kind: "user", lineage: "eidnara_memory" };
    return seed(env, { workspace, existing_project: false, ...more, write: { put: { name, memory } } });
}

/** A command of the operator's: `eidnara-host <args>`. */
export function host(env: Env, args: string[], timeoutMs = 120_000): { status: number | null; out: string } {
    const done = spawnSync(hostBin(), args, { env, encoding: "utf8", timeout: timeoutMs });
    return { status: done.status, out: `${done.stdout ?? ""}${done.stderr ?? ""}`.trim() };
}

export interface FindAnswer {
    results?: Array<{ source: string; key: string; revision: number; label?: string; provenance?: Record<string, unknown> }>;
    sources?: Array<{ source: string; outcome: string; gap?: string; freshness?: string }>;
    refusal?: string;
    error?: unknown;
    [k: string]: unknown;
}

/** A server of the tool mode, registered by a person and spoken to as a harness speaks to it. */
export class Tools {
    stderr = "";
    exit: number | null = null;
    private buffered = "";
    private next = 0;
    private readonly waiting = new Map<number, (answer: Record<string, unknown>) => void>();
    private constructor(readonly child: ChildProcess, readonly bind: Record<string, unknown>) {}

    static bindOf(workspace: string, principal: string, more: Record<string, unknown> = {}): Record<string, unknown> {
        return { request_id: "launch", versions: [1, 2], workspace, principal, host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], ...more };
    }

    /** Starts the server and shakes hands; answers the server, or the launch's refusal word where it could not bind. */
    static async open(env: Env, bind: Record<string, unknown>, cwd?: string): Promise<{ tools?: Tools; refused?: string; status?: number | null }> {
        const child = spawn(hostBin(), ["gateway", "--tools", JSON.stringify(bind)], { env, cwd, stdio: ["pipe", "pipe", "pipe"] });
        const tools = new Tools(child, bind);
        child.stderr?.on("data", (c: Buffer) => {
            tools.stderr += c.toString();
        });
        child.stdout?.on("data", (c: Buffer) => {
            tools.buffered += c.toString();
            for (let at = tools.buffered.indexOf("\n"); at >= 0; at = tools.buffered.indexOf("\n")) {
                const line = tools.buffered.slice(0, at);
                tools.buffered = tools.buffered.slice(at + 1);
                try {
                    const answer = JSON.parse(line) as Record<string, unknown>;
                    if (typeof answer.id === "number") {
                        tools.waiting.get(answer.id)?.(answer);
                        tools.waiting.delete(answer.id);
                    }
                } catch {
                    /* a line that is no answer */
                }
            }
        });
        child.on("exit", (code) => {
            tools.exit = code;
            for (const [, done] of tools.waiting) done({ error: { ended: code, stderr: tools.stderr.slice(-400) } });
            tools.waiting.clear();
        });
        const started = await tools.call("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h339-people", version: "0" } });
        if (started.error || tools.exit !== null) {
            await sleep(200);
            const word = /"refusal":"([a-z_]+)"/.exec(tools.stderr)?.[1] ?? /\b(daemon_unreachable|daemon_busy|denied|unsupported_version|malformed_request|already_bound|unavailable)\b/.exec(tools.stderr)?.[1] ?? tools.stderr.trim().slice(-300);
            return { refused: word, status: tools.exit };
        }
        child.stdin?.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
        return { tools };
    }

    call(method: string, params: unknown, timeoutMs = 30_000): Promise<Record<string, unknown>> {
        this.next += 1;
        const id = this.next;
        return new Promise((resolve) => {
            const timer = setTimeout(() => {
                this.waiting.delete(id);
                resolve({ error: { timeout: timeoutMs } });
            }, timeoutMs);
            this.waiting.set(id, (answer) => {
                clearTimeout(timer);
                resolve(answer);
            });
            if (this.exit !== null) {
                clearTimeout(timer);
                this.waiting.delete(id);
                resolve({ error: { ended: this.exit, stderr: this.stderr.slice(-400) } });
                return;
            }
            this.child.stdin?.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
        });
    }

    private answerOf(reply: Record<string, unknown>): Record<string, unknown> {
        const result = reply.result as { structuredContent?: Record<string, unknown>; isError?: boolean } | undefined;
        return result?.structuredContent ?? { error: reply.error ?? reply.result };
    }

    async find(query: string, limit = 32, more: Record<string, unknown> = {}): Promise<FindAnswer> {
        return this.answerOf(await this.call("tools/call", { name: "memory_find", arguments: { query, sources: ["memory"], limit, ...more } })) as FindAnswer;
    }

    async read(key: string, revision: number, source = "memory"): Promise<Record<string, unknown>> {
        return this.answerOf(await this.call("tools/call", { name: "memory_read", arguments: { source, key, revision } }));
    }

    /** The keys a Find answers, sorted. */
    async keys(query: string): Promise<string[]> {
        const found = await this.find(query);
        if (!found.results) return [`(${JSON.stringify(found).slice(0, 200)})`];
        return found.results.map((r) => r.key).sort();
    }

    /** The harness ends: the server's input closes. Answers the exit status. */
    async close(waitMs = 10_000): Promise<number | null> {
        if (this.exit !== null) return this.exit;
        const gone = new Promise<void>((r) => this.child.once("exit", () => r()));
        this.child.stdin?.end();
        await Promise.race([gone, sleep(waitMs)]);
        if (this.exit === null) this.child.kill("SIGKILL");
        return this.exit;
    }
}

/** A seeding statement that does not hold the caller: several can be under way at once. */
export async function seedAsync(env: Env, statement: Record<string, unknown>): Promise<Written> {
    const child = Bun.spawn([hostBin(), "gateway", "--seed", JSON.stringify(statement)], { env, stdout: "pipe", stderr: "pipe" });
    const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    const out = `${stdout}${stderr}`.trim();
    try {
        const parsed = JSON.parse(stdout.trim().split("\n").at(-1) ?? "") as { object_id?: string; revision?: number };
        if (parsed.object_id) return { ok: true, key: parsed.object_id, revision: parsed.revision ?? 0, out, status };
    } catch {
        /* a refusal is no JSON */
    }
    return { ok: false, key: "", revision: 0, out, status };
}

/** The tool mode's server with its input closed right behind one call, as a harness that ends: what still came back. */
export async function findThenClose(env: Env, bind: Record<string, unknown>, query: string): Promise<{ answered: boolean; status: number; lines: string[] }> {
    const child = Bun.spawn([hostBin(), "gateway", "--tools", JSON.stringify(bind)], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h339-people", version: "0" } } })}\n`);
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "memory_find", arguments: { query, sources: ["memory"], limit: 8 } } })}\n`);
    await child.stdin.end();
    const [stdout, status] = await Promise.all([new Response(child.stdout).text(), child.exited]);
    const lines = stdout.split("\n").filter(Boolean);
    return { answered: lines.some((l) => l.includes('"id":2') && l.includes("results")), status, lines };
}
