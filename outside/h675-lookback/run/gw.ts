// A host of the seat's own at a gateway's pipes: one JSON object a line each way, answers paired by request_id.
// Every request and answer is appended to a record file, which is the run's "recorded requests".
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";

const R = process.env.H675_ROOM ?? "/data/tsw/tmp/h675.WQO2Vu";

export class Gateway {
    private child;
    private buffer = "";
    private waiting = new Map<string, (answer: any) => void>();
    private count = 0;
    handle = "";
    constructor(private root: string, private record: string, args: string[] = []) {
        this.child = spawn(`${R}/tools/host.sh`, [root, "gateway", ...args], { stdio: ["pipe", "pipe", "pipe"] });
        this.child.stdout.on("data", (chunk: Buffer) => {
            this.buffer += chunk.toString("utf8");
            for (;;) {
                const at = this.buffer.indexOf("\n");
                if (at < 0) break;
                const line = this.buffer.slice(0, at);
                this.buffer = this.buffer.slice(at + 1);
                if (line.trim() === "") continue;
                const answer = JSON.parse(line);
                appendFileSync(this.record, `${JSON.stringify({ root: this.root, answer })}\n`);
                const resolve = this.waiting.get(answer.request_id);
                if (resolve) {
                    this.waiting.delete(answer.request_id);
                    resolve(answer);
                }
            }
        });
        this.child.stderr.on("data", (chunk: Buffer) => appendFileSync(`${this.record}.stderr`, chunk));
    }
    request(operation: string, body: Record<string, unknown>): Promise<any> {
        const request_id = `${operation}-${++this.count}`;
        const line = { [operation]: { request_id, ...body } };
        appendFileSync(this.record, `${JSON.stringify({ root: this.root, request: line })}\n`);
        return new Promise((resolve) => {
            this.waiting.set(request_id, resolve);
            this.child.stdin.write(`${JSON.stringify(line)}\n`);
        });
    }
    async bind(workspace: string, principal: string, host_session: string, operations: string[], versions = [2]): Promise<any> {
        const answer = await this.request("bind", { versions, workspace, principal, host_session, sources: ["memory"], operations });
        this.handle = answer.handle ?? "";
        return answer;
    }
    call(operation: string, body: Record<string, unknown>): Promise<any> {
        return this.request(operation, { handle: this.handle, deadline_ms: 5000, ...body });
    }
    close(): Promise<number> {
        return new Promise((resolve) => {
            this.child.on("exit", (code: number) => resolve(code));
            this.child.stdin.end();
        });
    }
}

export const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
