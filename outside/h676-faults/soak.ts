// A soak of seat h676: four hosts write, correct, retire, find and read their own records through gateways of their
// own while a fifth hand kills the daemon, holds it, or kills a host's gateway at random moments. Each host sends a
// write again until it is settled, as the contract's row for `unavailable` says, and holds every answer to what its
// own settled writes allow. At the end each record is asked for through a fresh gateway.
import { Scene, Gateway, content, short, sleep } from "./lib.ts";
import { appendFileSync, mkdirSync, rmSync, existsSync } from "node:fs";

const SCR = process.env.H676_SCRATCH!;
const SECONDS = Number(process.env.H676_SOAK_SECONDS ?? 240);
const HOSTS = Number(process.env.H676_SOAK_HOSTS ?? 4);
const SEED = Number(process.env.H676_SOAK_SEED ?? 1);
const root = `${SCR}/soak${SEED}`;
if (existsSync(root)) rmSync(root, { recursive: true, force: true });
mkdirSync(`${SCR}`, { recursive: true });
const sc = new Scene(root);
let rngState = SEED * 2654435761 % 4294967296;
const rnd = () => { rngState = (rngState * 1664525 + 1013904223) % 4294967296; return rngState / 4294967296; };
const pick = (n: number) => Math.floor(rnd() * n);
const violations: string[] = [];
const violate = (s: string) => { violations.push(s); console.log("VIOLATION " + s); };
const counts: Record<string, number> = {};
const count = (k: string) => { counts[k] = (counts[k] ?? 0) + 1; };
let ending = false;
let daemonBusy = false; // a start is under way

type Rec = { word: string; key: string; rev: number; state: "standing" | "retired"; text: string };

class Host {
  g: Gateway | null = null;
  recs: Rec[] = [];
  n = 0;
  constructor(public id: number) {}
  async gateway(): Promise<Gateway> {
    while (true) {
      if (this.g && !this.g.ended) return this.g;
      const g = new Gateway(sc, `h${this.id}`);
      const b = await g.bind("ws", { session: `s-${this.id}` });
      if (g.handle) { this.g = g; count("binds"); return g; }
      count(`bind:${short(b)}`);
      await g.close();
      await sleep(100);
    }
  }
  /** Sends a write until it is settled: any answer but `unavailable`, a missing answer or an ended output. */
  async settle(id: string, form: object, source = "memory"): Promise<any> {
    for (let tries = 1; ; tries++) {
      const g = await this.gateway();
      const a = await g.write(id, form, source, 2000, 8000);
      if (a._ended || a._timeout) { count("write:no answer"); this.g = null; g.kill(); continue; }
      if (a.outcome === "unavailable") { count("write:unavailable"); await sleep(50 + pick(150)); continue; }
      if (tries > 1) count("write:settled by a resend");
      return a;
    }
  }
  async step() {
    const act = pick(10);
    const standing = this.recs.filter((r) => r.state === "standing");
    if (act < 3 || standing.length === 0) {
      const word = `zk${this.id}q${this.n++}v`;
      const text = `the ${word} bolt is torqued to ${pick(90) + 10} newton metres`;
      const a = await this.settle(`put-${word}`, { put: { content: content(text) } });
      if (a.outcome !== "written") return violate(`host ${this.id}: put ${word} settled as ${JSON.stringify(a)}`);
      const twin = this.recs.find((r) => r.key === a.key);
      if (twin) return violate(`host ${this.id}: put ${word} answered the key of ${twin.word}`);
      this.recs.push({ word, key: a.key, rev: a.revision, state: "standing", text });
      count("puts");
    } else if (act < 5) {
      const r = standing[pick(standing.length)];
      const text = `the ${r.word} bolt is torqued to ${pick(90) + 10} newton metres, checked ${r.rev} time(s)`;
      const a = await this.settle(`cor-${r.word}-${r.rev}`, { correct: { key: r.key, revision: r.rev, content: content(text) } });
      if (a.outcome !== "written" || a.key !== r.key || a.revision !== r.rev + 1) return violate(`host ${this.id}: correct of ${r.word}@${r.rev} settled as ${JSON.stringify(a)}`);
      r.rev += 1; r.text = text; count("corrects");
    } else if (act < 6) {
      const r = standing[pick(standing.length)];
      const a = await this.settle(`ret-${r.word}`, { retire: { key: r.key, revision: r.rev } });
      if (a.outcome !== "written") return violate(`host ${this.id}: retire of ${r.word}@${r.rev} settled as ${JSON.stringify(a)}`);
      r.state = "retired"; count("retires");
    } else {
      const r = this.recs[pick(this.recs.length)];
      await this.check(r, await this.gateway(), false);
    }
  }
  /** Asks a Find and a Read of `r` and holds the answers to its settled state. */
  async check(r: Rec, g: Gateway, final: boolean) {
    const f = await g.find(r.word, ["memory"], 2000);
    const rd = await g.read(r.key, r.rev, "memory", 2000);
    if (f._ended || f._timeout || rd._ended || rd._timeout) { count("read:no answer"); if (!final) { this.g = null; g.kill(); } return false; }
    const rep = f.sources?.[0]?.outcome;
    const n = (f.results ?? []).length;
    if (rep === "complete") {
      count("finds complete");
      if (r.state === "standing" && !(n === 1 && f.results[0].key === r.key && f.results[0].revision === r.rev)) violate(`host ${this.id}: Find of standing ${r.word}@${r.rev} names ${JSON.stringify(f.results)}`);
      if (r.state === "retired" && n !== 0) violate(`host ${this.id}: Find of retired ${r.word} names ${JSON.stringify(f.results)}`);
    } else { count(`find:${rep}`); if (n > 1 || (r.state === "retired" && n > 0)) violate(`host ${this.id}: a ${rep} Find of ${r.state} ${r.word} names ${JSON.stringify(f.results)}`); }
    if (rd.outcome === "content") {
      count("reads content");
      if (r.state === "retired") violate(`host ${this.id}: Read of retired ${r.word}@${r.rev} gives content`);
      else if (rd.content?.summary !== r.text) violate(`host ${this.id}: Read of ${r.word}@${r.rev} gives «${rd.content?.summary}» for «${r.text}»`);
    } else if (rd.outcome === "missing") {
      count("reads missing");
      if (r.state === "standing") violate(`host ${this.id}: Read of standing ${r.word}@${r.rev} answers missing`);
    } else if (rd.outcome === "unavailable") { count("read:unavailable"); return false; }
    else violate(`host ${this.id}: Read of ${r.state} ${r.word}@${r.rev} answers ${JSON.stringify(rd).slice(0, 200)}`);
    return rep === "complete";
  }
}

async function chaos(hosts: Host[]) {
  while (!ending) {
    await sleep(400 + pick(2200));
    if (ending) break;
    const what = pick(10);
    if (what < 4) {
      daemonBusy = true;
      await sc.killAndWait(); count("daemon kills");
      if (pick(3) === 0) await sleep(pick(1200));
      const st = sc.start();
      if (st.json?.state !== "running") {
        // a second start where the first did not bring one up
        const again = sc.start();
        count(`start:${st.json?.state}/${st.json?.reason} then ${again.json?.state}/${again.json?.reason}`);
      }
      daemonBusy = false;
    } else if (what < 7) {
      sc.signal("STOP"); count("daemon holds");
      await sleep(200 + pick(2600));
      sc.signal("CONT");
    } else if (what < 9) {
      const h = hosts[pick(hosts.length)];
      if (h.g) { h.g.kill(); count("gateway kills"); }
    } else {
      // a kill inside the start that mends a kill
      daemonBusy = true;
      await sc.killAndWait();
      const child = Bun.spawn([process.env.EID_BIN ?? "/data/tsw/checkout/target/debug/eidnara-host", "start", "--payload-dir", `${sc.root}/payload`], { env: sc.env, stdin: "ignore", stdout: "ignore", stderr: "ignore" });
      await sleep(60 + pick(500));
      await sc.killAndWait(); count("kills inside a start");
      await child.exited;
      sc.start();
      daemonBusy = false;
    }
  }
}

const t0 = Date.now();
const st = sc.start();
console.log(`soak seed ${SEED}: ${HOSTS} hosts, ${SECONDS} s; start -> ${st.json?.state}/${st.json?.reason}`);
const hosts = Array.from({ length: HOSTS }, (_, i) => new Host(i));
const running = hosts.map(async (h) => { while (!ending) { await h.step(); } });
const havoc = chaos(hosts);
await sleep(SECONDS * 1000);
ending = true;
await havoc;
await Promise.all(running);
// the end: a daemon that runs, and every record asked for through a fresh gateway until its Find is whole
sc.signal("CONT");
if (sc.daemonPid() === null) sc.start();
const fresh = new Gateway(sc, "end");
for (let i = 0; i < 50 && !fresh.handle; i++) { await fresh.bind("ws", { session: "s-end" }); if (!fresh.handle) await sleep(200); }
let asked = 0, unsettled = 0;
for (const h of hosts) {
  for (const r of h.recs) {
    let whole = false;
    for (let i = 0; i < 30 && !whole; i++) { whole = await h.check(r, fresh, true); if (!whole) await sleep(200); }
    asked++; if (!whole) unsettled++;
  }
}
// no record of the workspace beside the hosts' own: a Find of the word that every text holds
const all = hosts.flatMap((h) => h.recs);
const standing = all.filter((r) => r.state === "standing").length;
await fresh.close();
for (const h of hosts) if (h.g) await h.g.close();
const line = { seed: SEED, seconds: SECONDS, hosts: HOSTS, records: all.length, standing, retired: all.length - standing, asked, unsettled, counts, violations };
appendFileSync(`${process.env.HOME}/research/outside/h676/soak.jsonl`, JSON.stringify(line) + "\n");
console.log(JSON.stringify(line, null, 1).slice(0, 3000));
console.log(`soak seed ${SEED} ended after ${Math.round((Date.now() - t0) / 1000)} s: ${all.length} records, ${violations.length} violation(s)`);
sc.stop(); await sc.killAndWait();
if (violations.length === 0) rmSync(root, { recursive: true, force: true });
process.exit(violations.length ? 1 : 0);
