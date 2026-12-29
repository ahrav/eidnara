// h292: a host of the seat's own, written from docs/portable-contract.md alone: it starts `eidnara-host gateway`,
// writes one JSON object a line and reads one answer a line. Every line both ways goes into a transcript file.
import { appendFileSync, openSync } from "node:fs";

export const S = "/data/tsw/tmp/h292.ICUZy0";
export const HOSTBIN = "/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host";

export function rootEnv(root: "A" | "Z" | "B" | "C" | "D"): Record<string, string> {
    return { PATH: "/usr/bin:/bin", HOME: `${S}/h${root}`, XDG_CONFIG_HOME: `${S}/c${root}`, XDG_DATA_HOME: `${S}/${root}` };
}

export class Gateway {
    private proc: ReturnType<typeof Bun.spawn>;
    private reader: ReadableStreamDefaultReader<Uint8Array>;
    private pending = "";
    private decoder = new TextDecoder();
    private n = 0;
    handle = "";

    constructor(
        readonly root: "A" | "Z" | "B" | "C" | "D",
        readonly transcript: string,
        args: string[] = [],
    ) {
        this.proc = Bun.spawn([HOSTBIN, "gateway", ...args], {
            env: rootEnv(root),
            stdin: "pipe",
            stdout: "pipe",
            stderr: openSync(`${transcript}.stderr`, "a"),
        });
        this.reader = (this.proc.stdout as ReadableStream<Uint8Array>).getReader();
    }

    private note(line: string) {
        appendFileSync(this.transcript, `${line}\n`);
    }

    private async line(): Promise<string> {
        for (;;) {
            const at = this.pending.indexOf("\n");
            if (at >= 0) {
                const line = this.pending.slice(0, at);
                this.pending = this.pending.slice(at + 1);
                return line;
            }
            const { value, done } = await this.reader.read();
            if (done) throw new Error("the gateway's output ended");
            this.pending += this.decoder.decode(value, { stream: true });
        }
    }

    /** Sends one request `{op: body}`; `request_id` and `handle` are filled in where the body leaves them out. */
    async send(op: string, body: Record<string, unknown>): Promise<any> {
        const filled: Record<string, unknown> = { request_id: `${op}-${++this.n}`, ...body };
        if (op !== "bind" && filled.handle === undefined) filled.handle = this.handle;
        const line = JSON.stringify({ [op]: filled });
        this.note(`> ${line.replaceAll(this.handle || "\u0000", "<handle>")}`);
        const stdin = this.proc.stdin as import("bun").FileSink;
        stdin.write(`${line}\n`);
        await stdin.flush();
        const answer = await this.line();
        const parsed = JSON.parse(answer);
        if (op === "bind" && typeof parsed.handle === "string") {
            this.handle = parsed.handle;
        }
        this.note(`< ${answer.replaceAll(this.handle || "\u0000", "<handle>")}`);
        return parsed;
    }

    async close(): Promise<number> {
        const stdin = this.proc.stdin as import("bun").FileSink;
        await stdin.end();
        return await this.proc.exited;
    }
}

/** Runs a seeding statement and returns what it printed. */
export function seed(root: "A" | "Z" | "B" | "C" | "D", statement: unknown): { status: number; out: string; err: string } {
    const run = Bun.spawnSync([HOSTBIN, "gateway", "--seed", JSON.stringify(statement)], { env: rootEnv(root) });
    return { status: run.exitCode, out: run.stdout.toString().trim(), err: run.stderr.toString().trim() };
}
