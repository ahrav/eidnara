// The walks of the outside seat h705: one sync call that lies once, for each sync call the daemon makes along one
// operation. `bun walk.ts record <op>` lists the calls of a run with no fault; `bun walk.ts case <op> <mode> <n>` runs
// one case and appends its row to $H705_OUT. Operations: put, correct, erase, capture, start, first, stop. Modes: eio, lie.
import { Scene, Gateway, bound, put, content, short, sleep } from "./lib.ts";
import { appendFileSync, rmSync, existsSync, mkdirSync, writeFileSync } from "node:fs";

const SCR = process.env.H705_SCRATCH!;
const OUT = process.env.H705_OUT ?? `${process.env.HOME}/research/outside/h705/rows.jsonl`;
const [kind, op, mode, nth, suffixArg] = process.argv.slice(2);
const M1 = "quillfen", M2 = "brindlemoor";
const T1 = `the ${M1} marker lives in harbor one`, T2 = `the ${M2} marker lives in harbor two`;
const CAP = `Always begin a branch name with the word ${M1}.`;
const WAIT = "Always name a release after the word harrowgate.";
const OPS = { operations: ["find", "read", "write", "capture", "infer"] };
const eraseArgs = (key: string) => ["workspace", "erase-record", "--workspace", "ws", "--key", key, "--operator", "op"];
const word = (e: { status: number | null; out: string; err: string; timedOut?: boolean }) =>
  e.timedOut ? "(no end in the wait; the command was ended)" : `exit ${e.status} ${e.out.trim() || "(no line)"}${e.out.trim() ? "" : " | " + e.err.trim().replace(/\s+/g, " ").slice(0, 200)}`;

/** The scripted model of the capture road: one lasting rule of the user's for each user message, quoted whole. */
function model(prompt: string): string {
  const p = JSON.parse(prompt);
  return JSON.stringify({ version: 1, decisions: p.messages.map((m: any) => ({ message_id: m.id, memories: m.role === "user" ? [{ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" }] : [] })) });
}

/** Waits until the library has seen no new sync call for `quietMs`. */
async function quiet(sc: Scene, quietMs = 2600, maxMs = 16000) {
  const t0 = Date.now();
  let n = sc.syncs().length, since = Date.now();
  while (Date.now() - t0 < maxMs) {
    await sleep(150);
    const m = sc.syncs().length;
    if (m !== n) { n = m; since = Date.now(); }
    else if (Date.now() - since >= quietMs) return;
  }
}

type Ctx = { sc: Scene; g: Gateway; key: string; told: string[]; success: boolean; workId?: string; output?: string };

/** What stands before the operation under the fault: a started daemon, and for a correction and an erase one rule. */
async function prepare(sc: Scene): Promise<Ctx> {
  const s = sc.start();
  if (s.status !== 0) throw new Error(`start failed: ${s.out} ${s.err}`);
  const g = await bound(sc, "A", "ws", op === "capture" || op === "stop" || op === "offer" ? OPS : {});
  const ctx: Ctx = { sc, g, key: "", told: [], success: false };
  if (op === "correct" || op === "erase" || op === "start" || op === "stop") {
    let w = await g.write("W1", put(T1));
    for (let i = 0; i < 10 && w.outcome !== "written"; i++) { await sleep(300); w = await g.write("W1", put(T1)); }
    if (w.outcome !== "written") throw new Error(`the first put was not written: ${JSON.stringify(w)}`);
    ctx.key = w.key;
    if (op === "stop") {
      const o = await g.capture({ offer: { parts: [{ id: "m1", by: "user", text: WAIT }] } });
      if (o.outcome !== "accepted") throw new Error(`the offer was not accepted: ${JSON.stringify(o)}`);
    }
  }
  if (op === "capture") {
    const o = await g.capture({ offer: { parts: [{ id: "m1", by: "user", text: CAP }] } });
    let w: any;
    for (let i = 0; i < 20; i++) { w = await g.capture({ work: {} }); if (w.outcome === "work") break; await sleep(250); }
    if (w?.outcome !== "work") throw new Error(`no work: offer ${short(o)} work ${JSON.stringify(w)}`);
    ctx.workId = w.work_id; ctx.output = model(w.prompt);
  }
  await quiet(sc);
  return ctx;
}

/** The operation, with what the caller was told, and the documented next act where it was told no success. */
async function operate(ctx: Ctx, waitMs: number) {
  const { sc, g } = ctx;
  if (op === "put") {
    let a = await g.write("W1", put(T1), 5000, waitMs);
    ctx.told.push(`put W1 -> ${short(a)}`);
    for (let i = 0; i < 6 && !a.key && !a.refusal && !a._ended && mode !== "lie"; i++) { await sleep(400); a = await g.write("W1", put(T1)); ctx.told.push(`put W1 sent again -> ${short(a)}`); }
    if (a.outcome === "written") { ctx.key = a.key; ctx.success = true; }
  } else if (op === "correct") {
    let a = await g.write("W2", { correct: { key: ctx.key, revision: 1, content: content(T2) } }, 5000, waitMs);
    ctx.told.push(`correct W2 -> ${short(a)}`);
    for (let i = 0; i < 6 && a.outcome !== "written" && !a.refusal && !a._ended && mode !== "lie"; i++) { await sleep(400); a = await g.write("W2", { correct: { key: ctx.key, revision: 1, content: content(T2) } }); ctx.told.push(`correct W2 sent again -> ${short(a)}`); }
    if (a.outcome === "written") ctx.success = true;
  } else if (op === "erase") {
    let e = await sc.hostAsync(eraseArgs(ctx.key), waitMs);
    ctx.told.push(`erase-record -> ${word(e)}`);
    for (let i = 0; i < 30 && e.status !== 0 && !e.timedOut; i++) {
      if (mode === "lie" && sc.lied() !== null) break;
      await sleep(700);
      e = await sc.hostAsync(eraseArgs(ctx.key), mode === "lie" ? 6000 : 20000);
      if (i < 2 || e.status === 0 || e.timedOut) ctx.told.push(`erase-record run ${i + 2} -> ${word(e)}`);
    }
    if (e.status === 0) ctx.success = true;
  } else if (op === "capture") {
    let r = await g.capture({ result: { work_id: ctx.workId, output: ctx.output } }, 5000, waitMs);
    ctx.told.push(`capture result -> ${short(r)}`);
    if (r.outcome === "taken") ctx.success = true;
  } else if (op === "offer") {
    const form = { offer: { parts: [{ id: "m1", by: "user", text: WAIT }] } };
    let o = await g.capture(form, 5000, waitMs);
    ctx.told.push(`offer -> ${short(o)}`);
    for (let i = 0; i < 4 && o.outcome !== "accepted" && !o.refusal && !o._ended && mode !== "lie"; i++) { await sleep(400); o = await g.capture(form); ctx.told.push(`offer sent again -> ${short(o)}`); }
    if (o.outcome === "accepted") ctx.success = true;
  } else if (op === "start") {
    await g.close();
    await sc.killAndWait();
    sc.forget();
  }
}

const startWord = (s: { status: number | null; out: string; err: string; timedOut?: boolean }) => {
  if (s.timedOut) return "(no end in the wait; the command was ended)";
  let j: any = null;
  try { j = JSON.parse(s.out.trim().split("\n").pop() ?? ""); } catch {}
  if (!j) return `exit ${s.status} ${s.out.trim().slice(0, 200)} | ${s.err.trim().slice(0, 200)}`;
  const bad = (j.checks ?? []).filter((c: any) => c.status !== "pass").map((c: any) => `${c.id}:${c.status}/${c.reason}`).join(",");
  return `exit ${s.status} ok=${j.ok} state=${j.state} reason=${j.reason}${bad ? " checks " + bad : ""}`;
};

/** What a fresh binding reads and finds, and the files under the data root that hold each marker. */
async function look(sc: Scene, ctx: Ctx, name: string) {
  const res: any = {};
  let g: Gateway;
  try { g = await bound(sc, name, "ws", op === "stop" || op === "offer" ? { session: "s-1", ...OPS } : { session: `s-${name}`, ...(op === "capture" ? OPS : {}) }); } catch (e) { return { bind: String(e).slice(0, 200), files1: sc.grep(M1), files2: sc.grep(M2) }; }
  const again = async (f: () => Promise<any>) => { let a = await f(); for (let i = 0; i < 12 && (a.outcome === "unavailable" || (a.sources ?? []).some((s: any) => s.outcome === "unavailable")); i++) { await sleep(300); a = await f(); } return a; };
  const f1 = await again(() => g.find(M1)), f2 = await again(() => g.find(M2));
  res.find1 = short(f1); res.n1 = (f1.results ?? []).length; res.keys1 = (f1.results ?? []).map((r: any) => `${String(r.key).slice(0, 12)}@${r.revision}`);
  res.find2 = short(f2); res.n2 = (f2.results ?? []).length;
  const key = ctx.key || (f1.results ?? [])[0]?.key;
  if (key) {
    res.read1 = short(await again(() => g.read(key, 1)));
    if (op === "correct") res.read2 = short(await again(() => g.read(key, 2)));
  }
  res.files1 = sc.grep(M1); res.files2 = sc.grep(M2);
  if ((op === "stop" || op === "offer") && name !== "L") {
    let w: any;
    for (let k = 0; k < 8; k++) { w = await g.capture({ work: {} }); if (w.outcome === "work" || w.outcome === "idle") break; await sleep(300); }
    res.waiting = w?.outcome === "work" ? "work: the waiting rule is given out" : `work -> ${short(w)}`;
    res.filesWaiting = sc.grep("harrowgate").map((p) => p.replace("eidnara/context/", ""));
  }
  await g.close();
  return res;
}

/** The same request once more behind the restart, and what then stands. */
async function once_more(sc: Scene, ctx: Ctx) {
  const res: any = {};
  if (op === "erase") {
    let e = await sc.hostAsync(eraseArgs(ctx.key), 20000), n = 1;
    res.first = word(e);
    while (e.status !== 0 && n < 30) { await sleep(700); e = await sc.hostAsync(eraseArgs(ctx.key), 20000); n++; }
    res.erase = `run ${n} time(s) -> ${word(e)}`;
    res.files1 = sc.grep(M1);
    return res;
  }
  if (op === "offer") return res;
  const g = await bound(sc, "C", "ws", { session: "s-C", ...(op === "capture" ? OPS : {}) });
  if (op === "put" || op === "first" || op === "stop") { let a = await g.write("W1", put(T1)); for (let i = 0; i < 8 && a.outcome === "unavailable"; i++) { await sleep(400); a = await g.write("W1", put(T1)); } res.sent = short(a); }
  if (op === "correct") res.sent = short(await g.write("W2", { correct: { key: ctx.key, revision: 1, content: content(T2) } }));
  if (op === "capture") {
    const o = await g.capture({ offer: { parts: [{ id: "m1", by: "user", text: CAP }] } });
    res.sent = `offer again -> ${short(o)}`;
    for (let i = 0; i < 4; i++) {
      let w: any;
      for (let k = 0; k < 6; k++) { w = await g.capture({ work: {} }); if (w.outcome === "work") break; await sleep(250); }
      if (w?.outcome !== "work") { res.sent += `; work -> ${short(w)}`; break; }
      const r = await g.capture({ result: { work_id: w.work_id, output: model(w.prompt) } });
      res.sent += `; work -> result ${short(r)}`;
    }
    await quiet(sc, 1000, 5000);
  }
  const f1 = await g.find(M1), f2 = await g.find(M2);
  res.n1 = (f1.results ?? []).length; res.n2 = (f2.results ?? []).length;
  res.keys1 = (f1.results ?? []).map((r: any) => `${String(r.key).slice(0, 12)}@${r.revision}`);
  await g.close();
  return res;
}

const norm = (p: string) => p.replace(/\.tmp-[0-9a-f]+/g, ".tmp-X").replace(/\.dir-\d+\.tmp/g, ".dir-N.tmp").replace(/artifact-[0-9a-f]+-\d+/g, "artifact-H-N").replace(/objects\/[0-9a-f]{2}(\/[0-9a-f]+)?/g, (m) => (m.length > 10 ? "objects/HH/H" : "objects/HH")).replace(/\.lease\.\w+/g, ".lease.X").replace(/[0-9a-f]{16}\.lease/g, "ID.lease");

async function main() {
  mkdirSync(`${SCR}/c`, { recursive: true });
  const outDir = OUT.replace(/\/[^/]*$/, "");
  mkdirSync(`${outDir}/logs`, { recursive: true });
  const name = kind === "record" ? `r-${op}` : `${op}-${mode}-${nth}${suffixArg ? "-" + suffixArg.replace(/[^a-z0-9]/gi, "") : ""}`;
  const root = `${SCR}/c/${name}`;
  if (existsSync(root)) rmSync(root, { recursive: true, force: true });
  const sc = new Scene(root);
  const row: any = { name, op, mode: kind === "record" ? "none" : mode, nth: +nth || 0, suffix: suffixArg ?? "*" };
  try {
    const ctx: Ctx = op === "first" ? { sc, g: null as any, key: "", told: [], success: false } : await prepare(sc);
    if (op === "start") { await ctx.g.close(); await sc.killAndWait(); sc.forget(); }
    if (kind === "case") sc.arm(mode as any, +nth, suffixArg ?? "*"); else sc.arm("none");
    sc.mark("begin");
    if (op === "start" || op === "first") {
      const s = await sc.hostAsync(["start", "--payload-dir", `${sc.root}/payload`], mode === "lie" ? 15000 : 60000);
      ctx.told.push(`start -> ${startWord(s)}`);
      ctx.success = s.status === 0;
    } else if (op === "stop") {
      await ctx.g.close();
      const s = await sc.hostAsync(["stop"], mode === "lie" ? 15000 : 60000);
      ctx.told.push(`stop -> ${startWord(s)}`);
      ctx.success = s.status === 0;
    } else await operate(ctx, mode === "lie" ? 9000 : 20000);
    if (mode === "lie") { for (let i = 0; i < 40 && sc.lied() === null; i++) await sleep(100); if (sc.lied() !== null) await sleep(250); }
    else await quiet(sc);
    sc.mark("end");
    const all = sc.syncs();
    const from = all.findIndex((l) => l.role === "#" && l.path === "begin");
    const window = all.slice(from + 1).filter((l) => l.role !== "#");
    row.told = ctx.told; row.success = ctx.success;
    const fired = window.find((l) => l.result === "EIO" || l.result === "LIE");
    row.fired = fired ? `${fired.call} ${norm(fired.path)} (${fired.size} bytes; ${fired.note})` : null;
    row.window = window.map((l) => `+${l.ms - (window[0]?.ms ?? 0)}ms ${l.role} ${l.call} ${l.result} ${norm(l.path)} ${l.size}`);
    const stat = () => { const t = sc.host(["status"], { timeoutMs: 15000 }); const j = t.json; return j ? `${j.state}/${j.reason}${(j.checks ?? []).filter((k: any) => k.status !== "pass").map((k: any) => ` ${k.id}:${k.status}/${k.reason}`).join("")}` : `exit ${t.status} ${t.out.trim().slice(0, 120)}`; };
    if (mode !== "lie" && op !== "stop") { row.live = await look(sc, ctx, "L"); row.statusLive = stat(); }
    if (ctx.g) { if (mode === "lie") await ctx.g.kill(); else await ctx.g.close(); }
    await sc.killAndWait();
    if (mode === "lie") { const p = sc.lied(); row.putBack = p ? sc.putBack(p) : "the sync that was to lie was never reached"; }
    sc.forget();
    const s2 = await sc.hostAsync(["start", "--payload-dir", `${sc.root}/payload`], 60000);
    row.restart = startWord(s2);
    row.after = await look(sc, ctx, "B");
    row.statusAfter = stat();
    if (op !== "start") row.again = await once_more(sc, ctx);
    row.log = sc.log().split("\n").filter((l) => /error|fail|corrupt|unavailable|fsync|I\/O|io_|refus/i.test(l)).slice(-12).map((l) => l.slice(0, 400));
  } catch (e: any) { row.error = String(e?.stack ?? e).slice(0, 600); }
  sc.stop();
  await sc.killAndWait();
  try { writeFileSync(`${outDir}/logs/${name}.synclog`, sc.syncs().map((l) => (l.role === "#" ? `# ${l.path}` : `${l.idx} ${l.role} ${l.call} ${l.result} ${l.size} ${norm(l.path)} ${l.note}`)).join("\n") + "\n"); } catch {}
  try { writeFileSync(`${outDir}/logs/${name}.daemonlog`, sc.log().split("\n").slice(-150).join("\n")); } catch {}
  appendFileSync(OUT, JSON.stringify(row) + "\n");
  if (kind === "record") { console.log(`== ${op}: told ${row.told?.join(" | ")}`); (row.window ?? []).forEach((l: string, i: number) => console.log(`${i + 1} ${l}`)); console.log("live", JSON.stringify(row.live)); console.log("after", JSON.stringify(row.after)); console.log("again", JSON.stringify(row.again)); if (row.error) console.log(row.error); }
  else console.log(`${name}: fired=${row.fired} told=${(row.told ?? []).join(" | ")} after=${JSON.stringify(row.after)} again=${JSON.stringify(row.again)}${row.putBack ? " putBack=" + row.putBack : ""}${row.error ? " ERROR " + row.error : ""}`);
  if (!process.env.H705_KEEP) rmSync(root, { recursive: true, force: true });
  process.exit(0);
}
await main();
