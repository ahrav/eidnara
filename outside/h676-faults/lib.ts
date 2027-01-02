// Driver for the outside seat h676 (attack, faults): a real daemon process of the tip's build under a data root of
// its own, gateways over standard input and output, and the faults a seat may make on processes it started.
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { mkdirSync, writeFileSync, readFileSync, existsSync, chmodSync, rmSync } from "node:fs";
import { createInterface } from "node:readline";

export const BIN = process.env.EID_BIN ?? "/data/tsw/checkout/target/debug/eidnara-host";
export const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

export class Scene {
  root: string;
  env: Record<string, string>;
  constructor(root: string) {
    this.root = root;
    mkdirSync(`${root}/payload/bin`, { recursive: true });
    mkdirSync(`${root}/cfg/eidnara`, { recursive: true });
    mkdirSync(`${root}/home`, { recursive: true });
    chmodSync(root, 0o700);
    writeFileSync(`${root}/payload/bin/tool`, "#dev-binary-bytes");
    chmodSync(`${root}/payload/bin/tool`, 0o700);
    writeFileSync(`${root}/payload/notices.txt`, "dev notices");
    if (!existsSync(`${root}/data`)) mkdirSync(`${root}/data`, { mode: 0o700 });
    this.env = {
      XDG_DATA_HOME: `${root}/data`,
      XDG_CONFIG_HOME: `${root}/cfg`,
      HOME: `${root}/home`,
      EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
      EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
    };
  }
  /** Runs a lifecycle or workspace command to its end. `limitKb` puts a file-size limit on it (and on a daemon it starts). */
  host(args: string[], opts: { limitKb?: number; bin?: string; timeoutMs?: number } = {}) {
    const bin = opts.bin ?? BIN;
    let r;
    if (opts.limitKb !== undefined) {
      const q = (s: string) => `'${s.replace(/'/g, `'\\''`)}'`;
      r = spawnSync("bash", ["-c", `ulimit -f ${opts.limitKb}; exec ${q(bin)} ${args.map(q).join(" ")}`], {
        env: this.env, stdio: ["ignore", "pipe", "pipe"], timeout: opts.timeoutMs ?? 90000,
      });
    } else {
      r = spawnSync(bin, args, { env: this.env, stdio: ["ignore", "pipe", "pipe"], timeout: opts.timeoutMs ?? 90000 });
    }
    const out = r.stdout?.toString() ?? "";
    const err = r.stderr?.toString() ?? "";
    let json: any = null;
    try { json = JSON.parse(out.trim().split("\n").pop() ?? ""); } catch {}
    return { status: r.status, signal: r.signal, out, err, json };
  }
  start(opts: { limitKb?: number; bin?: string; payload?: string[] } = {}) {
    return this.host(["start", ...(opts.payload ?? ["--payload-dir", `${this.root}/payload`])], opts);
  }
  stop(opts: { bin?: string } = {}) { return this.host(["stop"], opts); }
  status(opts: { bin?: string } = {}) { return this.host(["status"], opts); }
  daemonPid(): number | null {
    try {
      const rec = JSON.parse(readFileSync(`${this.root}/data/eidnara/run/host-lifecycle.json`, "utf8"));
      const pid = rec.pid as number;
      const link = spawnSync("readlink", [`/proc/${pid}/fd/2`]).stdout.toString().trim();
      if (link === `${this.root}/data/.eidnara-coordination/eidnara.log`) return pid;
      return null;
    } catch { return null; }
  }
  /** Signals the daemon this scene started, and no other process. */
  signal(sig: "KILL" | "STOP" | "CONT" | "TERM") {
    const pid = this.daemonPid();
    if (pid === null) return null;
    process.kill(pid, `SIG${sig}` as any);
    return pid;
  }
  async killAndWait() {
    const pid = this.signal("KILL");
    if (pid === null) return null;
    for (let i = 0; i < 200; i++) { if (!existsSync(`/proc/${pid}`)) break; await sleep(25); }
    return pid;
  }
  userConfig(obj: unknown | null) {
    const p = `${this.root}/cfg/eidnara/eidnara.json`;
    if (obj === null) { rmSync(p, { force: true }); return; }
    writeFileSync(p, JSON.stringify(obj));
  }
  log() { try { return readFileSync(`${this.root}/data/.eidnara-coordination/eidnara.log`, "utf8"); } catch { return ""; } }
}

export class Gateway {
  child: ChildProcess;
  lines: string[] = [];
  waiters: ((l: string | null) => void)[] = [];
  errLines: string[] = [];
  ended = false;
  exit: Promise<number | null>;
  handle = "";
  seq = 0;
  name: string;
  constructor(scene: Scene, name = "gw", opts: { bin?: string; args?: string[] } = {}) {
    this.name = name;
    this.child = spawn(opts.bin ?? BIN, ["gateway", ...(opts.args ?? [])], {
      env: { XDG_DATA_HOME: scene.env.XDG_DATA_HOME, XDG_CONFIG_HOME: scene.env.XDG_CONFIG_HOME, HOME: scene.env.HOME },
      stdio: ["pipe", "pipe", "pipe"],
    });
    createInterface({ input: this.child.stdout! }).on("line", (l) => {
      const w = this.waiters.shift();
      if (w) w(l); else this.lines.push(l);
    }).on("close", () => { this.ended = true; for (const w of this.waiters.splice(0)) w(null); });
    createInterface({ input: this.child.stderr! }).on("line", (l) => this.errLines.push(l));
    this.exit = new Promise((res) => this.child.on("exit", (code, sig) => res(code ?? (sig ? -1 : null))));
    this.child.stdin!.on("error", () => {});
  }
  next(timeoutMs = 20000): Promise<any> {
    return new Promise((res) => {
      const take = (l: string | null) => { clearTimeout(t); res(l === null ? { _ended: true } : JSON.parse(l)); };
      const t = setTimeout(() => { const i = this.waiters.indexOf(take); if (i >= 0) this.waiters.splice(i, 1); res({ _timeout: true }); }, timeoutMs);
      const l = this.lines.shift();
      if (l !== undefined) take(l);
      else if (this.ended) take(null);
      else this.waiters.push(take);
    });
  }
  send(obj: unknown) { try { this.child.stdin!.write(JSON.stringify(obj) + "\n"); } catch {} }
  async ask(obj: unknown, timeoutMs = 20000) { this.send(obj); return this.next(timeoutMs); }
  rid() { return `${this.name}-${++this.seq}`; }
  async bind(workspace: string, o: { principal?: string; session?: string; versions?: number[]; sources?: string[]; operations?: string[]; extra?: object } = {}) {
    const a = await this.ask({ bind: { request_id: this.rid(), versions: o.versions ?? [2], workspace, principal: o.principal ?? "p-1",
      host_session: o.session ?? "s-1", sources: o.sources ?? ["memory", "host_references"], operations: o.operations ?? ["find", "read", "write"], ...(o.extra ?? {}) } });
    if (a.handle) this.handle = a.handle;
    return a;
  }
  write(write_id: string, form: object, source = "memory", deadline_ms = 5000, timeoutMs = 20000) {
    return this.ask({ write: { request_id: this.rid(), handle: this.handle, source, write_id, deadline_ms, ...form } }, timeoutMs);
  }
  sendWrite(write_id: string, form: object, source = "memory", deadline_ms = 5000) {
    this.send({ write: { request_id: this.rid(), handle: this.handle, source, write_id, deadline_ms, ...form } });
  }
  find(query: string, sources = ["memory"], deadline_ms = 5000, limit = 32) {
    return this.ask({ find: { request_id: this.rid(), handle: this.handle, query, sources, limit, deadline_ms } });
  }
  read(key: string, revision: number, source = "memory", deadline_ms = 5000) {
    return this.ask({ read: { request_id: this.rid(), handle: this.handle, source, key, revision, deadline_ms } });
  }
  async close() { try { this.child.stdin!.end(); } catch {} return this.exit; }
  kill() { try { this.child.kill("SIGKILL"); } catch {} return this.exit; }
}

export const content = (summary: string, category = "FACT") => ({ category, summary, rationale: "" });
/** The results of a Find that hold `marker` in their label or any string member, and the source reports. */
export function short(a: any): string {
  if (!a) return String(a);
  if (a._timeout) return "(no answer in the wait)";
  if (a._ended) return "(output ended)";
  if (a.refusal) return `refusal:${a.refusal}`;
  if (a.outcome) return a.outcome + (a.key ? ` ${String(a.key).slice(0, 14)}@${a.revision}` : "");
  if (a.sources || a.results) {
    const reps = (a.sources ?? []).map((s: any) => `${s.source}:${s.outcome}${s.gap ? "/" + s.gap : ""}${s.freshness ? "/" + s.freshness : ""}`).join(",");
    return `find[${(a.results ?? []).length}] ${reps}`;
  }
  if (a.handle) return "bound";
  return JSON.stringify(a).slice(0, 120);
}

/** `start` run beside the caller: resolves with the command's record once it ends. */
export function startAsync(scene: Scene, opts: { limitKb?: number } = {}): Promise<any> {
  return new Promise((res) => {
    const args = ["start", "--payload-dir", `${scene.root}/payload`];
    const q = (s: string) => `'${s.replace(/'/g, `'\\''`)}'`;
    const child = opts.limitKb !== undefined
      ? spawn("bash", ["-c", `ulimit -f ${opts.limitKb}; exec ${q(BIN)} ${args.map(q).join(" ")}`], { env: scene.env, stdio: ["ignore", "pipe", "pipe"] })
      : spawn(BIN, args, { env: scene.env, stdio: ["ignore", "pipe", "pipe"] });
    let out = "";
    child.stdout!.on("data", (d) => (out += d));
    child.on("exit", () => { try { res(JSON.parse(out.trim().split("\n").pop() ?? "")); } catch { res({ raw: out }); } });
  });
}

/** How many records a fresh binding's Find names for `marker` in `source`, with the Find's words. */
export async function standing(scene: Scene, ws: string, marker: string, o: { principal?: string; source?: string; session?: string } = {}) {
  const g = new Gateway(scene, "probe");
  const b = await g.bind(ws, { principal: o.principal, session: o.session ?? "s-probe" });
  if (!g.handle) { await g.close(); return { count: -1, words: short(b), keys: [] as string[] }; }
  const src = o.source ?? "memory";
  const f = await g.find(marker, [src]);
  const keys = (f.results ?? []).map((r: any) => `${r.key}@${r.revision}`);
  await g.close();
  return { count: (f.results ?? []).length, words: short(f), keys };
}
