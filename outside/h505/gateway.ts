// Seat h505's gateway client for its runs: one `eidnara-host gateway` process, one request line at a time, each
// answer kept as the line that arrived. No model is called anywhere in this directory.
import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { createInterface } from "node:readline";

export interface Answered {
    /** The request line as sent. */
    sent: string;
    /** The answer line as it arrived, byte for byte. */
    line: string;
    /** The answer decoded. */
    // biome-ignore lint/suspicious/noExplicitAny: the rig reads answers of several shapes.
    body: any;
    /** Wall time from the write of the line to the arrival of its answer, in milliseconds. */
    ms: number;
}

export class Gateway {
    private child: ChildProcessWithoutNullStreams;
    private waiting: ((line: string) => void)[] = [];
    private arrived: string[] = [];
    handle = "";
    private count = 0;

    /** `root` holds `data`, `cfg` and `home`: the gateway's data root, configuration directory and home. */
    constructor(program: string, root: string, log: number | "inherit" | "ignore" = "ignore") {
        this.child = spawn(program, ["gateway"], {
            env: {
                PATH: process.env.PATH ?? "",
                HOME: `${root}/home`,
                XDG_CONFIG_HOME: `${root}/cfg`,
                XDG_DATA_HOME: `${root}/data`,
            },
            stdio: ["pipe", "pipe", log],
        }) as ChildProcessWithoutNullStreams;
        createInterface({ input: this.child.stdout }).on("line", (line) => {
            const next = this.waiting.shift();
            if (next) next(line);
            else this.arrived.push(line);
        });
    }

    private answer(): Promise<string> {
        const line = this.arrived.shift();
        if (line !== undefined) return Promise.resolve(line);
        return new Promise((resolve) => this.waiting.push(resolve));
    }

    async sendLine(sent: string): Promise<Answered> {
        const started = performance.now();
        this.child.stdin.write(`${sent}\n`);
        const line = await this.answer();
        const ms = performance.now() - started;
        return { sent, line, body: JSON.parse(line), ms };
    }

    /** Sends `{operation: {request_id, handle, ...members}}`. */
    send(operation: string, members: Record<string, unknown>): Promise<Answered> {
        this.count += 1;
        const request_id = `${operation}-${this.count}`;
        const body = operation === "bind" ? { request_id, ...members } : { request_id, handle: this.handle, ...members };
        return this.sendLine(JSON.stringify({ [operation]: body }));
    }

    async bind(members: Record<string, unknown>): Promise<Answered> {
        const bound = await this.send("bind", members);
        this.handle = bound.body.handle ?? "";
        return bound;
    }

    async close(): Promise<void> {
        this.child.stdin.end();
        await new Promise((resolve) => this.child.on("exit", resolve));
    }
}

export function median(values: number[]): number {
    const sorted = [...values].sort((a, b) => a - b);
    const mid = Math.floor(sorted.length / 2);
    return sorted.length % 2 === 1 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

export function quantile(values: number[], q: number): number {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))];
}
