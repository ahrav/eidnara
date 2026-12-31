// lib.ts: the seat h466's rig. A data root's operator commands, the seeding statement, and a bound gateway that
// answers Find and Read over its pipes. Nothing here is a test or a benchmark of the repository.
import { spawnSync } from "node:child_process";

export const S = process.env.H466_SCRATCH ?? "/data/tsw/tmp/h466.Y7dddt";
export const HOST = `${S}/rig/host.sh`;

/** A small deterministic generator (mulberry32), so that a run can be made again. */
export function prng(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function host(root: string, args: string[]): { rc: number; out: string; err: string } {
  const r = spawnSync(HOST, [root, ...args], { encoding: "utf8", maxBuffer: 1 << 28 });
  return { rc: r.status ?? -1, out: r.stdout ?? "", err: r.stderr ?? "" };
}

export type Memory = { category: string; summary: string; rationale: string; source_kind: string; lineage: string };
export type Written = { object_id: string; revision: number };

/** One seeding statement into an unmapped workspace; the printed pair, or the refusal's words. */
export function seed(root: string, workspace: string, write: object, more: object = {}): Written | { refused: string } {
  const statement = { workspace, existing_project: false, write, ...more };
  for (let i = 0; i < 200; i++) {
    const r = host(root, ["gateway", "--seed", JSON.stringify(statement)]);
    if (r.rc === 0) return JSON.parse(r.out.trim().split("\n")[0]);
    const words = (r.out + r.err).trim();
    if (!words.includes("store_starting")) return { refused: words };
    Bun.sleepSync(100);
  }
  return { refused: "store_starting for 20 s" };
}

/** A gateway of the build, bound to one workspace, that answers one line for each line sent. */
export class Gateway {
  private proc: any;
  private reader: any;
  private buffer = "";
  private decoder = new TextDecoder();
  handle = "";
  private n = 0;
  bound: any;

  static async open(root: string, workspace: string, versions: number[] = [1], principal = "h466-host", directory = process.env.H466_DIRECTORY): Promise<Gateway> {
    const g = new Gateway();
    g.proc = Bun.spawn([HOST, root, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
    g.reader = g.proc.stdout.getReader();
    g.bound = await g.say({
      bind: {
        request_id: "bind-1",
        versions,
        workspace,
        principal,
        host_session: `s-${workspace}-${Date.now()}`,
        sources: ["memory"],
        operations: ["find", "read"],
        ...(directory ? { directory, existing_project: true } : {}),
      },
    });
    g.handle = g.bound.handle ?? "";
    return g;
  }

  private async line(): Promise<string> {
    for (;;) {
      const at = this.buffer.indexOf("\n");
      if (at >= 0) {
        const line = this.buffer.slice(0, at);
        this.buffer = this.buffer.slice(at + 1);
        return line;
      }
      const { value, done } = await this.reader.read();
      if (done) throw new Error("the gateway ended: " + this.buffer);
      this.buffer += this.decoder.decode(value, { stream: true });
    }
  }

  async say(request: object): Promise<any> {
    this.proc.stdin.write(JSON.stringify(request) + "\n");
    await this.proc.stdin.flush();
    return JSON.parse(await this.line());
  }

  async find(query: string, limit = 32): Promise<any> {
    return this.say({
      find: { request_id: `f-${++this.n}`, handle: this.handle, query, sources: ["memory"], limit, deadline_ms: 5000 },
    });
  }

  async read(key: string, revision: number): Promise<any> {
    return this.say({
      read: { request_id: `r-${++this.n}`, handle: this.handle, source: "memory", key, revision, deadline_ms: 5000 },
    });
  }

  /** What a host is served for one marker: each result of a Find for it, read; `null` where the Find names none. */
  async served(marker: string): Promise<{ key: string; revision: number; summary: string; outcome: string }[]> {
    const found = await this.find(marker);
    const out = [];
    for (const result of found.results ?? []) {
      const answer = await this.read(result.key, result.revision);
      out.push({
        key: result.key,
        revision: result.revision,
        summary: answer.content?.summary ?? "",
        outcome: answer.outcome ?? answer.refusal ?? "?",
      });
    }
    return out;
  }

  async close(): Promise<number> {
    this.proc.stdin.end();
    return await this.proc.exited;
  }
}

export const marker = (i: number) => `rq${String(i).padStart(5, "0")}x`;
