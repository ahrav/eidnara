import { type ChildProcess, spawn } from "node:child_process";
import { appendFileSync, closeSync, openSync, readSync, statSync } from "node:fs";
import { join } from "node:path";
import { StringDecoder } from "node:string_decoder";
import { CFG, HOME, HOST, LOGS, ROOT, SCRATCH, record, sleep } from "./lib.ts";

export class Gw {
    private lines: string[] = [];
    private text = "";
    private ended = false;
    private wakers: Array<() => void> = [];
    private errOffset = 0;
    exit: string | null = null;

    private constructor(
        readonly name: string,
        private readonly child: ChildProcess,
        private readonly errPath: string,
    ) {
        const decoder = new StringDecoder("utf8");
        child.stdout?.on("data", (chunk: Buffer) => {
            this.text += decoder.write(chunk);
            for (let end = this.text.indexOf("\n"); end >= 0; end = this.text.indexOf("\n")) {
                this.lines.push(this.text.slice(0, end));
                this.text = this.text.slice(end + 1);
            }
            this.wake();
        });
        child.stdout?.on("end", () => {
            if (this.text.length > 0) this.lines.push(this.text);
            this.text = "";
            this.ended = true;
            this.wake();
        });
        child.stdin?.on("error", () => undefined);
        child.once("exit", (code, signal) => {
            this.exit = `code=${code} signal=${signal}`;
            this.wake();
        });
    }

    static start(name: string, args: string[] = []): Gw {
        const errPath = join(LOGS, `${name}.stderr`);
        const err = openSync(errPath, "a");
        const env = { XDG_DATA_HOME: ROOT, HOME, XDG_CONFIG_HOME: CFG };
        const child = spawn(HOST, ["gateway", ...args], { cwd: SCRATCH, env, stdio: ["pipe", "pipe", err] });
        closeSync(err);
        appendFileSync(join(SCRATCH, "gateway.pids"), `${child.pid} ${name}\n`);
        return new Gw(name, child, errPath);
    }

    private wake(): void {
        for (const waker of this.wakers.splice(0)) waker();
    }

    send(line: string): void {
        this.child.stdin?.write(`${line}\n`);
    }

    async answer(timeoutMs: number): Promise<{ line?: string; none?: string }> {
        const deadline = Date.now() + timeoutMs;
        for (;;) {
            const line = this.lines.shift();
            if (line !== undefined) return { line };
            if (this.ended) {
                await sleep(100);
                return { none: `<no answer line: standard output ended; process ${this.exit ?? "still runs"}>` };
            }
            const left = deadline - Date.now();
            if (left <= 0) return { none: `<no answer line within ${timeoutMs} ms; process ${this.exit ?? "still runs"}>` };
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.wakers.push(() => {
                    clearTimeout(timer);
                    resolve();
                });
            });
        }
    }

    async stderrNew(waitMs = 400): Promise<string[]> {
        const until = Date.now() + waitMs;
        while (Date.now() < until && statSync(this.errPath).size <= this.errOffset) await sleep(20);
        await sleep(60);
        const size = statSync(this.errPath).size;
        if (size <= this.errOffset) return [];
        const bytes = Buffer.alloc(size - this.errOffset);
        const fd = openSync(this.errPath, "r");
        readSync(fd, bytes, 0, bytes.length, this.errOffset);
        closeSync(fd);
        this.errOffset = size;
        return bytes.toString("utf8").split("\n").filter((line) => line.length > 0);
    }

    async close(act: string, version: string): Promise<void> {
        this.child.stdin?.end();
        const until = Date.now() + 10_000;
        while (this.exit === null && Date.now() < until) await sleep(25);
        let how = "the input was closed";
        if (this.exit === null) {
            this.child.kill("SIGKILL");
            how = "the input was closed, and the process was killed 10 s later";
            while (this.exit === null) await sleep(25);
        }
        await sleep(100);
        const stderr = await this.stderrNew(100);
        const left = this.lines.splice(0);
        record({ act, version, gateway: this.name, what: `gateway closed (${how})`, sent: null, answers: left, stderr, note: `exit ${this.exit}` });
    }
}
