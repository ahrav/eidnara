// The one client of the contract's lines that seat h374's rig uses: it starts `eidnara-host gateway`, sends Bind and
// then one line at a time, and reads one answer for each. No product code; the hook program and the plain probe share it.
import { spawn, type ChildProcessWithoutNullStreams } from "node:child_process";
import { createInterface } from "node:readline";

export interface BindWords {
    workspace: string;
    principal: string;
    hostSession: string;
    directory?: string;
    operations: string[];
    versions?: number[];
}

export class Gateway {
    private child: ChildProcessWithoutNullStreams;
    private waiting: Array<(line: string | null) => void> = [];
    private lines: Array<string | null> = [];
    private serial = 0;
    handle = "";
    bound: Record<string, unknown> = {};
    stderr = "";

    constructor(hostBin: string, env: NodeJS.ProcessEnv) {
        this.child = spawn(hostBin, ["gateway"], { env, stdio: ["pipe", "pipe", "pipe"] });
        this.child.stderr.on("data", (c: Buffer) => {
            this.stderr += c.toString("utf8");
        });
        const rl = createInterface({ input: this.child.stdout });
        const push = (line: string | null): void => {
            const w = this.waiting.shift();
            if (w) w(line);
            else this.lines.push(line);
        };
        rl.on("line", (line) => push(line));
        rl.on("close", () => push(null));
    }

    private next(): Promise<string | null> {
        const have = this.lines.shift();
        if (have !== undefined) return Promise.resolve(have);
        return new Promise((resolve) => this.waiting.push(resolve));
    }

    /** Sends one request object and returns the answer line, parsed; `{}` where the gateway ended first. */
    async send(request: Record<string, unknown>): Promise<Record<string, unknown>> {
        this.child.stdin.write(`${JSON.stringify(request)}\n`);
        const line = await this.next();
        return line === null ? {} : (JSON.parse(line) as Record<string, unknown>);
    }

    async bind(words: BindWords): Promise<Record<string, unknown>> {
        const bind: Record<string, unknown> = {
            request_id: `bind-${++this.serial}`,
            versions: words.versions ?? [1, 2],
            workspace: words.workspace,
            principal: words.principal,
            host_session: words.hostSession,
            sources: ["memory"],
            operations: words.operations,
        };
        if (words.directory) {
            bind.directory = words.directory;
            bind.existing_project = true;
        }
        this.bound = await this.send({ bind });
        this.handle = typeof this.bound.handle === "string" ? this.bound.handle : "";
        return this.bound;
    }

    private body(deadlineMs = 5000): Record<string, unknown> {
        return { request_id: `r-${++this.serial}`, handle: this.handle, deadline_ms: deadlineMs };
    }

    offer(parts: Array<{ id: string; by: string; text: string }>): Promise<Record<string, unknown>> {
        return this.send({ capture: { ...this.body(), offer: { parts } } });
    }

    work(): Promise<Record<string, unknown>> {
        return this.send({ capture: { ...this.body(), work: {} } });
    }

    result(workId: string, output: string): Promise<Record<string, unknown>> {
        return this.send({ capture: { ...this.body(), result: { work_id: workId, output } } });
    }

    resultOutcome(workId: string, outcome: string): Promise<Record<string, unknown>> {
        return this.send({ capture: { ...this.body(), result: { work_id: workId, outcome } } });
    }

    find(query: string, limit = 8): Promise<Record<string, unknown>> {
        return this.send({ find: { ...this.body(), query, sources: ["memory"], limit } });
    }

    read(key: string, revision: number): Promise<Record<string, unknown>> {
        return this.send({ read: { ...this.body(), source: "memory", key, revision } });
    }

    /** Ends the gateway's input and waits for its exit status. */
    close(): Promise<number | null> {
        return new Promise((resolve) => {
            this.child.on("exit", (code) => resolve(code));
            this.child.stdin.end();
        });
    }
}
