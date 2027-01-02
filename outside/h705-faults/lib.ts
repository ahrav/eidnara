// Driver of the outside seat h705 (attack, faults): a real `eidnara-host` daemon of the tip's debug build, linked
// ahead of libc with `syncshim.so`, under a data root of its own; gateways over standard input and output; the
// operator's commands. The scene and the gateway follow the driver of the outside seat h676 (`outside/h676-faults/lib.ts`
// on its branch), which drove the same build the same way without the library.
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { mkdirSync, writeFileSync, readFileSync, existsSync, chmodSync, rmSync, copyFileSync, truncateSync, statSync } from "node:fs";
import { createInterface } from "node:readline";

export const BIN = process.env.H705_BIN ?? (() => { throw new Error("H705_BIN names the program linked with the library"); })();
export const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

export type SyncLine = { ms: number; idx: number; role: string; pid: number; call: string; result: string; size: number; path: string; note: string };

export class Scene {
  root: string;
  ctl: string;
  env: Record<string, string>;
  planId = 0;
  constructor(root: string) {
    this.root = root;
    mkdirSync(`${root}/payload/bin`, { recursive: true });
    mkdirSync(`${root}/cfg/eidnara`, { recursive: true });
    mkdirSync(`${root}/home/h705`, { recursive: true });
    chmodSync(root, 0o700);
    writeFileSync(`${root}/payload/bin/tool`, "#dev-binary-bytes");
    chmodSync(`${root}/payload/bin/tool`, 0o700);
    writeFileSync(`${root}/payload/notices.txt`, "dev notices");
    if (!existsSync(`${root}/data`)) mkdirSync(`${root}/data`, { mode: 0o700 });
    this.ctl = `${root}/home/h705`;
    writeFileSync(`${this.ctl}/root`, `${root}/data`);
    writeFileSync(`${this.ctl}/on`, "");
    this.env = {
      XDG_DATA_HOME: `${root}/data`,
      XDG_CONFIG_HOME: `${root}/cfg`,
      HOME: `${root}/home`,
      EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
      EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
    };
  }
  host(args: string[], opts: { timeoutMs?: number } = {}) {
    const r = spawnSync(BIN, args, { env: this.env, stdio: ["ignore", "pipe", "pipe"], timeout: opts.timeoutMs ?? 90000 });
    const out = r.stdout?.toString() ?? "";
    const err = r.stderr?.toString() ?? "";
    let json: any = null;
    try { json = JSON.parse(out.trim().split("\n").pop() ?? ""); } catch {}
    return { status: r.status, signal: r.signal, out, err, json };
  }
  hostAsync(args: string[], timeoutMs = 60000): Promise<{ status: number | null; out: string; err: string; timedOut: boolean }> {
    return new Promise((res) => {
      const c = spawn(BIN, args, { env: this.env, stdio: ["ignore", "pipe", "pipe"] });
      let out = "", err = "", timedOut = false;
      const t = setTimeout(() => { timedOut = true; try { c.kill("SIGKILL"); } catch {} }, timeoutMs);
      c.stdout!.on("data", (d) => (out += d)); c.stderr!.on("data", (d) => (err += d));
      c.on("exit", (code) => { clearTimeout(t); res({ status: code, out, err, timedOut }); });
    });
  }
  start() { return this.host(["start", "--payload-dir", `${this.root}/payload`]); }
  stop() { return this.host(["stop"]); }
  status() { return this.host(["status"]); }
  daemonPid(): number | null {
    try {
      const rec = JSON.parse(readFileSync(`${this.root}/data/eidnara/run/host-lifecycle.json`, "utf8"));
      const pid = rec.pid as number;
      const link = spawnSync("readlink", [`/proc/${pid}/fd/2`]).stdout.toString().trim();
      if (link === `${this.root}/data/.eidnara-coordination/eidnara.log`) return pid;
      return null;
    } catch { return null; }
  }
  /** Ends the daemon this scene started, and no other process, with SIGKILL. */
  async killAndWait() {
    const pid = this.daemonPid();
    if (pid === null) return null;
    process.kill(pid, "SIGKILL");
    for (let i = 0; i < 400; i++) { if (!existsSync(`/proc/${pid}`)) break; await sleep(25); }
    return pid;
  }
  /** Orders the library: the `ordinal`-th sync call from now of a path that ends with `suffix`, in the daemon. */
  arm(mode: "eio" | "lie" | "none" | "rzero" | "rold" | "reio", ordinal = 1, suffix = "*", role = "daemon") {
    this.planId++;
    writeFileSync(`${this.ctl}/plan.tmp`, `${this.planId} ${role} ${mode} ${ordinal} ${suffix}\n`);
    spawnSync("mv", [`${this.ctl}/plan.tmp`, `${this.ctl}/plan`]);
    return this.planId;
  }
  /** Orders the library: the `ordinal`-th read from now, at `offset`, of a path that ends with `suffix`, in the daemon. */
  armAt(mode: "rzero" | "rold" | "reio", offset: number, ordinal: number, suffix: string, role = "daemon") {
    this.planId++;
    writeFileSync(`${this.ctl}/plan.tmp`, `${this.planId} ${role} ${mode} ${ordinal} ${suffix} ${offset}\n`);
    spawnSync("mv", [`${this.ctl}/plan.tmp`, `${this.ctl}/plan`]);
    return this.planId;
  }
  /** Has the library write each read of a file under the data root to its log, or not. */
  rlog(on: boolean) { if (on) writeFileSync(`${this.ctl}/rlog`, ""); else rmSync(`${this.ctl}/rlog`, { force: true }); }
  /** Keeps a copy of every file under the data root as it stands now: "yesterday", which a read can be given. */
  yesterday() {
    rmSync(`${this.ctl}/yesterday`, { recursive: true, force: true });
    mkdirSync(`${this.ctl}/yesterday`, { recursive: true });
    const files = spawnSync("find", [`${this.root}/data`, "-type", "f"]).stdout.toString().trim().split("\n").filter(Boolean);
    for (const f of files) { try { copyFileSync(f, `${this.ctl}/yesterday/${f.replaceAll("/", "%")}`); } catch {} }
    return files.length;
  }
  mark(text: string) { spawnSync("bash", ["-c", `printf '# %s\\n' "$1" >> "$2"`, "mark", text, `${this.ctl}/log`]); }
  /** With no process of the scene alive: forgets that a sync lied, so that a daemon started next is not held. */
  forget() { rmSync(`${this.ctl}/state`, { force: true }); rmSync(`${this.ctl}/lied`, { force: true }); rmSync(`${this.ctl}/plan`, { force: true }); }
  lied(): string | null { try { return readFileSync(`${this.ctl}/lied`, "utf8"); } catch { return null; } }
  /** Behind the kill: the file whose sync did nothing gets the bytes of its last real sync, none where it had none. */
  putBack(path: string): string {
    const before = existsSync(path) ? statSync(path).size : -1;
    const shadow = before < 0 ? "" : `${this.ctl}/shadow/i-${statSync(path).dev}-${statSync(path).ino}`;
    if (before < 0) return `${path.replace(this.root + "/data/", "")}: gone by name`;
    if (statSync(path).isDirectory()) return `${path.replace(this.root + "/data/", "")}: a directory, its names stand`;
    if (existsSync(shadow)) { spawnSync("cp", ["--", shadow, path]); truncateSync(path, statSync(shadow).size); return `${path.replace(this.root + "/data/", "")}: ${before} -> ${statSync(path).size} bytes (its last real sync)`; }
    truncateSync(path, 0);
    return `${path.replace(this.root + "/data/", "")}: ${before} -> 0 bytes (it never had a real sync)`;
  }
  syncs(): SyncLine[] {
    let text = "";
    try { text = readFileSync(`${this.ctl}/log`, "utf8"); } catch {}
    const rows: SyncLine[] = [];
    for (const l of text.split("\n")) {
      if (!l) continue;
      if (l.startsWith("#")) { rows.push({ ms: 0, idx: 0, role: "#", pid: 0, call: "#", result: "#", size: 0, path: l.slice(2), note: "" }); continue; }
      const f = l.split(" ");
      rows.push({ ms: +f[0], idx: +f[1], role: f[2], pid: +f[3], call: f[4], result: f[5], size: +f[6], path: f[7].replace(this.root + "/data/", ""), note: f.slice(8).join(" ") });
    }
    return rows;
  }
  log() { try { return readFileSync(`${this.root}/data/.eidnara-coordination/eidnara.log`, "utf8"); } catch { return ""; } }
  grep(marker: string): string[] {
    return spawnSync("grep", ["-rlaF", marker, `${this.root}/data`]).stdout.toString().trim().split("\n").filter(Boolean).map((p) => p.replace(this.root + "/data/", ""));
  }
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
  constructor(scene: Scene, name = "gw") {
    this.name = name;
    this.child = spawn(BIN, ["gateway"], {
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
  async bind(workspace: string, o: { principal?: string; session?: string; operations?: string[] } = {}) {
    const a = await this.ask({ bind: { request_id: this.rid(), versions: [2], workspace, principal: o.principal ?? "p-1",
      host_session: o.session ?? "s-1", sources: ["memory"], operations: o.operations ?? ["find", "read", "write"] } });
    if (a.handle) this.handle = a.handle;
    return a;
  }
  write(write_id: string, form: object, deadline_ms = 5000, timeoutMs = 20000) {
    return this.ask({ write: { request_id: this.rid(), handle: this.handle, source: "memory", write_id, deadline_ms, ...form } }, timeoutMs);
  }
  find(query: string, deadline_ms = 5000) {
    return this.ask({ find: { request_id: this.rid(), handle: this.handle, query, sources: ["memory"], limit: 32, deadline_ms } });
  }
  read(key: string, revision: number, deadline_ms = 5000) {
    return this.ask({ read: { request_id: this.rid(), handle: this.handle, source: "memory", key, revision, deadline_ms } });
  }
  capture(form: object, deadline_ms = 5000, timeoutMs = 20000) {
    return this.ask({ capture: { request_id: this.rid(), handle: this.handle, deadline_ms, ...form } }, timeoutMs);
  }
  async close() { try { this.child.stdin!.end(); } catch {} return this.exit; }
  kill() { try { this.child.kill("SIGKILL"); } catch {} return this.exit; }
}

export const content = (summary: string, category = "FACT") => ({ category, summary, rationale: "" });
export const put = (text: string) => ({ put: { content: content(text) } });

/** An answer in few words, with its own words kept. */
export function short(a: any): string {
  if (!a) return String(a);
  if (a._timeout) return "(no answer in the wait)";
  if (a._ended) return "(output ended)";
  if (a.refusal) return `refusal:${a.refusal}`;
  if (a.outcome) {
    const text = a.content?.summary ? ` "${String(a.content.summary).slice(0, 60)}"` : "";
    return a.outcome + (a.cause ? `/${a.cause}` : "") + (a.key ? ` ${String(a.key).slice(0, 12)}@${a.revision}` : "") + text;
  }
  if (a.sources || a.results) {
    const reps = (a.sources ?? []).map((s: any) => `${s.source}:${s.outcome}${s.gap ? "/" + s.gap : ""}${s.freshness ? "/" + s.freshness : ""}`).join(",");
    return `find[${(a.results ?? []).length}] ${reps}`;
  }
  if (a.handle) return "bound";
  return JSON.stringify(a).slice(0, 160);
}

/** Binds a fresh gateway, and sends the Bind again while the daemon is not ready for it. */
export async function bound(sc: Scene, name: string, ws = "ws", o: { principal?: string; session?: string; operations?: string[] } = {}) {
  let last: any = null;
  for (let i = 0; i < 40; i++) {
    const g = new Gateway(sc, name);
    last = await g.bind(ws, o);
    if (g.handle) return g;
    await g.close();
    await sleep(250);
  }
  throw new Error(`bind of ${name} refused: ${JSON.stringify(last)}`);
}
