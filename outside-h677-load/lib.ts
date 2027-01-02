// Seat h677: a small driver for `eidnara-host gateway` (one JSON line in, one JSON line out).
import { spawn } from "bun";

export const ROOM = process.env.H677_ROOM!;
export const HOST = process.env.H677_HOST ?? `${ROOM}/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;

export function envFor(root: string): Record<string, string> {
  return { HOME: `${ROOM}/home`, XDG_DATA_HOME: root, PATH: process.env.PATH ?? "" };
}

export class Gateway {
  proc: ReturnType<typeof spawn>;
  reader: ReadableStreamDefaultReader<Uint8Array>;
  buf = "";
  dec = new TextDecoder();
  n = 0;
  handle = "";
  constructor(public root: string, args: string[] = [], public errPath?: string) {
    this.proc = spawn([HOST, "gateway", ...args], {
      env: envFor(root),
      stdin: "pipe",
      stdout: "pipe",
      stderr: errPath ? Bun.file(errPath) : "ignore",
    });
    this.reader = (this.proc.stdout as ReadableStream<Uint8Array>).getReader();
  }
  async line(): Promise<string> {
    for (;;) {
      const at = this.buf.indexOf("\n");
      if (at >= 0) {
        const out = this.buf.slice(0, at);
        this.buf = this.buf.slice(at + 1);
        return out;
      }
      const { value, done } = await this.reader.read();
      if (done) throw new Error("gateway output ended; buffered: " + this.buf.slice(0, 200));
      this.buf += this.dec.decode(value, { stream: true });
    }
  }
  async raw(text: string): Promise<string> {
    const stdin = this.proc.stdin as any;
    stdin.write(text + "\n");
    await stdin.flush();
    return await this.line();
  }
  async send(kind: string, body: Record<string, unknown>): Promise<any> {
    const request_id = `${kind[0]}-${++this.n}`;
    const full: Record<string, unknown> = { request_id, ...body };
    if (kind !== "bind" && !("handle" in full)) full.handle = this.handle;
    const text = await this.raw(JSON.stringify({ [kind]: full }));
    return JSON.parse(text);
  }
  async timed(kind: string, body: Record<string, unknown>): Promise<{ ms: number; answer: any; bytes: number }> {
    const request_id = `${kind[0]}-${++this.n}`;
    const full: Record<string, unknown> = { request_id, ...body };
    if (kind !== "bind" && !("handle" in full)) full.handle = this.handle;
    const line = JSON.stringify({ [kind]: full });
    const t0 = performance.now();
    const text = await this.raw(line);
    const ms = performance.now() - t0;
    return { ms, answer: JSON.parse(text), bytes: text.length };
  }
  async bind(workspace: string, principal: string, opts: Partial<{ versions: number[]; host_session: string; sources: string[]; operations: string[]; directory: string; existing_project: boolean }> = {}): Promise<any> {
    const body: Record<string, unknown> = {
      versions: opts.versions ?? [1, 2],
      workspace,
      principal,
      host_session: opts.host_session ?? `hs-${principal}`,
      sources: opts.sources ?? ["memory", "host_references", "host_records"],
      operations: opts.operations ?? ["find", "read", "write", "capture", "infer"],
    };
    if (opts.directory) body.directory = opts.directory;
    if (opts.existing_project) body.existing_project = true;
    const answer = await this.send("bind", body);
    if (!answer.handle) throw new Error("bind failed: " + JSON.stringify(answer));
    this.handle = answer.handle;
    return answer;
  }
  find(query: string, limit = 32, sources: string[] = ["memory"], deadline_ms = 5000, extra: Record<string, unknown> = {}) {
    return this.timed("find", { query, sources, limit, deadline_ms, ...extra });
  }
  read(key: string, revision: number, source = "memory") {
    return this.timed("read", { source, key, revision, deadline_ms: 5000 });
  }
  write(write_id: string, form: Record<string, unknown>, source = "memory") {
    return this.timed("write", { source, write_id, deadline_ms: 5000, ...form });
  }
  async close(): Promise<number> {
    try { (this.proc.stdin as any).end(); } catch {}
    return await this.proc.exited;
  }
}

// One seeding statement: one gateway process. Returns the printed line (object_id and revision) or throws.
export async function seed(root: string, statement: Record<string, unknown>): Promise<{ out: string; err: string; code: number }> {
  const proc = spawn([HOST, "gateway", "--seed", JSON.stringify(statement)], { env: envFor(root), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(proc.stdout as any).text(), new Response(proc.stderr as any).text(), proc.exited]);
  return { out: out.trim(), err: err.trim(), code };
}

export async function hostCmd(root: string, args: string[], stdin: "ignore" | "inherit" = "ignore"): Promise<{ out: string; err: string; code: number; ms: number }> {
  const t0 = performance.now();
  const proc = spawn([HOST, ...args], { env: envFor(root), stdin, stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(proc.stdout as any).text(), new Response(proc.stderr as any).text(), proc.exited]);
  return { out, err, code, ms: performance.now() - t0 };
}

export function median(xs: number[]): number {
  const s = [...xs].sort((a, b) => a - b);
  return s.length ? s[Math.floor(s.length / 2)] : NaN;
}
export function resultKeys(answer: any): string {
  return (answer.results ?? []).map((r: any) => `${r.source}|${r.key}|${r.revision}${r.label ? "|" + r.label : ""}`).join(" ");
}
export function reports(answer: any): string {
  return (answer.sources ?? []).map((s: any) => `${s.source}:${s.outcome}${s.gap ? "/" + s.gap : ""}${s.freshness ? "/" + s.freshness : ""}`).join(" ");
}
