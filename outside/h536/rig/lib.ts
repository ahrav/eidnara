// The rig of outside seat h536: a host's side of `eidnara-host gateway`, one JSON line a request, with every line
// sent, every line answered and every line of the gateway's log kept word for word beside its time.
import { spawn, spawnSync, type ChildProcessWithoutNullStreams } from "node:child_process";
import { appendFileSync, mkdirSync, readdirSync, readFileSync, readlinkSync, writeFileSync } from "node:fs";

export const S = process.env.H536_SCRATCH ?? "";
if (!S.startsWith("/")) throw new Error("H536_SCRATCH names the seat's scratch directory");
export const C = `${S}/${process.env.H536_ROOT ?? "c"}`;
export const RECORDS = `${S}/${process.env.H536_RECORDS ?? "records"}`;
export const HOST = `${C}/build/payload/bin/eidnara-host`;
export const CONFIG = `${C}/config/eidnara/eidnara.jsonc`;

export function envOf(root = `${C}/data`): Record<string, string> {
    return { PATH: "/usr/bin:/bin", HOME: `${C}/home`, XDG_CONFIG_HOME: `${C}/config`, XDG_DATA_HOME: root };
}

export const sleep = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

export class Rec {
    readonly file: string;
    readonly t0 = Date.now();
    constructor(readonly cell: string) {
        mkdirSync(RECORDS, { recursive: true });
        this.file = `${RECORDS}/${cell}.jsonl`;
        writeFileSync(this.file, "");
        this.note(`cell ${cell} begins ${new Date().toISOString()}`);
    }
    put(who: string, line: string) {
        appendFileSync(this.file, `${JSON.stringify({ t_ms: Date.now() - this.t0, who, line })}\n`);
    }
    note(text: string) {
        this.put("note", text);
    }
}

type Waiter = (answer: Record<string, unknown>) => void;

export class Gw {
    readonly child: ChildProcessWithoutNullStreams;
    private out = "";
    private err = "";
    private readonly pending = new Map<string, Waiter>();
    ended = false;
    exit: number | string | null = null;
    private readonly onEnd: Array<() => void> = [];

    constructor(
        readonly rec: Rec,
        readonly name: string,
        args: string[] = [],
        program = HOST,
        env = envOf(),
    ) {
        this.child = spawn(program, ["gateway", ...args], { env, stdio: ["pipe", "pipe", "pipe"] });
        rec.put(`${name} start`, `${program} gateway ${args.join(" ")}`.trim());
        this.child.stdout.on("data", (chunk: Buffer) => {
            this.out += chunk.toString("utf8");
            for (;;) {
                const at = this.out.indexOf("\n");
                if (at < 0) break;
                const line = this.out.slice(0, at);
                this.out = this.out.slice(at + 1);
                this.answer(line);
            }
        });
        this.child.stderr.on("data", (chunk: Buffer) => {
            this.err += chunk.toString("utf8");
            for (;;) {
                const at = this.err.indexOf("\n");
                if (at < 0) break;
                rec.put(`${name} log`, this.err.slice(0, at));
                this.err = this.err.slice(at + 1);
            }
        });
        this.child.on("close", (code, signal) => {
            this.ended = true;
            this.exit = code ?? signal;
            rec.put(`${name} exit`, String(this.exit));
            for (const done of this.onEnd.splice(0)) done();
        });
        this.child.stdin.on("error", () => undefined);
    }

    private answer(line: string) {
        let decoded: Record<string, unknown> | undefined;
        try {
            decoded = JSON.parse(line) as Record<string, unknown>;
        } catch {
            decoded = undefined;
        }
        const id = typeof decoded?.request_id === "string" ? decoded.request_id : undefined;
        const waiter = id === undefined ? undefined : this.pending.get(id);
        if (decoded !== undefined && id !== undefined && waiter !== undefined) {
            this.pending.delete(id);
            this.rec.put(`${this.name} <`, line);
            waiter(decoded);
        } else {
            // The client rule: "It discards an answer whose request id is not pending".
            this.rec.put(`${this.name} < (not pending: dropped by the client rule)`, line);
        }
    }

    /** Writes one request line and does not wait. */
    send(request: Record<string, unknown>) {
        const line = JSON.stringify(request);
        this.rec.put(`${this.name} >`, line);
        this.child.stdin.write(`${line}\n`);
    }

    /**
     * Writes one request line and waits for its answer. At `cutoffMs` it answers `unavailable` itself, as the client
     * rule gives, and an answer that comes later is dropped and recorded as such.
     */
    ask(request: Record<string, unknown>, cutoffMs: number): Promise<Record<string, unknown>> {
        const body = Object.values(request)[0] as Record<string, unknown>;
        const id = body.request_id as string;
        return new Promise((resolve) => {
            let settled = false;
            const settle = (answer: Record<string, unknown>) => {
                if (settled) return;
                settled = true;
                clearTimeout(timer);
                resolve(answer);
            };
            const timer = setTimeout(() => {
                this.pending.delete(id);
                this.rec.put(`${this.name} client`, `own unavailable for ${id} at the cutoff of ${cutoffMs} ms`);
                settle({ request_id: id, outcome: "unavailable", own: "cutoff" });
            }, cutoffMs);
            this.pending.set(id, settle);
            this.onEnd.push(() => {
                if (this.pending.delete(id)) {
                    this.rec.put(`${this.name} client`, `own unavailable for ${id}: the gateway's output ended`);
                    settle({ request_id: id, outcome: "unavailable", own: "output_ended" });
                }
            });
            if (this.ended) {
                this.pending.delete(id);
                this.rec.put(`${this.name} client`, `own unavailable for ${id}: the gateway had ended`);
                settle({ request_id: id, outcome: "unavailable", own: "output_ended" });
                return;
            }
            this.send(request);
        });
    }

    signal(name: NodeJS.Signals) {
        this.rec.put(`${this.name} act`, `${name} to the gateway (pid ${this.child.pid})`);
        this.child.kill(name);
    }

    /** Closes the input and waits for the exit. */
    async close(waitMs = 5000): Promise<number | string | null> {
        if (!this.ended) {
            this.child.stdin.end();
            await Promise.race([new Promise<void>((done) => this.onEnd.push(done)), sleep(waitMs)]);
            if (!this.ended) {
                this.signal("SIGKILL");
                await new Promise<void>((done) => this.onEnd.push(done));
            }
        }
        return this.exit;
    }
}

let serial = 0;
export const rid = (word: string) => `${word}-${++serial}`;

export interface Binding {
    gw: Gw;
    handle: string;
    answer: Record<string, unknown>;
}

export async function bind(
    gw: Gw,
    workspace: string,
    more: Record<string, unknown> = {},
    waitMs = 60000,
): Promise<Record<string, unknown>> {
    const request = {
        bind: {
            request_id: rid("b"),
            versions: [2],
            workspace,
            principal: "p-1",
            host_session: "s-1",
            sources: ["host_references"],
            operations: ["find", "write"],
            ...more,
        },
    };
    return gw.ask(request, waitMs);
}

export function referLine(handle: string, writeId: string, key: string, revision: number, order: number, fields: string[], deadline = 5000) {
    return {
        write: {
            request_id: rid("w"),
            handle,
            source: "host_references",
            write_id: writeId,
            deadline_ms: deadline,
            refer: { key, revision, order, fields },
        },
    };
}

/**
 * A `retire` of a reference. Since pull request #2721 it names `order`, that of the host's newest hand-in of the key;
 * `H536_RETIRE_NAMES_ORDER=1` sends it, and a build before that pull request refuses a line that holds it.
 */
export function retireLine(handle: string, writeId: string, key: string, revision: number, deadline = 5000, order = 1) {
    const names = process.env.H536_RETIRE_NAMES_ORDER === "1";
    return {
        write: {
            request_id: rid("w"),
            handle,
            source: "host_references",
            write_id: writeId,
            deadline_ms: deadline,
            retire: names ? { key, revision, order } : { key, revision },
        },
    };
}

export function findLine(handle: string, query: string, sources = ["host_references"], deadline = 5000) {
    return { find: { request_id: rid("f"), handle, query, sources, limit: 32, deadline_ms: deadline } };
}

/** The cutoff of a client for a line with `deadline_ms`: the deadline and the grace of 250 ms. */
export const cutoff = (deadline: number) => deadline + 250;

/** What a new gateway, bound now, finds for `query` in the workspace's references: "key@revision" in rank order. */
export async function truth(rec: Rec, workspace: string, query: string, tag = "truth"): Promise<string[] | string> {
    const gw = new Gw(rec, tag);
    const bound = await bind(gw, workspace);
    if (typeof bound.handle !== "string") {
        await gw.close();
        return `no binding: ${JSON.stringify(bound)}`;
    }
    const found = await gw.ask(findLine(bound.handle, query), cutoff(5000));
    await gw.close();
    const results = found.results;
    if (!Array.isArray(results)) return `no results: ${JSON.stringify(found)}`;
    return results.map((result) => `${(result as { key: string }).key}@${(result as { revision: number }).revision}`);
}

export function hostCommand(rec: Rec, args: string[], root?: string, program = HOST): { status: number | null; out: string; err: string } {
    const run = spawnSync(program, args, { env: envOf(root), stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" });
    rec.put("host command", `eidnara-host ${args.join(" ")} -> exit ${run.status}; stdout ${run.stdout.trim()}; stderr ${run.stderr.trim()}`);
    return { status: run.status, out: run.stdout, err: run.stderr };
}

/** The pid of the daemon that runs from a copy under the data root, found by its `exe` link. */
export function daemonPid(root = `${C}/data`): number | undefined {
    for (const entry of readdirSync("/proc")) {
        if (!/^[0-9]+$/.test(entry)) continue;
        try {
            const exe = readlinkSync(`/proc/${entry}/exe`);
            if (!exe.startsWith(`${root}/`)) continue;
            const words = readFileSync(`/proc/${entry}/cmdline`, "utf8").split("\0");
            if (words[1] === "serve") return Number(entry);
        } catch {
            // Not ours to read, or gone.
        }
    }
    return undefined;
}

export function signalDaemon(rec: Rec, name: NodeJS.Signals, root?: string): number | undefined {
    const pid = daemonPid(root);
    rec.put("act", `${name} to the daemon (pid ${pid})`);
    if (pid !== undefined) process.kill(pid, name);
    return pid;
}

export function startArgs(): string[] {
    const digest = readFileSync(`${C}/digest.txt`, "utf8").trim();
    return ["start", "--payload-dir", `${C}/build`, "--payload-manifest-digest", digest];
}

export function setConfig(rec: Rec, text: string | null) {
    mkdirSync(`${C}/config/eidnara`, { recursive: true });
    if (text === null) {
        spawnSync("/usr/bin/rm", ["-f", CONFIG]);
        rec.put("act", `the user's file ${CONFIG} removed`);
    } else {
        writeFileSync(CONFIG, text);
        rec.put("act", `the user's file ${CONFIG} now reads ${text}`);
    }
}

export const word = (answer: Record<string, unknown>) =>
    String(answer.outcome ?? answer.refusal ?? "(no word)") + (answer.own ? ` (the client's own: ${String(answer.own)})` : "");
