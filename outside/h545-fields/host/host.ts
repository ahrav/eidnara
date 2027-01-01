// A gateway of `eidnara-host gateway` and the contract's lines, for the outside seat h545's measurement.
// Changed from `outside/host-model-work/host/host.ts` at commit de09dbe793 of `eid/eid-1/help/1324-host-model-work`
// (itself from `outside/h367-usability/host/host.ts` at 710404c90e): the lines go to a file, and the gateway's own
// log lines are counted by their outcome word.
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";

export type Json = Record<string, unknown>;
const GRACE_MS = 250; // the client rules' grace behind a request's deadline

export class Gateway {
  private child;
  private pending = new Map<string, (answer: Json) => void>();
  private buffer = "";
  private errBuffer = "";
  private seq = 0;
  /** The `outcome` (or refusal word) of each line the gateway's own log says it answered. */
  answered: string[] = [];
  ended: Promise<number | null>;
  constructor(argv: string[], private tag: string, private lines?: string) {
    this.child = spawn(argv[0], argv.slice(1), { stdio: ["pipe", "pipe", "pipe"] });
    this.child.stdout.on("data", (chunk: Buffer) => this.take(chunk.toString("utf8")));
    this.child.stderr.on("data", (chunk: Buffer) => this.log(chunk.toString("utf8")));
    this.ended = new Promise((resolve) => this.child.on("exit", (code) => {
      for (const [id, done] of this.pending) { this.pending.delete(id); done({ request_id: id, outcome: "unavailable", client: "gateway_ended" }); }
      resolve(code);
    }));
  }
  private note(text: string) { if (this.lines) appendFileSync(this.lines, text + "\n"); }
  private log(text: string) {
    this.errBuffer += text;
    let at;
    while ((at = this.errBuffer.indexOf("\n")) >= 0) {
      const line = this.errBuffer.slice(0, at);
      this.errBuffer = this.errBuffer.slice(at + 1);
      if (!line) continue;
      this.note(`${this.tag} log  ${line}`);
      try {
        const event = JSON.parse(line) as Json;
        if (event.event === "answered" && typeof event.outcome === "string") this.answered.push(event.outcome);
      } catch { /* a log line that is no JSON is kept and not counted */ }
    }
  }
  private take(text: string) {
    this.buffer += text;
    let at;
    while ((at = this.buffer.indexOf("\n")) >= 0) {
      const line = this.buffer.slice(0, at);
      this.buffer = this.buffer.slice(at + 1);
      this.note(`${this.tag} <-   ${line.length > 600 ? `${line.slice(0, 600)}… (${line.length} bytes)` : line}`);
      let answer: Json;
      try { answer = JSON.parse(line); } catch { continue; } // a line it cannot decode is discarded
      const id = answer.request_id as string | undefined;
      const done = id === undefined ? undefined : this.pending.get(id);
      if (id !== undefined && done) { this.pending.delete(id); done(answer); }
    }
  }
  // Sends one request line and waits for its answer; at the deadline plus the grace it answers `unavailable` itself.
  send(operation: string, body: Json, waitMs?: number): Promise<Json> {
    const request_id = `${this.tag}-${++this.seq}`;
    const line = JSON.stringify({ [operation]: { request_id, ...body } });
    this.note(`${this.tag} ->   ${line.length > 600 ? `${line.slice(0, 600)}… (${line.length} bytes)` : line}`);
    const cutoff = waitMs ?? (body.deadline_ms as number) + GRACE_MS;
    return new Promise((resolve) => {
      const timer = setTimeout(() => {
        if (this.pending.delete(request_id)) resolve({ request_id, outcome: "unavailable", client: "own_cutoff" });
      }, cutoff);
      this.pending.set(request_id, (answer) => { clearTimeout(timer); resolve(answer); });
      this.child.stdin.write(line + "\n");
    });
  }
  /** Closes the gateway's input and waits for its end; the log lines it wrote are then all counted. */
  async close(): Promise<number | null> { this.child.stdin.end(); return this.ended; }
}

export type Binding = { handle: string; version: number; answer: Json };

export async function bind(gw: Gateway, body: Json): Promise<Binding> {
  const answer = await gw.send("bind", body, 120_000);
  if (typeof answer.handle !== "string") throw new Error(`not bound: ${JSON.stringify(answer)}`);
  const unsupported = ((answer.unsupported ?? []) as { operation: string; reason: string }[]).map((u) => `${u.operation}:${u.reason}`);
  if (unsupported.length) throw new Error(`bound, with unsupported ${unsupported.join(",")}`);
  return { handle: answer.handle, version: answer.version as number, answer };
}
