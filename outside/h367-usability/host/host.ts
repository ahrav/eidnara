// Seat h367 (use, usability; O5.4): a small host written from docs/portable-contract.md alone.
// It starts one gateway command, binds it, and runs the host side of leased model work:
// offer parts, ask for work until idle, run each piece under its own meter, deadline and cancel,
// hand the result back, and find the statement. Every line sent and received is printed.
import { spawn } from "node:child_process";

type Json = Record<string, unknown>;
const GRACE_MS = 250; // the client rules' grace behind a request's deadline

export class Gateway {
  private child;
  private pending = new Map<string, (answer: Json) => void>();
  private buffer = "";
  private seq = 0;
  ended: Promise<number | null>;
  constructor(argv: string[], private tag: string) {
    this.child = spawn(argv[0], argv.slice(1), { stdio: ["pipe", "pipe", "pipe"] });
    this.child.stdout.on("data", (chunk: Buffer) => this.take(chunk.toString("utf8")));
    this.child.stderr.on("data", (chunk: Buffer) => {
      for (const line of chunk.toString("utf8").split("\n")) if (line) console.log(`${this.tag} log  ${line}`);
    });
    this.ended = new Promise((resolve) => this.child.on("exit", (code) => {
      for (const [id, done] of this.pending) { this.pending.delete(id); done({ request_id: id, client: "gateway_ended" }); }
      resolve(code);
    }));
  }
  private take(text: string) {
    this.buffer += text;
    let at;
    while ((at = this.buffer.indexOf("\n")) >= 0) {
      const line = this.buffer.slice(0, at);
      this.buffer = this.buffer.slice(at + 1);
      console.log(`${this.tag} <-   ${line}`);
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
    console.log(`${this.tag} ->   ${line}`);
    const cutoff = waitMs ?? (body.deadline_ms as number) + GRACE_MS;
    return new Promise((resolve) => {
      const timer = setTimeout(() => {
        if (this.pending.delete(request_id)) resolve({ request_id, outcome: "unavailable", client: "own_cutoff" });
      }, cutoff);
      this.pending.set(request_id, (answer) => { clearTimeout(timer); resolve(answer); });
      this.child.stdin.write(line + "\n");
    });
  }
  raw(line: string) { console.log(`${this.tag} ->   ${line}`); this.child.stdin.write(line + "\n"); }
  async close(): Promise<number | null> { this.child.stdin.end(); return this.ended; }
}

export type Binding = { handle: string; version: number; answer: Json; mayCapture: boolean; why: string };

// Bind, and the client rule on when a `capture` may be sent at all.
export async function bind(gw: Gateway, bindBody: Json): Promise<Binding | Json> {
  const answer = await gw.send("bind", bindBody, 120_000);
  if (typeof answer.handle !== "string") return answer;
  const operations = bindBody.operations as string[];
  const sources = bindBody.sources as string[];
  const capabilities = (answer.capabilities ?? []) as { source: string; operations: string[] }[];
  const memory = capabilities.find((c) => c.source === "memory");
  const unsupported = ((answer.unsupported ?? []) as { operation: string; reason: string }[]).find((u) => u.operation === "capture");
  let why = "";
  if (answer.version !== 2) why = `the bound version is ${answer.version}, not 2`;
  else if (!memory?.operations.includes("capture")) why = "the capability of memory lists no capture";
  else if (!operations.includes("capture") || !sources.includes("memory")) why = "this Bind listed no capture or no memory";
  else if (unsupported) why = `Bind's answer names capture under unsupported (${unsupported.reason})`;
  return { handle: answer.handle, version: answer.version as number, answer, mayCapture: why === "", why };
}
