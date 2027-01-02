// The read that lies once inside a start (outside seat h705): `bun rwalk.ts <family> <mode> <n>` runs one case and
// appends its row to $H705_OUT. The n-th read that the starting daemon makes of one file answers zeros (`rzero`) or
// the bytes that the file held "yesterday" (`rold`); every other read, and every later start, is true.
//   wal  kernel.sqlite-wal behind a daemon ended by SIGKILL: a rule and its correction stand in the log alone
//   db   kernel.sqlite behind a clean stop: yesterday's copy holds the rule, today's holds its correction
//   ack  the record `acknowledged-commits`, behind a daemon ended by SIGKILL
//   dbe  kernel.sqlite behind a clean stop: yesterday's copy holds the rule, today's store has erased it (`done`)
import { Scene, Gateway, bound, put, content, short, sleep } from "./lib.ts";
import { appendFileSync, rmSync, existsSync, mkdirSync, writeFileSync, statSync } from "node:fs";

const SCR = process.env.H705_SCRATCH!;
const OUT = process.env.H705_OUT ?? `${process.env.HOME}/research/outside/h705/rows-read.jsonl`;
const [family, mode, nth] = process.argv.slice(2);
const M1 = "quillfen", M2 = "brindlemoor";
const T1 = `the ${M1} marker lives in harbor one`, T2 = `the ${M2} marker lives in harbor two`;
const SUFFIX: Record<string, string> = { wal: "kernel/kernel.sqlite-wal", db: "kernel/kernel.sqlite", ack: "kernel/acknowledged-commits", dbe: "kernel/kernel.sqlite" };
const eraseArgs = (key: string) => ["workspace", "erase-record", "--workspace", "ws", "--key", key, "--operator", "op"];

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
const startWord = (s: { status: number | null; out: string; err: string; timedOut?: boolean }) => {
  if (s.timedOut) return "(no end in the wait; the command was ended)";
  let j: any = null;
  try { j = JSON.parse(s.out.trim().split("\n").pop() ?? ""); } catch {}
  if (!j) return `exit ${s.status} ${s.out.trim().slice(0, 200)} | ${s.err.trim().slice(0, 200)}`;
  const bad = (j.checks ?? []).filter((c: any) => c.status !== "pass").map((c: any) => `${c.id}:${c.status}/${c.reason}`).join(",");
  return `exit ${s.status} ok=${j.ok} state=${j.state} reason=${j.reason}${bad ? " checks " + bad : ""}`;
};
const stat = (sc: Scene) => { const t = sc.host(["status"], { timeoutMs: 15000 }); const j = t.json; return j ? `${j.state}/${j.reason}${(j.checks ?? []).filter((k: any) => k.status !== "pass").map((k: any) => ` ${k.id}:${k.status}/${k.reason}`).join("")}` : `exit ${t.status} ${t.out.trim().slice(0, 120)}`; };
const size = (p: string) => { try { return statSync(p).size; } catch { return -1; } };

async function look(sc: Scene, key: string, name: string) {
  const res: any = {};
  let g: Gateway;
  try { g = await bound(sc, name, "ws", { session: `s-${name}` }); } catch (e) { return { bind: String(e).slice(0, 160) }; }
  const again = async (f: () => Promise<any>) => { let a = await f(); for (let i = 0; i < 12 && (a.outcome === "unavailable" || (a.sources ?? []).some((s: any) => s.outcome === "unavailable")); i++) { await sleep(300); a = await f(); } return a; };
  const f1 = await again(() => g.find(M1)), f2 = await again(() => g.find(M2));
  res.find1 = short(f1); res.n1 = (f1.results ?? []).length;
  res.find2 = short(f2); res.n2 = (f2.results ?? []).length;
  res.read1 = short(await again(() => g.read(key, 1)));
  res.read2 = short(await again(() => g.read(key, 2)));
  await g.close();
  res.files1 = sc.grep(M1).length; res.files2 = sc.grep(M2).length;
  return res;
}

async function main() {
  mkdirSync(`${SCR}/c`, { recursive: true });
  const outDir = OUT.replace(/\/[^/]*$/, "");
  mkdirSync(`${outDir}/logs`, { recursive: true });
  const name = `${family}-${mode}-${nth}`;
  const root = `${SCR}/c/${name}`;
  if (existsSync(root)) rmSync(root, { recursive: true, force: true });
  const sc = new Scene(root);
  const row: any = { name, family, mode, nth: +nth };
  const kdir = `${root}/data/eidnara/context/kernel`;
  try {
    const s0 = sc.start();
    if (s0.status !== 0) throw new Error(`start failed: ${s0.out}`);
    let g = await bound(sc, "A");
    let w = await g.write("W1", put(T1));
    for (let i = 0; i < 10 && w.outcome !== "written"; i++) { await sleep(300); w = await g.write("W1", put(T1)); }
    if (w.outcome !== "written") throw new Error(`the put was not written: ${JSON.stringify(w)}`);
    const key = w.key;
    await quiet(sc);
    if (family === "db" || family === "dbe") {
      await g.close();
      sc.stop();
      sc.yesterday();
      sc.start();
      g = await bound(sc, "A2", "ws", { session: "s-1" });
    }
    if (family === "dbe") {
      await g.close();
      let e = sc.host(eraseArgs(key)), n = 1;
      while (e.status !== 0 && n < 30) { await sleep(700); e = sc.host(eraseArgs(key)); n++; }
      row.before = `erase-record run ${n} time(s) -> exit ${e.status} ${e.out.trim()}`;
      if (e.status !== 0) throw new Error(`the erase did not reach done: ${e.out} ${e.err}`);
    } else {
      const c = await g.write("W2", { correct: { key, revision: 1, content: content(T2) } });
      if (c.outcome !== "written") throw new Error(`the correction was not written: ${JSON.stringify(c)}`);
      row.before = `put -> ${short(w)}; correct -> ${short(c)}`;
      await quiet(sc);
      await g.close();
    }
    if (family === "db" || family === "dbe") sc.stop(); else await sc.killAndWait();
    sc.forget();
    row.sizes0 = `kernel.sqlite ${size(`${kdir}/kernel.sqlite`)} log ${size(`${kdir}/kernel.sqlite-wal`)}`;
    row.files0 = `${sc.grep(M1).length}/${sc.grep(M2).length}`;
    sc.arm(mode as any, +nth, SUFFIX[family]);
    sc.mark("begin");
    const s = await sc.hostAsync(["start", "--payload-dir", `${sc.root}/payload`], 60000);
    row.start = startWord(s);
    row.live = await look(sc, key, "L");
    row.statusLive = stat(sc);
    const fired = sc.syncs().find((l) => l.result === "RZERO" || l.result === "ROLD" || l.result === "REIO");
    row.fired = fired ? `${fired.call} ${fired.path.replace("eidnara/context/", "")} ${fired.size} bytes ${fired.note}` : null;
    row.logLive = sc.log().split("\n").filter((l) => /kernel store|corrupt|malformed|unsupported|unavailable|starts empty|identity/i.test(l)).slice(-4).map((l) => l.replaceAll(root, "<root>").slice(0, 700));
    // The person's next act: the daemon is stopped and started, as `eidnara daemon restart` does.
    const st = sc.stop();
    row.stop = `exit ${st.status} ${st.json?.state}/${st.json?.reason}`;
    await sc.killAndWait();
    sc.forget();
    row.sizes1 = `kernel.sqlite ${size(`${kdir}/kernel.sqlite`)} log ${size(`${kdir}/kernel.sqlite-wal`)}`;
    const s2 = await sc.hostAsync(["start", "--payload-dir", `${sc.root}/payload`], 60000);
    row.restart = startWord(s2);
    row.after = await look(sc, key, "B");
    row.statusAfter = stat(sc);
    // One more stop and start, for a store that the start behind the fault refused.
    if (/kernel_unavailable/.test(row.statusAfter)) {
      sc.stop(); await sc.killAndWait(); sc.forget();
      const s3 = await sc.hostAsync(["start", "--payload-dir", `${sc.root}/payload`], 60000);
      const l3 = await look(sc, key, "C");
      row.second = `${startWord(s3)}; status ${stat(sc)}; Find ${l3.find1 ?? l3.bind}; files that hold the rule's text ${l3.files1}, the correction's ${l3.files2}`;
    }
    row.logAfter = sc.log().split("\n").filter((l) => /kernel store|corrupt|malformed|unsupported|starts empty|identity/i.test(l)).slice(-3).map((l) => l.replaceAll(root, "<root>").slice(0, 700));
  } catch (e: any) { row.error = String(e?.stack ?? e).slice(0, 600); }
  sc.stop();
  await sc.killAndWait();
  appendFileSync(OUT, JSON.stringify(row) + "\n");
  console.log(`${name}: fired=${row.fired} start=${row.start} live=${JSON.stringify(row.live)} st=${row.statusLive} | restart=${row.restart} after=${JSON.stringify(row.after)} st=${row.statusAfter}${row.error ? " ERROR " + row.error : ""}`);
  if (!process.env.H705_KEEP) rmSync(root, { recursive: true, force: true });
  process.exit(0);
}
await main();
