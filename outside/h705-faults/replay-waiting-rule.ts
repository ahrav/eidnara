// One case with every word (outside seat h705): one wrong read of the memory store's log inside a start.
//   bun replay-waiting-rule.ts <scratch root> [control|rzero|reio] [frame]
// A typed rule is handed in on the capture road (`offer`, answered `accepted`) and waits: no work is asked for. The
// daemon is ended by SIGKILL, so the rule stands in `eidnara/context/store.db-wal` alone. The next start runs with the
// library giving zeros, once, for the first read of one frame of that log; every other read is true, and so is every
// later start.
import { Scene, Gateway, bound, short, sleep } from "./lib.ts";
import { spawnSync } from "node:child_process";
import { statSync, existsSync } from "node:fs";

const root = process.argv[2];
const mode = process.argv[3] ?? "rzero";
const frame = +(process.argv[4] ?? 5);
const say = (s: string) => console.log(s);
const sc = new Scene(root);
const cdir = `${root}/data/eidnara/context`;
const M = "harrowgate";
const CAP = `Always begin a branch name with the word ${M}.`;
const OPS = { operations: ["find", "read", "write", "capture", "infer"] };
const sum = (p: string) => existsSync(p) ? `${statSync(p).size} bytes sha256 ${spawnSync("sha256sum", [p]).stdout.toString().slice(0, 16)}…` : "absent";
const files = () => `store.db ${sum(`${cdir}/store.db`)}; store.db-wal ${sum(`${cdir}/store.db-wal`)}; files under the data root that hold "${M}": ${sc.grep(M).length}${sc.grep(M).length ? " (" + sc.grep(M).map((p) => p.replace("eidnara/context/", "")).join(", ") + ")" : ""}`;
const stat = () => { const t = sc.host(["status"]); const j = t.json; return j ? `${j.state}/${j.reason}${(j.checks ?? []).filter((k: any) => k.status !== "pass").map((k: any) => ` ${k.id}:${k.status}/${k.reason}`).join("")}` : `exit ${t.status}`; };
const model = (prompt: string) => {
  const p = JSON.parse(prompt);
  return JSON.stringify({ version: 1, decisions: p.messages.map((m: any) => ({ message_id: m.id, memories: m.role === "user" ? [{ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" }] : [] })) });
};
/** The host session that handed the rule in comes back, asks for work, and runs the scripted model on what it is given. */
async function take(name: string) {
  const g = await bound(sc, name, "ws", { session: "s-1", ...OPS });
  const words: string[] = [];
  for (let i = 0; i < 3; i++) {
    let w: any;
    for (let k = 0; k < 8; k++) { w = await g.capture({ work: {} }); if (w.outcome === "work") break; await sleep(250); }
    if (w?.outcome !== "work") { words.push(`work -> ${JSON.stringify(w)}`); break; }
    const r = await g.capture({ result: { work_id: w.work_id, output: model(w.prompt) } });
    words.push(`work -> a piece of ${JSON.parse(w.prompt).messages.length} message; result -> ${JSON.stringify(r)}`);
  }
  await sleep(3000);
  const f = await g.find(M);
  await g.close();
  return `${words.join("; ")}; Find "${M}" -> ${short(f)}`;
}
const logLines = (from: number) => sc.log().split("\n").slice(from).filter((l) => /store|capture|malformed|unavailable|corrupt/i.test(l)).map((l) => l.replaceAll(root, "<root>").slice(0, 300));

const s0 = sc.start();
say(`$ eidnara-host start -> exit ${s0.status} ${s0.json?.state}/${s0.json?.reason}`);
const g = await bound(sc, "A", "ws", { session: "s-1", ...OPS });
const o = await g.capture({ offer: { parts: [{ id: "m1", by: "user", text: CAP }] } });
say(`capture offer {"id":"m1","by":"user","text":"${CAP}"} -> ${JSON.stringify(o)}`);
await sleep(3500);
await g.close();
const pid = await sc.killAndWait();
sc.forget();
say(`the daemon (pid ${pid}) is ended by SIGKILL. ${files()}`);
const lines0 = sc.log().split("\n").length;
if (mode !== "control") {
  const size = statSync(`${cdir}/store.db-wal`).size;
  say(`the log holds ${(size - 32) / 4120} frames; the order: the first read of frame ${frame} at offset ${32 + 4120 * (frame - 1)} ${mode === "reio" ? "fails with EIO" : "answers zeros"} once`);
  sc.armAt(mode as any, 32 + 4120 * (frame - 1), 1, "eidnara/context/store.db-wal");
}
const s1 = sc.start();
say(`$ eidnara-host start -> exit ${s1.status} ${s1.json?.state}/${s1.json?.reason}`);
const fired = sc.syncs().filter((l) => l.result === "RZERO" || l.result === "REIO");
say(`the library: ${fired.length ? fired.map((l) => `${l.call} of ${l.path} ${l.size} bytes ${l.note} answered ${l.result === "RZERO" ? "zeros" : "EIO"}`).join("; ") : "no read was changed"}`);
say(`$ eidnara-host status -> ${stat()}`);
say(`on disk: ${files()}`);
say(`the host session comes back: ${await take("L")}`);
say(`the daemon's log since that start, lines that name a store or capture: ${JSON.stringify(logLines(lines0))}`);
const st = sc.stop();
say(`$ eidnara-host stop -> exit ${st.status} ${st.json?.state}/${st.json?.reason}`);
await sc.killAndWait();
sc.forget();
const s2 = sc.start();
say(`$ eidnara-host start (no read is changed from here on) -> exit ${s2.status} ${s2.json?.state}/${s2.json?.reason}; status -> ${stat()}`);
say(`the host session comes back: ${await take("B")}`);
say(`on disk: ${files()}`);
const h = await bound(sc, "C", "ws", { session: "s-1", ...OPS });
const o2 = await h.capture({ offer: { parts: [{ id: "m1", by: "user", text: CAP }] } });
await h.close();
say(`the same offer handed in again -> ${JSON.stringify(o2)}`);
say(`the host session asks: ${await take("D")}`);
sc.stop();
await sc.killAndWait();
process.exit(0);
