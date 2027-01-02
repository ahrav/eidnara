// One wrong read of the memory store's log inside a start (outside seat h705): `bun mwalk.ts <family> <mode> <n>`.
// A typed rule is handed in on the capture road and answered `accepted`; no work is asked for, so the rule waits in
// `store.db` (the store of sessions and of waiting messages), and a second rule is written to the kernel store as a
// control. The daemon is ended by SIGKILL, and at the next start the n-th read of the family's file answers zeros
// once (`rzero`) or fails once (`reio`).
//   msw  eidnara/context/store.db-wal, the store's own log
//   msd  as msw, and the operator's `workspace delete-memory` has deleted the project's memory, the waiting rule with it
//   msdb eidnara/context/store.db behind a clean stop (the rule waits in the file; `rold` gives the page of the stop before)
//   lease the lease files of the two stores
//   msi  the log of the copy that the start inspects (eidnara/context/.inspect-…/store.db-wal), reads 1 to about 370
//   art  the artifact file of the control rule under kernel/artifacts/objects
import { Scene, Gateway, bound, put, short, sleep } from "./lib.ts";
import { appendFileSync, rmSync, existsSync, mkdirSync, statSync } from "node:fs";

const SCR = process.env.H705_SCRATCH!;
const OUT = process.env.H705_OUT ?? `${process.env.HOME}/research/outside/h705/rows-ms.jsonl`;
const [family, mode, nth] = process.argv.slice(2);
const M1 = "quillfen", M3 = "harrowgate";
const T1 = `the ${M1} marker lives in harbor one`;
const CAP = `Always begin a branch name with the word ${M3}.`;
const OPS = { operations: ["find", "read", "write", "capture", "infer"] };
const SUFFIX: Record<string, string> = { msdb: "eidnara/context/store.db", lease: ".lease", msd: "eidnara/context/store.db-wal", msw: "eidnara/context/store.db-wal", msi: "/store.db-wal", art: "68/9f8dd07ff2af4fb09250642cbea946741448e593bdca59cefebab3d47a7a50" };
const model = (prompt: string) => {
  const p = JSON.parse(prompt);
  return JSON.stringify({ version: 1, decisions: p.messages.map((m: any) => ({ message_id: m.id, memories: m.role === "user" ? [{ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" }] : [] })) });
};
async function quiet(sc: Scene, quietMs = 2600, maxMs = 16000) {
  const t0 = Date.now();
  let n = sc.syncs().length, since = Date.now();
  while (Date.now() - t0 < maxMs) {
    await sleep(150);
    const m = sc.syncs().length;
    if (m !== n) { n = m; since = Date.now(); } else if (Date.now() - since >= quietMs) return;
  }
}
const stat = (sc: Scene) => { const t = sc.host(["status"], { timeoutMs: 15000 }); const j = t.json; return j ? `${j.state}/${j.reason}${(j.checks ?? []).filter((k: any) => k.status !== "pass").map((k: any) => ` ${k.id}:${k.status}/${k.reason}`).join("")}` : `exit ${t.status}`; };
const size = (p: string) => { try { return statSync(p).size; } catch { return -1; } };

/** Asks for the waiting work as the host session that handed the rule in, runs the scripted model on it, and looks. */
async function take(sc: Scene, name: string, key: string) {
  const res: any = {};
  let g: Gateway;
  try { g = await bound(sc, name, "ws", { session: "s-1", ...OPS }); } catch (e) { return { bind: String(e).slice(0, 160) }; }
  const words: string[] = [];
  for (let i = 0; i < 3; i++) {
    let w: any;
    for (let k = 0; k < 8; k++) { w = await g.capture({ work: {} }); if (w.outcome === "work") break; await sleep(250); }
    if (w?.outcome !== "work") { words.push(`work -> ${short(w)}`); break; }
    const r = await g.capture({ result: { work_id: w.work_id, output: model(w.prompt) } });
    words.push(`work (${JSON.parse(w.prompt).messages.length} message) -> result ${short(r)}`);
  }
  res.capture = words.join("; ");
  await quiet(sc, 1500, 8000);
  const again = async (f: () => Promise<any>) => { let a = await f(); for (let i = 0; i < 10 && (a.outcome === "unavailable" || (a.sources ?? []).some((s: any) => s.outcome === "unavailable")); i++) { await sleep(300); a = await f(); } return a; };
  const f3 = await again(() => g.find(M3)), f1 = await again(() => g.find(M1));
  res.find3 = short(f3); res.n3 = (f3.results ?? []).length;
  res.find1 = short(f1); res.n1 = (f1.results ?? []).length;
  res.read1 = short(await again(() => g.read(key, 1)));
  await g.close();
  res.files3 = sc.grep(M3).length;
  return res;
}

async function main() {
  mkdirSync(`${SCR}/c`, { recursive: true });
  const name = `${family}-${mode}-${nth}`;
  const root = `${SCR}/c/${name}`;
  if (existsSync(root)) rmSync(root, { recursive: true, force: true });
  const sc = new Scene(root);
  const row: any = { name, family, mode, nth: +nth };
  const cdir = `${root}/data/eidnara/context`;
  try {
    const s0 = sc.start();
    if (s0.status !== 0) throw new Error(`start failed: ${s0.out}`);
    let g = await bound(sc, "A", "ws", { session: "s-1", ...OPS });
    if (family === "msdb") {
      // "Yesterday" for the memory store's file: a clean stop before the rule is handed in.
      await g.close();
      sc.stop();
      sc.yesterday();
      sc.start();
      g = await bound(sc, "A2", "ws", { session: "s-1", ...OPS });
    }
    let w = await g.write("W1", put(T1));
    for (let i = 0; i < 10 && w.outcome !== "written"; i++) { await sleep(300); w = await g.write("W1", put(T1)); }
    if (w.outcome !== "written") throw new Error(`the put was not written: ${JSON.stringify(w)}`);
    const o = await g.capture({ offer: { parts: [{ id: "m1", by: "user", text: CAP }] } });
    if (o.outcome !== "accepted") throw new Error(`the offer was not accepted: ${JSON.stringify(o)}`);
    row.before = `put -> ${short(w)}; offer -> ${short(o)}`;
    await quiet(sc);
    await g.close();
    if (family === "msd") {
      const del = ["workspace", "delete-memory", "--workspace", "ws", "--operator", "op"];
      let e = sc.host(del), n = 1;
      while (e.status !== 0 && n < 30) { await sleep(700); e = sc.host(del); n++; }
      row.before += `; delete-memory run ${n} time(s) -> exit ${e.status} ${e.out.trim().slice(0, 200)}`;
      if (e.status !== 0) throw new Error(`delete-memory did not end: ${e.out} ${e.err}`);
      await quiet(sc);
    }
    if (family === "msdb") sc.stop(); else await sc.killAndWait();
    sc.forget();
    row.sizes0 = `store.db ${size(`${cdir}/store.db`)} log ${size(`${cdir}/store.db-wal`)}`;
    row.files0 = sc.grep(M3).length;
    if (mode !== "none") sc.arm(mode as any, +nth, SUFFIX[family]);
    sc.mark("begin");
    const s = await sc.hostAsync(["start", "--payload-dir", `${sc.root}/payload`], 60000);
    row.start = `exit ${s.status} ${(() => { try { const j = JSON.parse(s.out.trim().split("\n").pop() ?? ""); return `${j.state}/${j.reason}`; } catch { return s.out.trim().slice(0, 100); } })()}`;
    row.statusLive = stat(sc);
    const fired = sc.syncs().find((l) => l.result === "RZERO" || l.result === "REIO" || l.result === "ROLD");
    row.fired = fired ? `${fired.call} ${fired.path.replace("eidnara/context/", "").replace(/\.inspect-[^/]+/, ".inspect-N")} ${fired.size} bytes ${fired.note}` : null;
    row.sizes1 = `store.db ${size(`${cdir}/store.db`)} log ${size(`${cdir}/store.db-wal`)}`;
    row.live = await take(sc, "L", w.key);
    row.logLive = sc.log().split("\n").filter((l) => /memory store|store\.db|corrupt|malformed|quarantin|unavailable|artifact/i.test(l)).slice(-3).map((l) => l.replaceAll(root, "<root>").slice(0, 500));
    sc.stop();
    await sc.killAndWait();
    sc.forget();
    const s2 = sc.start();
    row.restart = `exit ${s2.status} ${s2.json?.state}/${s2.json?.reason}`;
    row.after = await take(sc, "B", w.key);
    row.statusAfter = stat(sc);
    if (row.after.n3 === 0) {
      // The rule handed in again by the same host session, as a host does that still holds the message.
      const h = await bound(sc, "C", "ws", { session: "s-1", ...OPS });
      const o2 = await h.capture({ offer: { parts: [{ id: "m1", by: "user", text: CAP }] } });
      await h.close();
      const t = await take(sc, "D", w.key);
      row.again = `offer again -> ${short(o2)}; ${t.capture}; Find ${t.find3}`;
    }
  } catch (e: any) { row.error = String(e?.stack ?? e).slice(0, 500); }
  sc.stop();
  await sc.killAndWait();
  appendFileSync(OUT, JSON.stringify(row) + "\n");
  console.log(`${name}: fired=${row.fired} start=${row.start} st=${row.statusLive} live=${JSON.stringify(row.live)} | after=${JSON.stringify(row.after)} again=${row.again ?? "-"}${row.error ? " ERROR " + row.error : ""}`);
  if (!process.env.H705_KEEP) rmSync(root, { recursive: true, force: true });
  process.exit(0);
}
await main();
