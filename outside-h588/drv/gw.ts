// A driver of the seat's own for `eidnara-host gateway` processes: it writes request lines, takes each answer line
// with the instant at which its bytes arrived, and keeps the gateway's standard error in a file.
// Run with Bun 1.3.14. No model is asked by anything here.
import { openSync, closeSync, readFileSync, mkdirSync, existsSync } from "node:fs";

export const S = "/data/tsw/tmp/h588.M4aabc";
export const BIN = "/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host";

export function envOf(root: string, cfg = `${S}/cfg`): Record<string, string> {
    return { HOME: `${S}/home`, XDG_DATA_HOME: root, XDG_CONFIG_HOME: cfg, PATH: "/usr/bin:/bin" };
}

export interface Answer {
    at: number; // ms on performance.now() at the arrival of the chunk that completed the line
    line: string;
    json: any;
}

let counter = 0;

export class Gw {
    proc: ReturnType<typeof Bun.spawn>;
    answers: Answer[] = [];
    waiters: (() => void)[] = [];
    ended = false;
    exitAt = 0;
    logPath: string;
    private done: Promise<void>;

    constructor(root: string, opts: { bin?: string; args?: string[]; cfg?: string; tag?: string; env?: Record<string, string> } = {}) {
        const tag = opts.tag ?? "gw";
        if (!existsSync(`${S}/logs`)) mkdirSync(`${S}/logs`, { recursive: true });
        this.logPath = `${S}/logs/${tag}-${process.pid}-${counter++}.stderr`;
        const fd = openSync(this.logPath, "w");
        this.proc = Bun.spawn([opts.bin ?? BIN, "gateway", ...(opts.args ?? [])], {
            env: { ...envOf(root, opts.cfg), ...(opts.env ?? {}) },
            stdin: "pipe",
            stdout: "pipe",
            stderr: fd,
        });
        closeSync(fd);
        this.done = this.pump();
        this.proc.exited.then(() => {
            this.exitAt = performance.now();
        });
    }

    private async pump() {
        const decoder = new TextDecoder();
        let rest = "";
        const reader = (this.proc.stdout as ReadableStream<Uint8Array>).getReader();
        for (;;) {
            const { value, done } = await reader.read();
            if (done) break;
            const at = performance.now();
            rest += decoder.decode(value, { stream: true });
            let i: number;
            while ((i = rest.indexOf("\n")) >= 0) {
                const line = rest.slice(0, i);
                rest = rest.slice(i + 1);
                let json: any = null;
                try {
                    json = JSON.parse(line);
                } catch {}
                this.answers.push({ at, line, json });
            }
            const w = this.waiters;
            this.waiters = [];
            for (const f of w) f();
        }
        this.ended = true;
        const w = this.waiters;
        this.waiters = [];
        for (const f of w) f();
    }

    /** Writes the lines in one write and returns the instants around it. */
    send(lines: (object | string)[]): { before: number; after: number } {
        const text = lines.map((l) => (typeof l === "string" ? l : JSON.stringify(l))).join("\n") + "\n";
        const before = performance.now();
        (this.proc.stdin as any).write(text);
        (this.proc.stdin as any).flush();
        const after = performance.now();
        return { before, after };
    }

    /** Waits until `count` answers stand, the output ended, or `ms` passed. */
    async until(count: number, ms = 60000): Promise<boolean> {
        const deadline = performance.now() + ms;
        while (this.answers.length < count && !this.ended) {
            const left = deadline - performance.now();
            if (left <= 0) return false;
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.waiters.push(() => {
                    clearTimeout(timer);
                    resolve();
                });
            });
        }
        return this.answers.length >= count;
    }

    /** One request and its answer. */
    async ask(line: object, ms = 60000): Promise<Answer> {
        const have = this.answers.length;
        this.send([line]);
        if (!(await this.until(have + 1, ms))) throw new Error(`no answer to ${JSON.stringify(line).slice(0, 200)}`);
        return this.answers[have];
    }

    closeInput() {
        (this.proc.stdin as any).end();
    }

    async exit(ms = 60000): Promise<number | null> {
        const timer = new Promise<null>((resolve) => setTimeout(() => resolve(null), ms));
        const code = await Promise.race([this.proc.exited, timer]);
        if (code !== null) await this.done;
        return code as number | null;
    }

    kill(signal: number = 9) {
        this.proc.kill(signal);
    }

    log(): any[] {
        return readFileSync(this.logPath, "utf8")
            .split("\n")
            .filter((l) => l.length > 0)
            .map((l) => {
                try {
                    return JSON.parse(l);
                } catch {
                    return { raw: l };
                }
            });
    }
}
