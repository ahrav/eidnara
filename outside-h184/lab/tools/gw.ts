// gw.ts: a client of `eidnara-host gateway` over its pipes, one JSON object a line, as docs/portable-contract.md gives it (from seat h181's tools, unchanged below this line).
import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";

export type Json = Record<string, unknown>;

export class Gw {
    readonly counts: Record<string, number> = {};
    private readonly child: ChildProcessWithoutNullStreams;
    private buffer = "";
    private readonly lines: string[] = [];
    private wake: (() => void) | undefined;
    private ended = false;
    stderr = "";
    private n = 0;

    constructor(dataRoot: string, bin: string, env: Record<string, string> = {}) {
        this.child = spawn(bin, ["gateway"], {
            env: { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: dataRoot, ...env },
        });
        this.child.stdout.setEncoding("utf8");
        this.child.stdout.on("data", (chunk: string) => {
            this.buffer += chunk;
            let at = this.buffer.indexOf("\n");
            while (at >= 0) {
                this.lines.push(this.buffer.slice(0, at));
                this.buffer = this.buffer.slice(at + 1);
                at = this.buffer.indexOf("\n");
            }
            this.wake?.();
        });
        this.child.stdout.on("end", () => {
            this.ended = true;
            this.wake?.();
        });
        this.child.stderr.on("data", (chunk: Buffer) => {
            this.stderr = (this.stderr + chunk.toString()).slice(-8192);
        });
        this.child.stdin.on("error", () => undefined);
    }

    /** Sends `{[operation]: body}` with a request id of this client's and returns the answer line and its object. */
    async call(operation: string, body: Json): Promise<{ raw: string; answer: Json }> {
        const request_id = `${operation[0]}-${++this.n}`;
        this.counts[operation] = (this.counts[operation] ?? 0) + 1;
        this.child.stdin.write(`${JSON.stringify({ [operation]: { request_id, ...body } })}\n`);
        while (this.lines.length === 0) {
            if (this.ended) throw new Error(`the gateway ended; standard error: ${this.stderr}`);
            await new Promise<void>((resolve) => {
                this.wake = resolve;
            });
            this.wake = undefined;
        }
        const raw = this.lines.shift() as string;
        const answer = JSON.parse(raw) as Json;
        if (answer.request_id !== request_id) throw new Error(`answer of another request: ${raw.slice(0, 200)}`);
        return { raw, answer };
    }

    /** Binds, sending a refused Bind again where the contract names the refusal as one to send again. */
    async bind(request: Json): Promise<Json> {
        for (let attempt = 0; attempt < 100; attempt++) {
            const { answer } = await this.call("bind", request);
            if (typeof answer.handle === "string") return answer;
            if (answer.refusal !== "daemon_unreachable" && answer.refusal !== "daemon_busy")
                throw new Error(`Bind refused: ${JSON.stringify(answer)}`);
            await Bun.sleep(50);
        }
        throw new Error("Bind stayed refused");
    }

    async close(): Promise<void> {
        this.child.stdin.end();
        await new Promise<void>((resolve) => {
            if (this.child.exitCode !== null) resolve();
            else this.child.once("exit", () => resolve());
        });
    }

    requests(): number {
        return Object.values(this.counts).reduce((sum, count) => sum + count, 0);
    }
}
