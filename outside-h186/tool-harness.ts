// tool-harness.ts: a harness that has tools alone. Its own tools read a file, search and run a command in the
// project; memory reaches it through `eidnara-host gateway --tools`, spoken to as the README's section gives it
// (revision 2025-11-25 of the Model Context Protocol, one JSON object a line).
import { type ChildProcessWithoutNullStreams, spawn, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

export const GATEWAY = "/data/tsw/checkout/target/release/eidnara-host";

export class ToolServer {
    private readonly child: ChildProcessWithoutNullStreams;
    private buffer = "";
    private readonly lines: string[] = [];
    private wake: (() => void) | undefined;
    private ended = false;
    private id = 0;
    stderr = "";
    readonly calls: Array<{ method: string; name?: string; sent: number; got: number; result: unknown }> = [];

    constructor(dataRoot: string, bind: Record<string, unknown>) {
        this.child = spawn(GATEWAY, ["gateway", "--tools", JSON.stringify(bind)], {
            env: { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: dataRoot, HOME: process.env.HOME ?? "/" },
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
            this.stderr = (this.stderr + chunk.toString()).slice(-16384);
        });
        this.child.stdin.on("error", () => undefined);
    }

    async request(method: string, params: Record<string, unknown>): Promise<any> {
        const id = ++this.id;
        const line = JSON.stringify({ jsonrpc: "2.0", id, method, params });
        this.child.stdin.write(`${line}\n`);
        while (this.lines.length === 0) {
            if (this.ended) throw new Error(`the tool server ended; its log: ${this.stderr}`);
            await new Promise<void>((resolve) => {
                this.wake = resolve;
            });
            this.wake = undefined;
        }
        const raw = this.lines.shift() as string;
        const reply = JSON.parse(raw) as { id?: number; result?: unknown; error?: unknown };
        if (reply.id !== id) throw new Error(`a reply to another id: ${raw.slice(0, 300)}`);
        this.calls.push({
            method,
            name: typeof params.name === "string" ? params.name : undefined,
            sent: Buffer.byteLength(line),
            got: Buffer.byteLength(raw),
            result: reply.result ?? reply.error,
        });
        return reply.result ?? reply.error;
    }

    async start(): Promise<any> {
        const hello = await this.request("initialize", {
            protocolVersion: "2025-11-25",
            capabilities: {},
            clientInfo: { name: "h186-tool-only", version: "1" },
        });
        this.child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
        return hello;
    }

    call(name: string, args: Record<string, unknown>): Promise<any> {
        return this.request("tools/call", { name, arguments: args });
    }

    async close(): Promise<void> {
        this.child.stdin.end();
        await new Promise<void>((resolve) => {
            if (this.child.exitCode !== null) resolve();
            else this.child.once("exit", () => resolve());
        });
    }
}

/** The harness's own three tools, with the bytes of each call and result. */
export class OwnTools {
    readonly done: Array<{ step: string; tool: string; sent: number; got: number; output: string }> = [];
    constructor(readonly proj: string) {}
    private note(step: string, tool: string, input: unknown, output: string): string {
        this.done.push({ step, tool, sent: Buffer.byteLength(JSON.stringify(input)), got: Buffer.byteLength(output), output });
        return output;
    }
    read(step: string, rel: string): string {
        return this.note(step, "read_file", { path: rel }, readFileSync(join(this.proj, rel), "utf8"));
    }
    search(step: string, pattern: string): string {
        const found = spawnSync("grep", ["-rn", pattern, "src", "vendor", "report.config.json"], { cwd: this.proj, encoding: "utf8" });
        return this.note(step, "search", { pattern }, found.stdout);
    }
    run(step: string, command: string): string {
        const ran = spawnSync("sh", ["-c", command], { cwd: this.proj, encoding: "utf8" });
        return this.note(step, "run", { command }, `${ran.stdout}${ran.stderr}`);
    }
}
