// gw.ts: a line client of this seat's own making for `eidnara-host gateway` (JSON lines) and for its tool mode
// (Model Context Protocol over standard input and output). It prints each line sent and each line answered, whole.
import { spawn, type ChildProcessWithoutNullStreams } from "node:child_process";

export const HOST = process.env.EID_HOST ?? "/data/tsw/tmp/h699.wuYfzp/host.sh";

export class Lines {
    private readonly child: ChildProcessWithoutNullStreams;
    private buffer = "";
    private readonly waiting: ((line: string) => void)[] = [];
    private readonly ready: string[] = [];
    private stderr = "";
    readonly exited: Promise<number>;

    constructor(
        readonly name: string,
        args: string[],
        env: Record<string, string> = {},
    ) {
        this.child = spawn(HOST, args, { env: { ...process.env, ...env } });
        this.child.stdout.setEncoding("utf8");
        this.child.stdout.on("data", (chunk: string) => {
            this.buffer += chunk;
            for (let at = this.buffer.indexOf("\n"); at >= 0; at = this.buffer.indexOf("\n")) {
                const line = this.buffer.slice(0, at);
                this.buffer = this.buffer.slice(at + 1);
                const next = this.waiting.shift();
                if (next) next(line);
                else this.ready.push(line);
            }
        });
        this.child.stderr.setEncoding("utf8");
        this.child.stderr.on("data", (chunk: string) => {
            this.stderr += chunk;
        });
        this.exited = new Promise((resolve) => this.child.on("close", (code) => resolve(code ?? -1)));
    }

    /** Sends one line and returns the next line answered. */
    async ask(request: unknown, quiet = false): Promise<any> {
        const line = JSON.stringify(request);
        if (!quiet) console.log(`${this.name} > ${line}`);
        this.child.stdin.write(`${line}\n`);
        const answer = await this.next();
        if (!quiet) console.log(`${this.name} < ${answer}`);
        return JSON.parse(answer);
    }

    /** Sends one line that gets no answer. */
    tell(request: unknown): void {
        const line = JSON.stringify(request);
        console.log(`${this.name} > ${line}`);
        this.child.stdin.write(`${line}\n`);
    }

    private next(): Promise<string> {
        const line = this.ready.shift();
        if (line !== undefined) return Promise.resolve(line);
        return new Promise((resolve, reject) => {
            const timer = setTimeout(() => reject(new Error(`${this.name}: no answer in 30 s; stderr: ${this.stderr}`)), 30_000);
            this.waiting.push((answer) => {
                clearTimeout(timer);
                resolve(answer);
            });
        });
    }

    async close(): Promise<void> {
        this.child.stdin.end();
        const code = await this.exited;
        console.log(`${this.name} : exit ${code}${this.stderr ? `; stderr: ${this.stderr.trim()}` : ""}`);
    }
}

let count = 0;
const id = (word: string) => `${word}-${++count}`;

/** One bound gateway. */
export class Gateway {
    handle = "";
    bound: any;
    private constructor(readonly lines: Lines) {}

    static async bind(
        name: string,
        bind: { versions: number[]; workspace: string; principal: string; host_session: string; operations: string[]; sources?: string[]; directory?: string; existing_project?: boolean },
    ): Promise<Gateway> {
        const gateway = new Gateway(new Lines(name, ["gateway"]));
        const request = { request_id: id("b"), sources: ["memory"], ...bind };
        for (let tries = 0; tries < 20; tries += 1) {
            gateway.bound = await gateway.lines.ask({ bind: request });
            if (gateway.bound.handle) break;
            await new Promise((resolve) => setTimeout(resolve, 500));
        }
        gateway.handle = gateway.bound.handle;
        if (!gateway.handle) throw new Error(`${name}: not bound`);
        return gateway;
    }

    find(query: string, limit = 8) {
        return this.lines.ask({ find: { request_id: id("f"), handle: this.handle, query, sources: ["memory"], limit, deadline_ms: 5000 } });
    }
    read(key: string, revision: number) {
        return this.lines.ask({ read: { request_id: id("r"), handle: this.handle, source: "memory", key, revision, deadline_ms: 5000 } });
    }
    write(form: Record<string, unknown>, write_id = id("w")) {
        return this.lines.ask({ write: { request_id: id("wq"), handle: this.handle, source: "memory", write_id, deadline_ms: 5000, ...form } });
    }
    capture(form: Record<string, unknown>, quiet = false) {
        return this.lines.ask({ capture: { request_id: id("c"), handle: this.handle, deadline_ms: 5000, ...form } }, quiet);
    }
    close() {
        return this.lines.close();
    }
}

export const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
