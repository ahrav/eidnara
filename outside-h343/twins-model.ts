// h343 (outside seat, explore, fields): generated histories of twins against a link-count reference model.
//
// Each history has a data root and a daemon of its own. A seeded generator makes records that hold the same
// words in several workspaces (and under several names, and as one principal's own), then lets single holders
// correct, retire, erase, delete, archive and restore, with restarts of the daemon between. Behind every step the
// run reads every holder through the gateway and reads the files under the data root, and compares with a model
// that knows nothing of digests: a file system's link count. An act of one holder changes no answer of another;
// words stand on disk while some holder that did not erase them is left; behind the last erase they stand nowhere.
//
// Run: PATH=/opt/node/line-24/bin:$PATH bun twins-model.ts <first seed> <count> <parallel> <steps>
import { Database } from "bun:sqlite";
import { appendFileSync, existsSync, mkdirSync, readFileSync, readlinkSync, rmSync, writeFileSync } from "node:fs";

const S = process.env.H343_SCRATCH ?? "/data/tsw/tmp/h343.BxVxQW";
const BIN = process.env.H343_BIN ?? "/data/tsw/checkout/target/debug/eidnara-host";
const OUT = process.env.H343_OUT ?? `${S}/model`;
mkdirSync(OUT, { recursive: true });

type Text = { id: number; sm: string; rm: string; summary: string; rationale: string; marker?: boolean };
const TEXTS: Text[] = [
  { id: 0, sm: "zimbrel", rm: "vexall", summary: "zimbrel twin the harbor opens at six", rationale: "vexall says so" },
  { id: 1, sm: "quorvash", rm: "morbuk", summary: "quorvash twin the gate stays shut at night", rationale: "morbuk wrote it down" },
  { id: 2, sm: "twindle", rm: "pindro", summary: "twindle twin the ferry leaves on the hour", rationale: "pindro keeps the table" },
  { id: 3, sm: "blorpen", rm: "blorpen", summary: "blorpen twin the same words stand in both fields", rationale: "blorpen twin the same words stand in both fields" },
  { id: 4, sm: "redacted", rm: "redacted", summary: "[redacted:operator]", rationale: "", marker: true },
];
// Two workspaces that no statement maps, and one that a directory maps to a project.
const WORKSPACES = ["ws-a", "ws-b", "pj"];
type Rec = {
  ws: string; name: string; own: boolean; owner: string; key: string; first: number;
  head: { id: string; rev: number }; texts: number[]; state: "live" | "retired" | "erased";
};
type World = { recs: Rec[]; archived: Set<string> };

function rng(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

class Divergence extends Error {}
const BURST = process.env.H343_BURST === "1";
const KILL = process.env.H343_KILL === "1";
const FAULTS = BURST || KILL;

class History {
  root: string; log: string; world: World = { recs: [], archived: new Set() }; names = 0; steps: string[] = [];
  constructor(readonly seed: number) {
    this.root = `${S}/m${seed}`;
    this.log = `${OUT}/h${seed}.log`;
    writeFileSync(this.log, `# history ${seed}\n`);
  }
  say(line: string) { appendFileSync(this.log, `${new Date().toISOString().slice(11, 23)} ${line}\n`); }
  env() {
    return {
      PATH: "/usr/bin:/bin", HOME: `${this.root}/home`, XDG_CONFIG_HOME: `${this.root}/config`,
      XDG_DATA_HOME: `${this.root}/data`, TMPDIR: S, EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
      EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
    };
  }
  async run(args: string[]): Promise<{ out: string; err: string; code: number }> {
    const p = Bun.spawn([BIN, ...args], { env: this.env(), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [out, err, code] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text(), p.exited]);
    return { out: out.trim(), err: err.trim(), code };
  }
  async start(first: boolean) {
    if (first) {
      rmSync(this.root, { recursive: true, force: true });
      for (const d of ["payload/bin", "home", "config", "proj"]) mkdirSync(`${this.root}/${d}`, { recursive: true });
      mkdirSync(`${this.root}/data`, { mode: 0o700 });
      writeFileSync(`${this.root}/payload/bin/tool`, "#dev-binary-bytes", { mode: 0o700 });
      writeFileSync(`${this.root}/payload/notices.txt`, "dev notices");
    }
    const r = await this.run(first ? ["start", "--payload-dir", `${this.root}/payload`] : ["start"]);
    if (!r.out.includes('"ok":true')) throw new Divergence(`start failed: ${r.out.slice(0, 300)} ${r.err.slice(0, 300)}`);
    if (first) writeFileSync(`${this.root}/data/eidnara/portable-seeding.marker`, "");
  }
  async stop() { await this.run(["stop"]); }
  // Ends the daemon of this history with SIGKILL: the process whose standard error is this data root's log.
  async kill() {
    const record = JSON.parse(readFileSync(`${this.root}/data/eidnara/run/host-lifecycle.json`, "utf8"));
    const pid = Number(record.pid);
    const log = `${this.root}/data/.eidnara-coordination/eidnara.log`;
    let ours = false;
    try { ours = readlinkSync(`/proc/${pid}/fd/2`) === log; } catch {}
    if (!ours) { this.say(`  kill: pid ${pid} is not this history's daemon; a stop in its place`); await this.stop(); return; }
    process.kill(pid, "SIGKILL");
    for (let i = 0; i < 100 && existsSync(`/proc/${pid}`); i++) await Bun.sleep(20);
  }
  async sow(statement: object): Promise<{ object_id: string; revision: number }> {
    const text = JSON.stringify(statement);
    for (let i = 0; i < 60; i++) {
      const r = await this.run(["gateway", "--seed", text]);
      if (r.out.startsWith("{")) return JSON.parse(r.out);
      if (!/store_starting|unavailable/.test(r.out + r.err)) throw new Divergence(`seed refused: ${text} -> ${r.out} ${r.err}`);
      await Bun.sleep(500);
    }
    throw new Divergence(`seed never answered: ${text}`);
  }
  dir() { return `${this.root}/proj`; }
  at(ws: string) { const plain = { workspace: ws, "existing_project": false }; return ws === "pj" ? { workspace: ws, directory: this.dir(), existing_project: true } : plain; }
  bound(ws: string) { return ws === "pj" ? { workspace: ws, directory: this.dir(), existing_project: true } : { workspace: ws }; }
  cli(ws: string) { const named = ["--work" + "space", ws]; return ws === "pj" ? [...named, "--directory", this.dir()] : named; }
  memory(t: Text) {
    return { category: "FACT", summary: t.summary, rationale: t.rationale, source_kind: "user", lineage: "eidnara_memory" };
  }
  // One gateway, one Bind, the requests in order; each answer as it came.
  async ask(bind: object, requests: Record<string, object>[]): Promise<any[]> {
    const p = Bun.spawn([BIN, "gateway"], { env: this.env(), stdin: "pipe", stdout: "pipe", stderr: "ignore" });
    const reader = p.stdout.getReader();
    const decoder = new TextDecoder();
    let buffer = "";
    const line = async (): Promise<any> => {
      const until = Date.now() + 30_000;
      while (!buffer.includes("\n")) {
        const next = await new Promise<any>((resolve) => { const timer = setTimeout(() => resolve(null), Math.max(1, until - Date.now())); reader.read().then((value) => { clearTimeout(timer); resolve(value); }); });
        if (next === null || next.done) { p.kill(); throw new Divergence("the gateway gave no answer within 30 s"); }
        buffer += decoder.decode(next.value);
      }
      const at = buffer.indexOf("\n");
      const one = buffer.slice(0, at);
      buffer = buffer.slice(at + 1);
      return JSON.parse(one);
    };
    p.stdin.write(JSON.stringify({ bind }) + "\n");
    p.stdin.flush();
    const bound = await line();
    if (!bound.handle) { p.kill(); throw new Divergence(`bind refused: ${JSON.stringify(bound)}`); }
    const answers: any[] = [];
    for (const request of requests) {
      const [op, body] = Object.entries(request)[0];
      p.stdin.write(JSON.stringify({ [op]: { ...body, handle: bound.handle } }) + "\n");
      p.stdin.flush();
      answers.push(await line());
    }
    p.stdin.end();
    await p.exited;
    return answers;
  }
  // Repeats one command of `workspace` until it prints done, 90 s at most. Returns the seconds it took and its lines.
  async untilDone(args: string[]): Promise<number> {
    const began = Date.now();
    let last = "";
    for (;;) {
      const r = await this.run(["workspace", ...args]);
      if (r.out !== last) { this.say(`  +${((Date.now() - began) / 1000).toFixed(2)} s ${args[0]} -> ${r.out || "<no line: " + r.err.slice(0, 200) + ">"}`); last = r.out; }
      if (r.out.includes('"state":"done"')) return (Date.now() - began) / 1000;
      if (!r.out.includes('"state":"pending"') && FAULTS && Date.now() - began < 90_000) { await Bun.sleep(300); continue; }
      if (!r.out.includes('"state":"pending"')) throw new Divergence(`workspace ${args.join(" ")} printed neither done nor pending: ${r.out} | ${r.err.slice(0, 300)}`);
      if (Date.now() - began > 90_000) throw new Divergence(`workspace ${args.join(" ")} still pending after 90 s: ${r.out}`);
      await Bun.sleep(400);
    }
  }
  holders(t: Text): Rec[] { return this.world.recs.filter((r) => r.state !== "erased" && r.texts.includes(t.id)); }
  headText(r: Rec): Text { return TEXTS[r.texts[r.texts.length - 1]]; }

  // Reads every holder and the files, and throws at the first place where the store parts from the model.
  async check(tag: string) {
    const w = this.world;
    for (const ws of WORKSPACES) {
      const recs = w.recs.filter((r) => r.ws === ws);
      const shut = w.archived.has(ws);
      for (const principal of ["p-1", "alice", "bob"]) {
        if (principal !== "p-1" && !recs.some((r) => r.owner === principal)) continue;
        const seen = recs.filter((r) => !r.own || r.owner === principal);
        const requests: Record<string, object>[] = [];
        for (const t of TEXTS) requests.push({ find: { request_id: `f${t.id}`, query: t.sm, sources: ["memory"], limit: 32, deadline_ms: 5000 } });
        for (const r of seen) requests.push({ read: { request_id: `r-${r.name}`, source: "memory", key: r.key, revision: r.head.rev, deadline_ms: 5000 } });
        const bind = { request_id: "b", versions: [2], ...this.bound(ws), principal, host_session: "s-1", sources: ["memory"], operations: ["find", "read"] };
        let answers: any[] = [];
        for (let attempt = 0; ; attempt++) {
          answers = await this.ask(bind, requests);
          const settled = answers.every((a) => (a.sources ? a.sources[0].outcome === "complete" : a.outcome !== "unavailable"));
          if (settled) break;
          if (attempt === 20) throw new Divergence(`${tag}: ${ws}/${principal} did not settle: ${JSON.stringify(answers).slice(0, 600)}`);
          await Bun.sleep(500);
        }
        TEXTS.forEach((t, i) => {
          const want = shut ? [] : seen.filter((r) => r.state === "live" && this.headText(r).id === t.id).map((r) => r.key).sort();
          const got = (answers[i].results ?? []).map((x: any) => x.key).sort();
          if (JSON.stringify(want) !== JSON.stringify(got)) {
            throw new Divergence(`${tag}: Find "${t.sm}" in ${ws} as ${principal}: the model holds ${JSON.stringify(want)}, the gateway answered ${JSON.stringify(answers[i])}`);
          }
        });
        seen.forEach((r, i) => {
          const a = answers[TEXTS.length + i];
          const live = r.state === "live" && !shut;
          const ok = live ? a.outcome === "content" && a.content?.summary === this.headText(r).summary && a.content?.rationale === this.headText(r).rationale : a.outcome === "missing";
          if (!ok) throw new Divergence(`${tag}: Read ${r.key} rev ${r.head.rev} (${r.state}${shut ? ", archived" : ""}) in ${ws} as ${principal}: ${JSON.stringify(a).slice(0, 500)}`);
        });
      }
      const shown = await this.run(["workspace", "show", ...this.cli(ws)]);
      const live = recs.filter((r) => r.state === "live");
      const want = `{"memories":${live.length},"kept_for_one_person":${live.filter((r) => r.own).length},"state":"${shut ? "archived" : "open"}"}`;
      const got = (() => { try { const s = JSON.parse(shown.out); return `{"memories":${s.memories},"kept_for_one_person":${s.kept_for_one_person},"state":"${s.state}"}`; } catch { return shown.out; } })();
      if (got !== want) throw new Divergence(`${tag}: show ${ws}: the model holds ${want}, the command printed ${shown.out} ${shown.err.slice(0, 200)}`);
    }
    // Two grants on the same words: a reader of one workspace reaches a second under an alias, then the alias is ended.
    {
      const at = this.steps.length % WORKSPACES.length;
      const [own, other] = [WORKSPACES[at], WORKSPACES[(at + 1) % WORKSPACES.length]];
      const keys = (ws: string, t: Text) => (w.archived.has(ws) ? [] : w.recs.filter((r) => r.ws === ws && !r.own && r.state === "live" && this.headText(r).id === t.id).map((r) => r.key));
      const find = (id: string, t: Text) => ({ find: { request_id: id, query: t.sm, sources: ["memory", "other"], limit: 32, deadline_ms: 5000 } });
      const bind = { request_id: "b", versions: [2], ...this.bound(own), principal: "p-1", host_session: "s-2", sources: ["memory", "other"], operations: ["find", "read", "reach", "end"] };
      const requests: Record<string, object>[] = [{ reach: { request_id: "h", sources: [{ source: "other", ...this.bound(other) }] } }, ...TEXTS.map((t) => find(`g${t.id}`, t)), { end: { request_id: "e", source: "other" } }, ...TEXTS.map((t) => find(`k${t.id}`, t))];
      let answers: any[] = [];
      for (let attempt = 0; ; attempt++) {
        answers = await this.ask(bind, requests);
        if (answers.every((a) => !a.sources || a.sources.every((s: any) => s.outcome === "complete" || s.outcome === "denied"))) break;
        if (attempt === 20) throw new Divergence(`${tag}: the reader of ${own} with a reach into ${other} did not settle: ${JSON.stringify(answers).slice(0, 600)}`);
        await Bun.sleep(500);
      }
      if (answers[0].outcome !== "reached" || answers[1 + TEXTS.length].outcome !== "ended") throw new Divergence(`${tag}: reach or end refused: ${JSON.stringify([answers[0], answers[1 + TEXTS.length]])}`);
      TEXTS.forEach((t, i) => {
        const both = [...keys(own, t).map((k) => `memory:${k}`), ...keys(other, t).map((k) => `other:${k}`)].sort();
        const got = (answers[1 + i].results ?? []).map((x: any) => `${x.source}:${x.key}`).sort();
        if (JSON.stringify(both) !== JSON.stringify(got)) throw new Divergence(`${tag}: Find "${t.sm}" as the reader of ${own} with a reach into ${other}: the model holds ${JSON.stringify(both)}, the gateway answered ${JSON.stringify(answers[1 + i])}`);
        const alone = keys(own, t).map((k) => `memory:${k}`).sort();
        const after = answers[2 + TEXTS.length + i];
        const left = (after.results ?? []).map((x: any) => `${x.source}:${x.key}`).sort();
        const denied = (after.sources ?? []).some((s: any) => s.source === "other" && s.outcome === "denied");
        if (JSON.stringify(alone) !== JSON.stringify(left) || !denied) throw new Divergence(`${tag}: Find "${t.sm}" behind the end of the reach into ${other}: the model holds ${JSON.stringify(alone)} and a denied source, the gateway answered ${JSON.stringify(after)}`);
      });
    }
    // The files: words that no holder is left with stand nowhere under the data root.
    for (const t of TEXTS) {
      if (t.marker || this.holders(t).length > 0) continue;
      const found = Bun.spawnSync(["grep", "-r", "-a", "-l", "-e", t.sm, "-e", t.rm, `${this.root}/data`]);
      const files = found.stdout.toString().trim();
      if (files !== "") throw new Divergence(`${tag}: no holder is left with text ${t.id} ("${t.sm}"), and it stands in: ${files.split("\n").map((f) => f.replace(this.root + "/data/", "")).join(", ")}`);
    }
    // The store: every live evidence row names an object that stands.
    const kernel = `${this.root}/data/eidnara/context/kernel`;
    const db = new Database(`${kernel}/kernel.sqlite`, { readonly: true });
    try {
      const rows = db.query("select evidence_id, artifact_reference from evidence_meta where invalidated_commit_seq is null").all() as { evidence_id: string; artifact_reference: string }[];
      for (const row of rows) {
        if (!existsSync(`${kernel}/artifacts/${row.artifact_reference}`)) throw new Divergence(`${tag}: live evidence ${row.evidence_id} names ${row.artifact_reference}, and no such object stands`);
      }
    } finally { db.close(); }
  }

  // One generated step: the act on the real store, then the same act on the model.
  async step(next: () => number, index: number) {
    const w = this.world;
    const pick = <T>(list: T[]): T => list[Math.floor(next() * list.length)];
    const open = WORKSPACES.filter((ws) => !w.archived.has(ws));
    const shared = w.recs.filter((r) => r.state === "live" && !r.own && !w.archived.has(r.ws));
    const standing = w.recs.filter((r) => r.state !== "erased");
    const choices: [string, number][] = [
      ["put", open.length ? 30 : 0], ["correct", shared.length ? 10 : 0], ["retire", shared.length ? 10 : 0],
      ["erase", standing.length ? 22 : 0], ["delete", w.recs.length ? 6 : 0], ["archive", open.length ? 4 : 0],
      ["restore", w.archived.size ? 10 : 0], ["restart", 6],
      ["resend", w.recs.length ? 9 : 0], ["burst", BURST ? 16 : 0], ["kill", KILL ? 5 : 0], ["erasekill", KILL && standing.length ? 9 : 0],
    ];
    let roll = next() * choices.reduce((sum, [, weight]) => sum + weight, 0);
    const act = choices.find(([, weight]) => (roll -= weight) < 0)![0];
    const text = next() < 0.7 ? TEXTS[0] : pick(TEXTS);
    const label = (line: string) => { this.steps.push(line); this.say(`step ${index}: ${line}`); };
    if (act === "put") {
      const ws = pick(open);
      const own = next() < 0.2;
      const owner = own ? (next() < 0.5 ? "alice" : "bob") : "";
      const name = `n${this.names++}`;
      label(`put ${ws} ${name} text ${text.id}${own ? ` as ${owner}'s own` : ""}`);
      const made = await this.sow({ ...this.at(ws), ...(own ? { author: owner, own: true } : {}), write: { put: { name, memory: this.memory(text) } } });
      w.recs.push({ ws, name, own, owner, first: text.id, key: made.object_id, head: { id: made.object_id, rev: made.revision }, texts: [text.id], state: "live" });
    } else if (act === "correct") {
      const r = pick(shared);
      label(`correct ${r.ws} ${r.name} to text ${text.id}`);
      const made = await this.sow({ ...this.at(r.ws), write: { correct: { predecessor: { object_id: r.head.id, revision: r.head.rev }, memory: this.memory(text) } } });
      r.head = { id: made.object_id, rev: made.revision };
      r.texts.push(text.id);
    } else if (act === "retire") {
      const r = pick(shared);
      label(`retire ${r.ws} ${r.name}`);
      await this.sow({ ...this.at(r.ws), write: { retire: { memory: { object_id: r.head.id, revision: r.head.rev } } } });
      r.state = "retired";
    } else if (act === "erase") {
      // Twice in three an erase takes a record whose words another holder is left with, where there is one.
      const twinned = standing.filter((r) => w.recs.some((o) => o !== r && o.state !== "erased" && o.texts.some((t) => r.texts.includes(t))));
      const r = twinned.length && next() < 0.67 ? pick(twinned) : pick(standing);
      label(`erase ${r.ws} ${r.name} (${r.state}${r.own ? `, ${r.owner}'s own` : ""}, texts ${r.texts.join(",")})`);
      const took = await this.untilDone(["erase-record", ...this.cli(r.ws), "--key", r.key, "--operator", "h343", ...(r.own ? ["--principal", r.owner] : [])]);
      this.say(`  erase done in ${took.toFixed(2)} s; twins left with a text of it: ${w.recs.filter((o) => o !== r && o.state !== "erased" && o.texts.some((t) => r.texts.includes(t))).length}`);
      r.state = "erased";
      // A planted fault for the checker's own test: the model takes every twin with the erased record.
      if (process.env.H343_PLANT === "twin-loss") {
        const twin = w.recs.find((o) => o !== r && o.state !== "erased" && o.texts.some((t) => r.texts.includes(t)));
        if (twin) { this.say(`  PLANT: the store also loses the twin ${twin.ws} ${twin.name}, and the model is not told`); await this.untilDone(["erase-record", ...this.cli(twin.ws), "--key", twin.key, "--operator", "plant", ...(twin.own ? ["--principal", twin.owner] : [])]); }
      }
      // A second: bytes of the erased words left in a file under the data root.
      if (process.env.H343_PLANT === "residue") writeFileSync(`${this.root}/data/eidnara/left-behind`, TEXTS[r.texts[0]].summary);
    } else if (act === "delete") {
      const ws = pick(WORKSPACES);
      label(`delete-memory ${ws}`);
      const took = await this.untilDone(["delete-memory", ...this.cli(ws), "--operator", "h343"]);
      this.say(`  delete done in ${took.toFixed(2)} s`);
      for (const r of w.recs) if (r.ws === ws) r.state = "erased";
    } else if (act === "archive" || act === "restore") {
      const ws = act === "archive" ? pick(open) : pick([...w.archived]);
      label(`${act} ${ws}`);
      const r = await this.run(["workspace", act, ...this.cli(ws), "--operator", "h343"]);
      const want = act === "archive" ? '"state":"archived"' : '"state":"open"';
      if (!r.out.includes(want)) throw new Divergence(`workspace ${act} ${ws} printed ${r.out} | ${r.err.slice(0, 300)}`);
      if (act === "archive") w.archived.add(ws); else w.archived.delete(ws);
    } else if (act === "resend") {
      // The statement that first wrote a record, sent once more: it writes nothing, and behind an erase it is refused.
      const r = pick(w.recs);
      label(`send the put of ${r.ws} ${r.name} again (${r.state}${w.archived.has(r.ws) ? ", archived" : ""})`);
      const statement = JSON.stringify({ ...this.at(r.ws), ...(r.own ? { author: r.owner, own: true } : {}), write: { put: { name: r.name, memory: this.memory(TEXTS[r.first]) } } });
      let said = { out: "", err: "", code: 0 };
      for (let i = 0; i < 60; i++) {
        said = await this.run(["gateway", "--seed", statement]);
        if (!/store_starting|outcome unknown/.test(said.out + said.err)) break;
        await Bun.sleep(500);
      }
      this.say(`  -> ${said.out || "<no line>"} | ${said.err.slice(0, 200)}`);
      const all = said.out + said.err;
      const ok = w.archived.has(r.ws) ? all.includes("admission_policy")
        // A record whose first words are the erase's own marker: its erase overwrote nothing, and the resend is answered from the receipt (case c9).
        : r.state === "erased" && TEXTS[r.first].marker ? (said.out === JSON.stringify({ object_id: r.key, revision: 1 }) ? (this.say("  MARKER REPLAY: answered from the receipt behind the erase"), true) : all.includes("operation_key_reused"))
        : r.state === "erased" ? all.includes("operation_key_reused") && !said.out.startsWith("{")
        : said.out === JSON.stringify({ object_id: r.key, revision: 1 });
      if (!ok) throw new Divergence(`the put of ${r.ws} ${r.name} (${r.state}) sent again answered: ${said.out} | ${said.err.slice(0, 300)}`);
    } else if (act === "burst") {
      // Two or three acts on different records in the same instant: the model's outcome is the same in every order.
      const pool = [...standing].sort(() => next() - 0.5);
      const plan: (() => Promise<void>)[] = [];
      const words: string[] = [];
      const erased: Rec[] = [];
      const size = 2 + Math.floor(next() * 2);
      while (plan.length < size) {
        const kind = next();
        const r = pool.pop();
        if (kind < 0.45 && r) {
          words.push(`erase ${r.ws} ${r.name}`);
          erased.push(r);
          plan.push(async () => { await this.run(["workspace", "erase-record", ...this.cli(r.ws), "--key", r.key, "--operator", "h343", ...(r.own ? ["--principal", r.owner] : [])]); });
        } else if (kind < 0.6 && r && r.state === "live" && !r.own && !w.archived.has(r.ws)) {
          words.push(`retire ${r.ws} ${r.name}`);
          plan.push(async () => { await this.sow({ ...this.at(r.ws), write: { retire: { memory: { object_id: r.head.id, revision: r.head.rev } } } }); r.state = "retired"; });
        } else if (kind < 0.75 && r && r.state === "live" && !r.own && !w.archived.has(r.ws)) {
          const to = next() < 0.7 ? TEXTS[0] : pick(TEXTS);
          words.push(`correct ${r.ws} ${r.name} to text ${to.id}`);
          plan.push(async () => { const made = await this.sow({ ...this.at(r.ws), write: { correct: { predecessor: { object_id: r.head.id, revision: r.head.rev }, memory: this.memory(to) } } }); r.head = { id: made.object_id, rev: made.revision }; r.texts.push(to.id); });
        } else if (open.length) {
          const ws = pick(open);
          const name = `n${this.names++}`;
          const to = next() < 0.8 ? TEXTS[0] : pick(TEXTS);
          words.push(`put ${ws} ${name} text ${to.id}`);
          plan.push(async () => { const made = await this.sow({ ...this.at(ws), write: { put: { name, memory: this.memory(to) } } }); w.recs.push({ ws, name, own: false, owner: "", first: to.id, key: made.object_id, head: { id: made.object_id, rev: made.revision }, texts: [to.id], state: "live" }); });
        } else if (!r) break;
      }
      label(`burst: ${words.join(" | ")}`);
      await Promise.all(plan.map((go) => go()));
      await Promise.all(erased.map((r) => this.untilDone(["erase-record", ...this.cli(r.ws), "--key", r.key, "--operator", "h343", ...(r.own ? ["--principal", r.owner] : [])])));
      for (const r of erased) r.state = "erased";
    } else if (act === "kill") {
      label("kill the daemon and start it");
      await this.kill();
      await this.start(false);
    } else if (act === "erasekill") {
      const r = pick(standing);
      const wait = Math.floor(next() * 60);
      label(`erase ${r.ws} ${r.name} (${r.state}, texts ${r.texts.join(",")}), the daemon killed ${wait} ms behind the call's start`);
      const args = ["erase-record", ...this.cli(r.ws), "--key", r.key, "--operator", "h343", ...(r.own ? ["--principal", r.owner] : [])];
      const call = this.run(["workspace", ...args]);
      await Bun.sleep(wait);
      await this.kill();
      const cut = await call;
      this.say(`  the cut call printed: ${cut.out || "<no line>"} | ${cut.err.slice(0, 160)}`);
      await this.start(false);
      await this.untilDone(args);
      r.state = "erased";
    } else {
      label("restart the daemon");
      await this.stop();
      await this.start(false);
    }
  }

  async play(steps: number): Promise<{ seed: number; ok: boolean; steps: number; why?: string }> {
    const next = rng(this.seed);
    let done = 0;
    try {
      await this.start(true);
      // The prelude: the same words under two to four holders, and in half of the histories a wait for the publisher.
      const twins = 2 + Math.floor(next() * 3);
      for (let i = 0; i < twins; i++) {
        const ws = WORKSPACES[Math.floor(next() * WORKSPACES.length)];
        const own = next() < 0.2;
      const owner = own ? (next() < 0.5 ? "alice" : "bob") : "";
        const name = `n${this.names++}`;
        this.say(`prelude: put ${ws} ${name} text 0${own ? ` as ${owner}'s own` : ""}`);
        const made = await this.sow({ ...this.at(ws), ...(own ? { author: owner, own: true } : {}), write: { put: { name, memory: this.memory(TEXTS[0]) } } });
        this.world.recs.push({ ws, name, own, owner, first: 0, key: made.object_id, head: { id: made.object_id, rev: made.revision }, texts: [0], state: "live" });
      }
      if (next() < 0.5) { this.say("prelude: 7 s for the publisher"); await Bun.sleep(7000); }
      await this.check("behind the prelude");
      for (; done < steps; done++) {
        await this.step(next, done);
        await this.check(`behind step ${done} (${this.steps[done]})`);
      }
      await this.stop();
      await this.start(false);
      await this.check("behind the last restart");
      this.say("history ended with no divergence");
      return { seed: this.seed, ok: true, steps: done };
    } catch (error) {
      const why = error instanceof Divergence ? error.message : `harness error: ${error}`;
      this.say(`DIVERGENCE ${why}`);
      return { seed: this.seed, ok: false, steps: done, why };
    } finally {
      await this.stop();
      rmSync(this.root, { recursive: true, force: true });
    }
  }
}

const [first, count, parallel, steps] = process.argv.slice(2).map(Number);
const began = Date.now();
let nextSeed = first;
let ok = 0;
let acts = 0;
const failed: { seed: number; steps: number; why?: string }[] = [];
await Promise.all(Array.from({ length: parallel }, async () => {
  while (nextSeed < first + count) {
    const result = await new History(nextSeed++).play(steps);
    acts += result.steps;
    if (result.ok) ok++; else failed.push(result);
    appendFileSync(`${OUT}/results.jsonl`, JSON.stringify(result) + "\n");
  }
}));
console.log(JSON.stringify({ first, count, parallel, steps, histories_without_divergence: ok, divergences: failed.length, acts, seconds: Math.round((Date.now() - began) / 1000) }));
for (const f of failed.slice(0, 20)) console.log(`seed ${f.seed} at step ${f.steps}: ${f.why}`);
process.exit(0);
