// Rig of the outside seat h366: drives a staged release build of eidnara-host under data roots of the seat's own.
// Everything runs through rig/host.sh, which clears the environment and names the seat's own HOME and configuration
// directory. The way of staging and of driving the line mode follows the rig of the outside seat h338.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";

export const SCR = "/data/tsw/tmp/h366.qA7b4O";
export const HOST = "/data/tsw/checkout/outside-h366/rig/host.sh";
export const BUILD = process.env.H366_BUILD ?? "tip";
export const DIGEST = readFileSync(`${SCR}/digest-${BUILD}.txt`, "utf8").trim();

export async function host(root: string, args: string[]): Promise<{ code: number; out: string; err: string }> {
    const proc = Bun.spawn([HOST, root, ...args], { stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [out, err, code] = await Promise.all([
        new Response(proc.stdout).text(),
        new Response(proc.stderr).text(),
        proc.exited,
    ]);
    return { code, out, err };
}

export async function startDaemon(root: string, fresh = true): Promise<void> {
    if (fresh) {
        rmSync(`${SCR}/${root}`, { recursive: true, force: true });
        mkdirSync(`${SCR}/${root}`, { mode: 0o700 });
    }
    const started = await host(root, [
        "start",
        "--payload-dir",
        `${SCR}/${BUILD}`,
        "--payload-manifest-digest",
        DIGEST,
    ]);
    if (started.code !== 0 || !started.out.includes('"state":"running"')) {
        throw new Error(`start ${root}: ${started.out} ${started.err}`);
    }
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

export interface Pair {
    object_id: string;
    revision: number;
}

/** A count of the seeding calls that were sent again, by the word that refused them; the rig prints it. */
export const seedRetries = new Map<string, number>();

/**
 * One seeding statement. A call that the daemon was too busy or too slow for is sent again, since it wrote nothing;
 * with `again`, a `put` whose name is taken counts as written by an earlier run and answers no pair.
 */
export async function seed(root: string, statement: unknown, again = false): Promise<Pair> {
    for (let i = 0; i < 400; i++) {
        const ran = await host(root, ["gateway", "--seed", JSON.stringify(statement)]);
        if (ran.code === 0) return JSON.parse(ran.out) as Pair;
        if (again && ran.err.includes("operation_key_reused")) return { object_id: "", revision: 0 };
        const word = ["store_starting", "daemon_unreachable", "daemon_busy"].find((retried) => ran.err.includes(retried));
        if (!word) throw new Error(`seed: ${ran.err}`);
        if (word !== "store_starting") seedRetries.set(word, (seedRetries.get(word) ?? 0) + 1);
        await Bun.sleep(100);
    }
    throw new Error("seed: the daemon did not take the statement");
}

export async function seedMany(root: string, statements: unknown[], concurrency = 12, again = false): Promise<Pair[]> {
    const pairs: Pair[] = new Array(statements.length);
    let next = 0;
    const worker = async () => {
        while (next < statements.length) {
            const mine = next++;
            pairs[mine] = await seed(root, statements[mine], again);
        }
    };
    await Promise.all(Array.from({ length: concurrency }, worker));
    return pairs;
}

/** A seeding `put` of one memory: of the workspace, or the own one of `own` where that is named. */
export function put(workspace: string, name: string, summary: string, own?: string, author?: string) {
    const memory = {
        category: "DECISION",
        summary,
        rationale: "",
        source_kind: "assistant",
        lineage: "eidnara_memory",
    };
    const statement: Record<string, unknown> = { workspace, existing_project: false, write: { put: { name, memory } } };
    if (own) Object.assign(statement, { author: own, own: true });
    else if (author) Object.assign(statement, { author });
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
            let at = this.buffer.indexOf("\n");
            while (at >= 0) {
                const line = this.buffer.slice(0, at);
                this.buffer = this.buffer.slice(at + 1);
                const taker = this.waiting.shift();
                if (taker) taker(line);
                else this.lines.push(line);
                at = this.buffer.indexOf("\n");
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
    static async bound(
        root: string,
        workspace: string,
        principal: string,
        sources: string[],
        reach: { source: string; workspace: string }[],
        operations: string[] = ["find", "read", "reach", "end"],
    ): Promise<Gateway> {
        const gateway = new Gateway(root, ["gateway"]);
        const bind = {
            bind: {
                request_id: "b",
                versions: [2],
                workspace,
                principal,
                host_session: `s-${principal}`,
                sources,
                operations,
            },
        };
        const { answer } = await gateway.exchange(bind);
        if (typeof answer.handle !== "string") throw new Error(`bind: ${JSON.stringify(answer)}`);
        gateway.handle = answer.handle;
        if (reach.length > 0) {
            const reached = await gateway.exchange({
                reach: { request_id: "r", handle: gateway.handle, sources: reach },
            });
            if (reached.answer.outcome !== "reached") throw new Error(`reach: ${JSON.stringify(reached.answer)}`);
        }
        return gateway;
    }
    find(query: string, sources: string[], limit: number, deadline_ms = 5000, candidates?: unknown[]) {
        const body: Record<string, unknown> = {
            request_id: `f${++this.n}`,
            handle: this.handle,
            query,
            sources,
            limit,
            deadline_ms,
        };
        if (candidates) body.candidates = candidates;
        return this.exchange({ find: body });
    }
    read(source: string, key: string, revision: number, deadline_ms = 5000) {
        const body = { request_id: `g${++this.n}`, handle: this.handle, source, key, revision, deadline_ms };
        return this.exchange({ read: body });
    }
}

export function median(values: number[]): number {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.floor(sorted.length / 2)];
}
