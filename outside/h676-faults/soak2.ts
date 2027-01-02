// A second soak of seat h676: as soak.ts, and beside the four hosts an operator's hand that erases standing records
// with `workspace erase-record`, and on each host the capture road (offer, work, result) with a scripted function in
// the model's place. No command blocks the hosts: starts and erases run beside them.
import { Scene, Gateway, content, short, sleep, BIN } from "./lib.ts";
import { appendFileSync, mkdirSync, rmSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";

const SCR = process.env.H676_SCRATCH!;
const SECONDS = Number(process.env.H676_SOAK_SECONDS ?? 240);
const HOSTS = Number(process.env.H676_SOAK_HOSTS ?? 4);
const SEED = Number(process.env.H676_SOAK_SEED ?? 1);
const root = `${SCR}/sk${SEED}`;
if (existsSync(root)) rmSync(root, { recursive: true, force: true });
const sc = new Scene(root);
let rngState = (SEED * 2654435761) % 4294967296;
const rnd = () => { rngState = (rngState * 1664525 + 1013904223) % 4294967296; return rngState / 4294967296; };
const pick = (n: number) => Math.floor(rnd() * n);
const violations: string[] = [];
const violate = (s: string) => { violations.push(s); console.log("VIOLATION " + s); };
const counts: Record<string, number> = {};
const count = (k: string) => { counts[k] = (counts[k] ?? 0) + 1; };
let ending = false;
const OPS = { operations: ["find", "read", "write", "capture", "infer"] };

async function run(args: string[]): Promise<{ status: number | null; out: string; err: string; json: any }> {
  const c = Bun.spawn([BIN, ...args], { env: sc.env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [out, err, status] = await Promise.all([new Response(c.stdout).text(), new Response(c.stderr).text(), c.exited]);
  let json: any = null;
  try { json = JSON.parse(out.trim().split("\n").pop() ?? ""); } catch {}
  return { status, out, err, json };
}
const start = () => run(["start", "--payload-dir", `${sc.root}/payload`]);
function model(prompt: string): string {
  const p = JSON.parse(prompt);
  return JSON.stringify({ version: 1, decisions: p.messages.map((m: any) => ({ message_id: m.id, memories: m.role === "user" ? [{ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" }] : [] })) });
}

type Rec = { word: string; key: string; rev: number; state: "standing" | "retired" | "erased"; text: string; busy: boolean; wid: string; first: string };
type Stmt = { word: string; id: string; text: string; offered: boolean };

class Host {
  g: Gateway | null = null;
  recs: Rec[] = [];
  stmts: Stmt[] = [];
  n = 0;
  constructor(public id: number) {}
  async gateway(): Promise<Gateway> {
    while (true) {
      if (this.g && !this.g.ended) return this.g;
      const g = new Gateway(sc, `h${this.id}`);
      const b = await g.bind("ws", { session: `s-${this.id}`, ...OPS });
      if (g.handle) { this.g = g; count("binds"); return g; }
      count(`bind:${short(b)}`);
      await g.close();
      await sleep(100);
    }
  }
  async ask(kind: "write" | "capture", make: (g: Gateway) => object): Promise<any> {
    for (let tries = 1; ; tries++) {
      const g = await this.gateway();
      const a = await g.ask(make(g), 8000);
      if (a._ended || a._timeout) { count(`${kind}:no answer`); this.g = null; g.kill(); continue; }
      if (a.outcome === "unavailable") { count(`${kind}:unavailable`); await sleep(50 + pick(150)); continue; }
      if (tries > 1) count(`${kind}:settled by a resend`);
      return a;
    }
  }
  settle(id: string, form: object) {
    return this.ask("write", (g) => ({ write: { request_id: g.rid(), handle: g.handle, source: "memory", write_id: id, deadline_ms: 2000, ...form } }));
  }
  async step() {
    const act = pick(12);
    const free = this.recs.filter((r) => r.state === "standing" && !r.busy);
    if (act < 3 || (free.length === 0 && act < 9)) {
      const n = this.n++; const word = `zk${this.id}q${n}v`;
      const text = `the ${word} bolt is torqued to ${pick(90) + 10} newton metres`;
      const a = await this.settle(`w${this.id}-${n}`, { put: { content: content(text) } });
      if (a.outcome !== "written") return violate(`host ${this.id}: put ${word} settled as ${JSON.stringify(a)}`);
      if (this.recs.find((r) => r.key === a.key)) return violate(`host ${this.id}: put ${word} answered a key that another put of its own has`);
      this.recs.push({ word, key: a.key, rev: a.revision, state: "standing", text, busy: false, wid: `w${this.id}-${n}`, first: text });
      count("puts");
    } else if (act < 5) {
      const r = free[pick(free.length)]; r.busy = true;
      const text = `the ${r.word} bolt is torqued to ${pick(90) + 10} newton metres, checked ${r.rev} time(s)`;
      const a = await this.settle(`c-${r.wid}-${r.rev}`, { correct: { key: r.key, revision: r.rev, content: content(text) } });
      if (a.outcome !== "written" || a.key !== r.key || a.revision !== r.rev + 1) violate(`host ${this.id}: correct of ${r.word}@${r.rev} settled as ${JSON.stringify(a)}`);
      else { r.rev += 1; r.text = text; count("corrects"); }
      r.busy = false;
    } else if (act < 6) {
      const r = free[pick(free.length)]; r.busy = true;
      const a = await this.settle(`r-${r.wid}`, { retire: { key: r.key, revision: r.rev } });
      if (a.outcome !== "written") violate(`host ${this.id}: retire of ${r.word}@${r.rev} settled as ${JSON.stringify(a)}`);
      else { r.state = "retired"; count("retires"); }
      r.busy = false;
    } else if (act < 9) {
      const idle = this.recs.filter((r) => !r.busy);
      if (idle.length) { const r = idle[pick(idle.length)]; r.busy = true; await this.check(r, await this.gateway(), false); r.busy = false; }
    } else if (act < 10) {
      const sn = this.n++; const word = `st${this.id}w${sn}k`;
      const s: Stmt = { word, id: `p${this.id}-${sn}`, text: `Tag every build of the ${word} service with its commit.`, offered: false };
      this.stmts.push(s);
      const a = await this.ask("capture", (g) => ({ capture: { request_id: g.rid(), handle: g.handle, deadline_ms: 2000, offer: { parts: [{ id: s.id, by: "user", text: s.text }] } } }));
      if (a.outcome !== "accepted") violate(`host ${this.id}: offer of ${word} settled as ${JSON.stringify(a)}`);
      else { s.offered = true; count("offers"); }
    } else {
      await this.work();
    }
  }
  /** One `work` and, where a piece comes, its `result` from the scripted function, once; a lost answer is left. */
  async work(): Promise<string> {
    const g = await this.gateway();
    const w = await g.ask({ capture: { request_id: g.rid(), handle: g.handle, deadline_ms: 2000, work: {} } }, 8000);
    if (w._ended || w._timeout) { count("work:no answer"); this.g = null; g.kill(); return "none"; }
    if (w.outcome !== "work") { count(`work:${w.outcome ?? w.refusal}`); return String(w.outcome); }
    const r = await g.ask({ capture: { request_id: g.rid(), handle: g.handle, deadline_ms: 2000, result: { work_id: w.work_id, output: model(w.prompt) } } }, 8000);
    if (r._ended || r._timeout) { count("result:no answer"); this.g = null; g.kill(); return "work"; }
    count(`result:${r.outcome ?? r.refusal}`);
    return "work";
  }
  async check(r: Rec, g: Gateway, final: boolean) {
    const f = await g.find(r.word, ["memory"], 2000);
    const rd = await g.read(r.key, r.rev, "memory", 2000);
    if (f._ended || f._timeout || rd._ended || rd._timeout) { count("read:no answer"); if (!final) { this.g = null; g.kill(); } return false; }
    const rep = f.sources?.[0]?.outcome;
    const n = (f.results ?? []).length;
    const gone = r.state !== "standing";
    if (rep === "complete") {
      count("finds complete");
      if (!gone && !(n === 1 && f.results[0].key === r.key && f.results[0].revision === r.rev)) violate(`host ${this.id}: Find of standing ${r.word}@${r.rev} names ${JSON.stringify(f.results)}`);
      if (gone && n !== 0) violate(`host ${this.id}: Find of ${r.state} ${r.word} names ${JSON.stringify(f.results)}`);
    } else { count(`find:${rep}`); if (n > 1 || (gone && n > 0)) violate(`host ${this.id}: a ${rep} Find of ${r.state} ${r.word} names ${JSON.stringify(f.results)}`); }
    if (rd.outcome === "content") {
      count("reads content");
      if (gone) violate(`host ${this.id}: Read of ${r.state} ${r.word}@${r.rev} gives content «${rd.content?.summary}»`);
      else if (rd.content?.summary !== r.text) violate(`host ${this.id}: Read of ${r.word}@${r.rev} gives «${rd.content?.summary}» for «${r.text}»`);
    } else if (rd.outcome === "missing") {
      count("reads missing");
      if (!gone) violate(`host ${this.id}: Read of standing ${r.word}@${r.rev} answers missing`);
    } else if (rd.outcome === "unavailable") { count("read:unavailable"); return false; }
    else violate(`host ${this.id}: Read of ${r.state} ${r.word}@${r.rev} answers ${JSON.stringify(rd).slice(0, 200)}`);
    return rep === "complete";
  }
}

/** The operator: erases a standing record that no host works on, and runs the command again until it is applied. */
async function operator(hosts: Host[]) {
  while (!ending) {
    await sleep(300 + pick(1500));
    const h = hosts[pick(hosts.length)];
    const free = h.recs.filter((r) => r.state === "standing" && !r.busy);
    if (!free.length) continue;
    const r = free[pick(free.length)]; r.busy = true;
    for (let tries = 0; ; tries++) {
      const e = await run(["workspace", "erase-record", "--workspace", "ws", "--key", r.key, "--operator", "op"]);
      if (e.json?.state === "done" || e.json?.state === "pending") { count(`erase applied:${e.json.state}`); break; }
      count(/nothing was written/.test(e.err) ? "erase:nothing was written" : /outcome unknown/.test(e.err) ? "erase:outcome unknown" : `erase:${e.err.trim().slice(0, 60)}`);
      if (/status 2|requires/.test(e.err) || tries > 200) { violate(`erase of ${r.word}: ${e.status} ${e.err.trim().slice(0, 200)}`); break; }
      await sleep(150);
    }
    r.state = "erased"; r.busy = false;
  }
}

async function chaos(hosts: Host[]) {
  while (!ending) {
    await sleep(400 + pick(2200));
    if (ending) break;
    const what = pick(13);
    if (what === 10) {
      const r = await run(["restart", "--payload-dir", `${sc.root}/payload`]); count(`restart:${r.json?.state}/${r.json?.reason}`);
      if (r.json?.state !== "running") { const again = await start(); count(`start behind it:${again.json?.state}/${again.json?.reason}`); }
    } else if (what >= 11) {
      const r = await run(["stop"]); count(`stop:${r.json?.state}/${r.json?.reason}`);
      if (pick(2) === 0) await sleep(pick(800));
      const again = await start(); count(`start behind a stop:${again.json?.state}/${again.json?.reason}`);
    } else if (what < 4) {
      await sc.killAndWait(); count("daemon kills");
      if (pick(3) === 0) await sleep(pick(1200));
      const st = await start();
      if (st.json?.state !== "running") { const again = await start(); count(`start:${st.json?.state}/${st.json?.reason} then ${again.json?.state}/${again.json?.reason}`); }
    } else if (what < 7) {
      sc.signal("STOP"); count("daemon holds");
      await sleep(200 + pick(2600));
      sc.signal("CONT");
    } else if (what < 9) {
      const h = hosts[pick(hosts.length)];
      if (h.g) { h.g.kill(); count("gateway kills"); }
    } else {
      await sc.killAndWait();
      const p = start();
      await sleep(60 + pick(500));
      await sc.killAndWait(); count("kills inside a start");
      await p;
      await start();
    }
  }
}

const t0 = Date.now();
const st = await start();
console.log(`soak2 seed ${SEED}: ${HOSTS} hosts, ${SECONDS} s; start -> ${st.json?.state}/${st.json?.reason}`);
const hosts = Array.from({ length: HOSTS }, (_, i) => new Host(i));
const running = hosts.map(async (h) => { while (!ending) { await h.step(); } });
const hands = [chaos(hosts), operator(hosts)];
await sleep(SECONDS * 1000);
ending = true;
await Promise.all(hands);
await Promise.all(running);
// the end: one more kill and start, which ends every lease and every rest; then each host asks for work until idle
sc.signal("CONT");
await sc.killAndWait();
await start();
for (const h of hosts) {
  let idle = 0;
  for (let i = 0; i < 60 && idle < 3; i++) { const w = await h.work(); if (w === "work") idle = 0; else { idle++; await sleep(700); } }
}
const fresh = new Gateway(sc, "end");
for (let i = 0; i < 50 && !fresh.handle; i++) { await fresh.bind("ws", { session: "s-end", ...OPS }); if (!fresh.handle) await sleep(200); }
let asked = 0, unsettled = 0, notDone = 0, kept = 0, twice = 0, unstored = 0, stmts = 0;
for (const h of hosts) {
  for (const r of h.recs) {
    let whole = false;
    for (let i = 0; i < 30 && !whole; i++) { whole = await h.check(r, fresh, true); if (!whole) await sleep(200); }
    asked++; if (!whole) unsettled++;
    if (r.state === "erased") {
      let e = await run(["workspace", "erase-record", "--workspace", "ws", "--key", r.key, "--operator", "op"]);
      for (let i = 0; i < 25 && e.status !== 0; i++) { await sleep(700); e = await run(["workspace", "erase-record", "--workspace", "ws", "--key", r.key, "--operator", "op"]); }
      if (e.status !== 0) { notDone++; continue; }
      const files = spawnSync("grep", ["-rlaF", r.word, `${sc.root}/data`]).stdout.toString().trim();
      if (files) { kept++; violate(`erased ${r.word}: behind done these files hold the word: ${files.replaceAll(sc.root + "/data/", "").split("\n").join(",")}`); }
      const again = await fresh.write(r.wid, { put: { content: content(r.first) } });
      if (again.refusal !== "write_id_reused") violate(`erased ${r.word}: its put sent again answers ${JSON.stringify(again)}`);
    }
  }
  for (const s of h.stmts.filter((s) => s.offered)) {
    stmts++;
    let f = await fresh.find(s.word, ["memory"], 2000);
    for (let i = 0; i < 20 && f.sources?.[0]?.outcome !== "complete"; i++) { await sleep(200); f = await fresh.find(s.word, ["memory"], 2000); }
    const n = (f.results ?? []).length;
    if (n > 1) { twice++; violate(`statement ${s.word} stands ${n} times: ${JSON.stringify(f.results)}`); }
    if (n === 0) unstored++;
  }
}
await fresh.close();
for (const h of hosts) if (h.g) await h.g.close();
const all = hosts.flatMap((h) => h.recs);
const by = (s: string) => all.filter((r) => r.state === s).length;
const line = { seed: SEED, seconds: SECONDS, hosts: HOSTS, records: all.length, standing: by("standing"), retired: by("retired"), erased: by("erased"), erasesNotDoneInTheWait: notDone, filesHoldingAnErasedWord: kept, statements: stmts, statementsTwice: twice, statementsNamedByNoFind: unstored, asked, unsettled, counts, violations };
appendFileSync(`${process.env.HOME}/research/outside/h676/soak2.jsonl`, JSON.stringify(line) + "\n");
console.log(JSON.stringify(line, null, 1).slice(0, 4000));
console.log(`soak2 seed ${SEED} ended after ${Math.round((Date.now() - t0) / 1000)} s: ${all.length} records, ${stmts} statements, ${violations.length} violation(s)`);
await run(["stop"]); await sc.killAndWait();
if (violations.length === 0) rmSync(root, { recursive: true, force: true });
process.exit(violations.length ? 1 : 0);
