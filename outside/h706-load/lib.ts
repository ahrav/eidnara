// Seat h706 (attack, load): a driver for `eidnara-host gateway` that counts every line sent and every answer that came.
// One JSON line in, one JSON line out. The reader runs by itself, so an answer that comes twice, or one under an id
// that is not pending, is seen as such. No script here asks a model.
import { spawn } from "bun";

export const ROOM = process.env.H706_ROOM ?? "/data/tsw/tmp/h706.1jT5yo";
export const HOST = process.env.H706_HOST ?? "/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host";

export function envFor(root: string): Record<string, string> {
  return { HOME: `${ROOM}/home`, XDG_CONFIG_HOME: `${ROOM}/cfg`, XDG_DATA_HOME: root, PATH: process.env.PATH ?? "" };
}

export type Answer = { ms: number; raw: string; obj: any };
type Pending = { t0: number; resolve: (a: Answer) => void; line: string };

export class Gateway {
  proc: ReturnType<typeof spawn>;
  pid: number;
  pending = new Map<string, Pending>();
  done = new Set<string>(); // ids that have had their answer
  sent = 0;
  answered = 0;
  twice: string[] = []; // raw lines that answer an id a second time
  stray: string[] = []; // raw lines under an id never sent, or that do not parse
  ended = false;
  endedAt = 0;
  exitCode: number | null = null;
  paused = false; // a late reader: while true the reader takes nothing from the pipe
  private resume: (() => void) | null = null;
  handle = "";
  n = 0;
  relayPid = 0;
  shellPid = 0;
  constructor(public root: string, public name: string, public errPath?: string, args: string[] = [], public relay = false) {
    // With a relay the host's reader is a `cat` of its own behind the gateway's output, which the seat can stop: a host that reads late.
    this.proc = spawn(relay ? ["bash", "-c", `"${HOST}" gateway | cat`] : [HOST, "gateway", ...args], { env: envFor(root), stdin: "pipe", stdout: "pipe", stderr: errPath ? Bun.file(errPath) : "ignore" });
    this.pid = this.proc.pid;
    this.shellPid = relay ? this.proc.pid : 0;
    this.proc.exited.then((c) => { this.exitCode = c; });
    this.readLoop();
  }
  private async readLoop() {
    const reader = (this.proc.stdout as ReadableStream<Uint8Array>).getReader();
    const dec = new TextDecoder();
    let buf = "";
    for (;;) {
      if (this.paused) await new Promise<void>((r) => { this.resume = r; });
      let chunk;
      try { chunk = await reader.read(); } catch { chunk = { done: true, value: undefined }; }
      if (chunk.done) break;
      buf += dec.decode(chunk.value, { stream: true });
      for (;;) {
        const at = buf.indexOf("\n");
        if (at < 0) break;
        const raw = buf.slice(0, at);
        buf = buf.slice(at + 1);
        this.take(raw);
      }
    }
    this.ended = true;
    this.endedAt = performance.now();
    if (buf.length) this.stray.push("unterminated:" + buf.slice(0, 300));
    // The output has ended: every pending line has no answer. The caller is told so with obj null.
    for (const [, p] of this.pending) p.resolve({ ms: performance.now() - p.t0, raw: "", obj: null });
    this.pending.clear();
  }
  private take(raw: string) {
    let obj: any;
    try { obj = JSON.parse(raw); } catch { this.stray.push(raw.slice(0, 300)); return; }
    const id = obj?.request_id;
    const p = typeof id === "string" ? this.pending.get(id) : undefined;
    if (!p) {
      if (typeof id === "string" && this.done.has(id)) this.twice.push(raw.slice(0, 300));
      else this.stray.push(raw.slice(0, 300));
      return;
    }
    this.pending.delete(id);
    this.done.add(id);
    this.answered++;
    p.resolve({ ms: performance.now() - p.t0, raw, obj });
  }
  setPaused(on: boolean) { this.paused = on; if (!on && this.resume) { const r = this.resume; this.resume = null; r(); } }
  /** Writes one line and returns when its answer came, or with obj null when the gateway's output ended first. */
  ask(kind: string, body: Record<string, unknown>): Promise<Answer> {
    const request_id = `${this.name}-${kind[0]}-${++this.n}`;
    const full: Record<string, unknown> = { request_id, ...body };
    if (kind !== "bind" && !("handle" in full)) full.handle = this.handle;
    const line = JSON.stringify({ [kind]: full });
    return new Promise<Answer>((resolve) => {
      if (this.ended) { resolve({ ms: 0, raw: "", obj: null }); return; }
      this.pending.set(request_id, { t0: performance.now(), resolve, line });
      this.sent++;
      try { const s = this.proc.stdin as any; s.write(line + "\n"); s.flush(); } catch { /* the pipe is closed: the read loop answers */ }
    });
  }
  async bind(workspace: string, principal: string, host_session: string): Promise<Answer> {
    const a = await this.ask("bind", { versions: [1, 2], workspace, principal, host_session, sources: ["memory"], operations: ["find", "read", "write"] });
    if (a.obj?.handle) this.handle = a.obj.handle;
    return a;
  }
  kill(sig: NodeJS.Signals | number = "SIGKILL") { for (const p of [this.pid, this.relayPid, this.shellPid]) if (p) { try { process.kill(p, sig as any); } catch {} } }
  /** Finds the gateway and the `cat` among the shell's children. */
  async findRelay() {
    for (let i = 0; i < 200 && !(this.relayPid && this.pid !== this.shellPid); i++) {
      try {
        const kids = (await Bun.file(`/proc/${this.shellPid}/task/${this.shellPid}/children`).text()).trim().split(/\s+/).filter(Boolean).map(Number);
        for (const k of kids) { const comm = (await Bun.file(`/proc/${k}/comm`).text()).trim(); if (comm === "cat") this.relayPid = k; else if (comm.startsWith("eidnara")) this.pid = k; }
      } catch {}
      if (!(this.relayPid && this.pid !== this.shellPid)) await sleep(5);
    }
  }
  async close(): Promise<number> { try { (this.proc.stdin as any).end(); } catch {} return await this.proc.exited; }
}

export function mulberry(seed: number) {
  let a = seed >>> 0;
  return () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}
export const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
export async function hostCmd(root: string, args: string[]): Promise<{ out: string; err: string; code: number; ms: number }> {
  const t0 = performance.now();
  const proc = spawn([HOST, ...args], { env: envFor(root), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(proc.stdout as any).text(), new Response(proc.stderr as any).text(), proc.exited]);
  return { out, err, code, ms: performance.now() - t0 };
}
