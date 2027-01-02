// One case with every word (outside seat h705): one wrong read of the kernel store's log inside a start.
//   bun replay-wrong-read.ts <scratch root> [control|rzero|reio] [frame] [correct|retire]
// A rule is written and corrected (both answered `written`), and the daemon is ended by SIGKILL, so both commits stand
// in `kernel.sqlite-wal` alone. The next start runs with the library giving zeros, once, for the read of one frame of
// that log when the daemon reads the log for the second time; every other read is true, and so is every later start.
import { Scene, bound, put, content, short, sleep } from "./lib.ts";
import { spawnSync } from "node:child_process";
import { statSync, existsSync, rmSync } from "node:fs";

const root = process.argv[2];
const mode = process.argv[3] ?? "rzero";
const frame = +(process.argv[4] ?? 5);
const second = process.argv[5] ?? "correct";   // or "retire": the rule is taken out in place of corrected
const say = (s: string) => console.log(s);
const sc = new Scene(root);
const kdir = `${root}/data/eidnara/context/kernel`;
const sum = (p: string) => existsSync(p) ? `${statSync(p).size} bytes sha256 ${spawnSync("sha256sum", [p]).stdout.toString().slice(0, 16)}…` : "absent";
const files = () => `kernel.sqlite ${sum(`${kdir}/kernel.sqlite`)}; kernel.sqlite-wal ${sum(`${kdir}/kernel.sqlite-wal`)}; acknowledged-commits ${sum(`${kdir}/acknowledged-commits`)}`;
const stat = () => { const t = sc.host(["status"]); const j = t.json; return j ? `${j.state}/${j.reason}${(j.checks ?? []).filter((k: any) => k.status !== "pass").map((k: any) => ` ${k.id}:${k.status}/${k.reason}`).join("")}` : `exit ${t.status}`; };
const M1 = "quillfen", M2 = "brindlemoor";
async function look(name: string, key: string) {
  const g = await bound(sc, name, "ws", { session: `s-${name}` });
  const again = async (f: () => Promise<any>) => { let a = await f(); for (let i = 0; i < 10 && (a.outcome === "unavailable" || (a.sources ?? []).some((s: any) => s.outcome === "unavailable")); i++) { await sleep(300); a = await f(); } return a; };
  const f1 = await again(() => g.find(M1)), f2 = await again(() => g.find(M2)), r1 = await again(() => g.read(key, 1)), r2 = await again(() => g.read(key, 2));
  await g.close();
  return `Find "${M1}" -> ${short(f1)}; Find "${M2}" -> ${short(f2)}; Read revision 1 -> ${short(r1)}; Read revision 2 -> ${short(r2)}`;
}
const lastLog = () => sc.log().split("\n").filter((l) => /kernel store/.test(l)).slice(-1).map((l) => l.replaceAll(root, "<root>")).join("");

const s0 = sc.start();
say(`$ eidnara-host start -> exit ${s0.status} ${s0.json?.state}/${s0.json?.reason}`);
const g = await bound(sc, "A");
const w = await g.write("W1", put(`the ${M1} marker lives in harbor one`));
say(`write W1 put -> ${JSON.stringify(w)}`);
const c = second === "retire"
  ? await g.write("W2", { retire: { key: w.key, revision: 1 } })
  : await g.write("W2", { correct: { key: w.key, revision: 1, content: content(`the ${M2} marker lives in harbor two`) } });
say(`write W2 ${second} -> ${JSON.stringify(c)}`);
await sleep(3500);
await g.close();
say(`before the kill: ${await look("P", w.key)}`);
const pid = await sc.killAndWait();
sc.forget();
say(`the daemon (pid ${pid}) is ended by SIGKILL. ${files()}`);
if (mode !== "control") {
  // The second time the starting daemon reads the log's frame `frame` (at offset 32 + 4120 * (frame - 1)).
  const size = statSync(`${kdir}/kernel.sqlite-wal`).size;
  const frames = (size - 32) / 4120;
  say(`the log holds ${frames} frames; the order: the read of frame ${frame} at offset ${32 + 4120 * (frame - 1)} answers zeros once, the second time the daemon reads it`);
  sc.armAt(mode as any, 32 + 4120 * (frame - 1), 2, "kernel/kernel.sqlite-wal");
}
const s1 = sc.start();
say(`$ eidnara-host start -> exit ${s1.status} ${s1.json?.state}/${s1.json?.reason}`);
const fired = sc.syncs().filter((l) => l.result === "RZERO" || l.result === "REIO");
say(`the library: ${fired.length ? fired.map((l) => `${l.call} of ${l.path} ${l.size} bytes ${l.note} answered ${l.result === "RZERO" ? "zeros" : "EIO"}`).join("; ") : "no read was changed"}`);
say(`$ eidnara-host status -> ${stat()}`);
say(`a gateway: ${await look("L", w.key)}`);
say(`the daemon's log: ${lastLog() || "(no line on the kernel store)"}`);
say(`on disk now: ${files()}`);
const st = sc.stop();
say(`$ eidnara-host stop -> exit ${st.status} ${st.json?.state}/${st.json?.reason}`);
await sc.killAndWait();
sc.forget();
say(`on disk, stopped: ${files()}`);
const s2 = sc.start();
say(`$ eidnara-host start (no read is changed from here on) -> exit ${s2.status} ${s2.json?.state}/${s2.json?.reason}`);
say(`$ eidnara-host status -> ${stat()}`);
say(`a gateway: ${await look("B", w.key)}`);
say(`the daemon's log: ${lastLog() || "(no line on the kernel store)"}`);
if (/kernel_unavailable/.test(stat())) {
  sc.stop();
  await sc.killAndWait();
  rmSync(`${kdir}/acknowledged-commits`);
  say(`the way the log names: the daemon stopped, "acknowledged-commits" removed "to accept the store as it stands"`);
  const s3 = sc.start();
  say(`$ eidnara-host start -> exit ${s3.status} ${s3.json?.state}/${s3.json?.reason}; status -> ${stat()}`);
  say(`a gateway: ${await look("C", w.key)}`);
  const h = await bound(sc, "D", "ws", { session: "s-D" });
  const a1 = await h.write("W1", put(`the ${M1} marker lives in harbor one`));
  say(`write W1 put sent again -> ${JSON.stringify(a1)}`);
  await h.close();
  say(`on disk: ${files()}; files under the data root that hold "${M2}": ${sc.grep(M2).length}`);
}
sc.stop();
await sc.killAndWait();
process.exit(0);
