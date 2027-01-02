// A third soak of seat h676, for O4.5's last clause: four hosts write, correct, retire, find and read while an
// operator's hand turns memory off and on in the daemon's user file and archives and restores the workspace, and a
// fifth hand kills and holds the daemon and kills gateways. A host whose write is answered `denied` owes it: it ends
// its gateway, binds anew and sends the same write again, as the contract's row for `denied` says. Every answer is
// held to what the binding may serve: one made while memory was off, and any one while the archive stands, serves
// nothing; one made while memory was on, with no archive, serves what the host's settled writes left.
import { Scene, Gateway, content, short, sleep, BIN } from "./lib.ts";
import { appendFileSync, rmSync, existsSync } from "node:fs";

const SCR = process.env.H676_SCRATCH!;
const SECONDS = Number(process.env.H676_SOAK_SECONDS ?? 240);
const HOSTS = Number(process.env.H676_SOAK_HOSTS ?? 4);
const SEED = Number(process.env.H676_SOAK_SEED ?? 1);
const root = `${SCR}/sw${SEED}`;
if (existsSync(root)) rmSync(root, { recursive: true, force: true });
const sc = new Scene(root);
let rngState = (SEED * 2654435761) % 4294967296;
const rnd = () => { rngState = (rngState * 1664525 + 1013904223) % 4294967296; return rngState / 4294967296; };
const pick = (n: number) => Math.floor(rnd() * n);
const violations: string[] = [];
const T0 = Date.now();
const at = () => ((Date.now() - T0) / 1000).toFixed(2);
const events: string[] = [];
const note = (e: string) => { events.push(`${at()} ${e}`); };
const violate = (s: string) => { const line = `${s} [at ${at()} s; last events: ${events.slice(-10).join(" | ")}]`; violations.push(line); console.log("VIOLATION " + line); };
const counts: Record<string, number> = {};
const count = (k: string) => { counts[k] = (counts[k] ?? 0) + 1; };
let ending = false;
// The switches as the operator's hand has set them, and a count that moves at the start and at the end of each change:
// an answer whose request saw the count move is held to nothing.
const sw = { off: false, archived: false, moves: 0 };

async function run(args: string[]): Promise<{ status: number | null; out: string; err: string; json: any }> {
  const c = Bun.spawn([BIN, ...args], { env: sc.env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [out, err, status] = await Promise.all([new Response(c.stdout).text(), new Response(c.stderr).text(), c.exited]);
  let json: any = null;
  try { json = JSON.parse(out.trim().split("\n").pop() ?? ""); } catch {}
  return { status, out, err, json };
}
const start = () => run(["start", "--payload-dir", `${sc.root}/payload`]);

type Rec = { word: string; key: string; rev: number; state: "standing" | "retired"; text: string };

class Host {
  g: Gateway | null = null;
  /** Whether the binding was made with memory off; `null` where a change of the switch crossed the Bind. */
  madeOff: boolean | null = null;
  boundAt = "";
  recs: Rec[] = [];
  n = 0;
  constructor(public id: number) {}
  async gateway(): Promise<Gateway> {
    while (true) {
      if (this.g && !this.g.ended) return this.g;
      const g = new Gateway(sc, `h${this.id}`);
      const before = { ...sw };
      const b = await g.bind("ws", { session: `s-${this.id}` });
      if (g.handle) {
        this.g = g; count("binds"); this.boundAt = at();
        this.madeOff = before.moves === sw.moves && sw.moves % 2 === 0 ? before.off : null;
        return g;
      }
      count(`bind:${short(b)}`);
      await g.close();
      await sleep(100);
    }
  }
  drop() { if (this.g) { this.g.kill(); this.g = null; } }
  /** Sends a write until it is settled. `denied` is owed: a new binding, and the same write again. */
  async settle(id: string, form: object): Promise<any> {
    for (let tries = 1; ; tries++) {
      const g = await this.gateway();
      const before = { ...sw }, madeOff = this.madeOff;
      const a = await g.ask({ write: { request_id: g.rid(), handle: g.handle, source: "memory", write_id: id, deadline_ms: 2000, ...form } }, 8000);
      const steady = before.moves === sw.moves && sw.moves % 2 === 0 && madeOff !== null;
      if (a._ended || a._timeout) { count("write:no answer"); this.drop(); continue; }
      if (a.outcome === "unavailable") { count("write:unavailable"); await sleep(50 + pick(150)); continue; }
      if (a.outcome === "denied") {
        count("write:denied (owed)");
        if (steady && madeOff === false && !before.archived) violate(`host ${this.id}: write ${id} denied on a binding made with memory on and no archive`);
        if (this.recs.length && !g.ended) await this.check(this.recs[pick(this.recs.length)], g, madeOff, false);
        this.drop(); await sleep(200 + pick(300)); continue;
      }
      if (steady && (madeOff === true || before.archived)) violate(`host ${this.id}: write ${id} answered ${JSON.stringify(a)} on a binding ${madeOff ? "made with memory off" : "under an archive"}`);
      if (tries > 1) count("write:settled by a resend");
      return a;
    }
  }
  async step() {
    const act = pick(10);
    const standing = this.recs.filter((r) => r.state === "standing");
    if (act < 3 || standing.length === 0) {
      const n = this.n++, word = `zk${this.id}q${n}v`;
      const text = `the ${word} bolt is torqued to ${pick(90) + 10} newton metres`;
      const a = await this.settle(`w${this.id}-${n}`, { put: { content: content(text) } });
      if (a.outcome !== "written") return violate(`host ${this.id}: put ${word} settled as ${JSON.stringify(a)}`);
      if (this.recs.find((r) => r.key === a.key)) return violate(`host ${this.id}: put ${word} answered a key that another put of its own has`);
      this.recs.push({ word, key: a.key, rev: a.revision, state: "standing", text });
      count("puts");
    } else if (act < 5) {
      const r = standing[pick(standing.length)];
      const text = `the ${r.word} bolt is torqued to ${pick(90) + 10} newton metres, checked ${r.rev} time(s)`;
      const a = await this.settle(`c-${r.key}-${r.rev}`, { correct: { key: r.key, revision: r.rev, content: content(text) } });
      if (a.outcome !== "written" || a.key !== r.key || a.revision !== r.rev + 1) return violate(`host ${this.id}: correct of ${r.word}@${r.rev} settled as ${JSON.stringify(a)}`);
      r.rev += 1; r.text = text; count("corrects");
    } else if (act < 6) {
      const r = standing[pick(standing.length)];
      const a = await this.settle(`r-${r.key}`, { retire: { key: r.key, revision: r.rev } });
      if (a.outcome !== "written") return violate(`host ${this.id}: retire of ${r.word}@${r.rev} settled as ${JSON.stringify(a)}`);
      r.state = "retired"; count("retires");
    } else {
      const r = this.recs[pick(this.recs.length)];
      const g = await this.gateway();
      await this.check(r, g, this.madeOff, false);
    }
  }
  /** A Find and a Read of `r` on a binding, held to what that binding may serve while the switches stand still. */
  async check(r: Rec, g: Gateway, madeOff: boolean | null, final: boolean) {
    const before = { ...sw };
    const f = await g.find(r.word, ["memory"], 2000);
    const rd = await g.read(r.key, r.rev, "memory", 2000);
    if (f._ended || f._timeout || rd._ended || rd._timeout) { count("read:no answer"); if (!final) this.drop(); return false; }
    if (before.moves !== sw.moves || sw.moves % 2 !== 0 || madeOff === null) { count("answers held to nothing (a switch moved)"); return false; }
    const rep = f.sources?.[0]?.outcome, n = (f.results ?? []).length;
    const dark = madeOff || before.archived;
    if (dark) {
      count(before.archived ? "asked under an archive" : "asked on a binding made with memory off");
      if (n > 0) violate(`host ${this.id}: a Find on a binding ${madeOff ? "made with memory off" : "under an archive"} names ${r.state} ${r.word}: ${JSON.stringify(f.results)}`);
      if (rd.outcome === "content") violate(`host ${this.id}: a Read on a binding ${madeOff ? "made with memory off" : "under an archive"} gives ${r.state} ${r.word}`);
      return false;
    }
    if (rep === "complete") {
      count("finds complete");
      if (r.state === "standing" && !(n === 1 && f.results[0].key === r.key && f.results[0].revision === r.rev)) violate(`host ${this.id}: Find of standing ${r.word}@${r.rev} names ${JSON.stringify(f.results)} (memory on, no archive; binding ${final ? "fresh" : "made at " + this.boundAt + " s"}; gateway log: ${g.errLines.slice(-3).join(" ").slice(0, 300)})`);
      if (r.state === "retired" && n !== 0) violate(`host ${this.id}: Find of retired ${r.word} names ${JSON.stringify(f.results)}`);
    } else { count(`find:${rep}`); if (n > 1 || (r.state === "retired" && n > 0)) violate(`host ${this.id}: a ${rep} Find of ${r.state} ${r.word} names ${JSON.stringify(f.results)}`); }
    if (rd.outcome === "content") {
      count("reads content");
      if (r.state === "retired") violate(`host ${this.id}: Read of retired ${r.word}@${r.rev} gives content`);
      else if (rd.content?.summary !== r.text) violate(`host ${this.id}: Read of ${r.word}@${r.rev} gives «${rd.content?.summary}» for «${r.text}»`);
    } else if (rd.outcome === "missing") {
      count("reads missing");
      if (r.state === "standing") violate(`host ${this.id}: Read of standing ${r.word}@${r.rev} answers missing (memory on, no archive)`);
    } else if (rd.outcome === "unavailable") { count("read:unavailable"); return false; }
    else violate(`host ${this.id}: Read of ${r.state} ${r.word}@${r.rev} answers ${JSON.stringify(rd).slice(0, 200)}`);
    return rep === "complete";
  }
}

/** The operator's hand on the two switches. */
async function switches() {
  while (!ending) {
    await sleep(1500 + pick(4000));
    if (ending) break;
    sw.moves++;
    if (pick(2) === 0) {
      sw.off = !sw.off;
      sc.userConfig(sw.off ? { memory: { enabled: false } } : null); note(sw.off ? "memory off written" : "memory file removed");
      count(sw.off ? "memory turned off" : "memory turned on");
      await sleep(500);
    } else {
      const act = sw.archived ? "restore" : "archive", want = sw.archived ? "open" : "archived";
      for (let tries = 0; tries < 400; tries++) {
        const e = await run(["workspace", act, "--workspace", "ws", "--operator", "op"]);
        if (e.json?.state === want) break;
        count(`${act}:${e.err.trim().replace(/;.*$/, "").slice(0, 70) || e.status}`);
        await sleep(150);
      }
      sw.archived = !sw.archived; note(sw.archived ? "archive confirmed" : "restore confirmed");
      count(sw.archived ? "archives" : "restores");
      await sleep(300);
    }
    sw.moves++;
  }
}

async function chaos(hosts: Host[]) {
  while (!ending) {
    await sleep(400 + pick(2200));
    if (ending) break;
    const what = pick(10);
    if (what < 4) {
      await sc.killAndWait(); count("daemon kills"); note("daemon killed");
      if (pick(3) === 0) await sleep(pick(1200));
      const st = await start();
      if (st.json?.state !== "running") { const again = await start(); count(`start:${st.json?.state}/${st.json?.reason} then ${again.json?.state}/${again.json?.reason}`); }
    } else if (what < 7) {
      sc.signal("STOP"); count("daemon holds"); note("daemon held");
      await sleep(200 + pick(2600));
      sc.signal("CONT"); note("daemon goes on");
    } else if (what < 9) {
      const h = hosts[pick(hosts.length)];
      if (h.g) { h.drop(); count("gateway kills"); }
    } else {
      await sc.killAndWait();
      const p = start();
      await sleep(60 + pick(500));
      await sc.killAndWait(); count("kills inside a start"); note("daemon killed inside a start");
      await p;
      await start();
    }
  }
}

const t0 = Date.now();
const st = await start();
console.log(`soak3 seed ${SEED}: ${HOSTS} hosts, ${SECONDS} s; start -> ${st.json?.state}/${st.json?.reason}`);
const hosts = Array.from({ length: HOSTS }, (_, i) => new Host(i));
let stopHosts = false;
const running = hosts.map(async (h) => { while (!stopHosts) { await h.step(); } });
const hands = [chaos(hosts), switches()];
await sleep(SECONDS * 1000);
ending = true;
await Promise.all(hands);
// the end: memory on, the archive restored, a daemon that runs; the hosts then settle what they owe
sc.signal("CONT");
sw.moves++;
sc.userConfig(null); sw.off = false;
if (sc.daemonPid() === null) await start();
for (let tries = 0; tries < 200; tries++) {
  const e = await run(["workspace", "restore", "--workspace", "ws", "--operator", "op"]);
  if (e.json?.state === "open") break;
  await sleep(200);
}
sw.archived = false;
await sleep(600);
sw.moves++;
stopHosts = true;
await Promise.all(running);
for (const h of hosts) h.drop();
const fresh = new Gateway(sc, "end");
for (let i = 0; i < 50 && !fresh.handle; i++) { await fresh.bind("ws", { session: "s-end" }); if (!fresh.handle) await sleep(200); }
let asked = 0, unsettled = 0;
for (const h of hosts) {
  for (const r of h.recs) {
    let whole = false;
    for (let i = 0; i < 30 && !whole; i++) { whole = await h.check(r, fresh, false, true); if (!whole) await sleep(200); }
    asked++; if (!whole) unsettled++;
  }
}
await fresh.close();
const all = hosts.flatMap((h) => h.recs);
const standing = all.filter((r) => r.state === "standing").length;
const line = { seed: SEED, seconds: SECONDS, hosts: HOSTS, records: all.length, standing, retired: all.length - standing, asked, unsettled, counts, violations };
appendFileSync(`${process.env.HOME}/research/outside/h676/soak3.jsonl`, JSON.stringify(line) + "\n");
console.log(JSON.stringify(line, null, 1).slice(0, 4000));
console.log(`soak3 seed ${SEED} ended after ${Math.round((Date.now() - t0) / 1000)} s: ${all.length} records, ${violations.length} violation(s)`);
await run(["stop"]); await sc.killAndWait();
if (violations.length === 0) rmSync(root, { recursive: true, force: true });
process.exit(violations.length ? 1 : 0);
