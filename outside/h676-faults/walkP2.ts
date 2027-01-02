// Family P: the capture road of the portable contract (offer, work, result) with a scripted model in the host's place,
// around a killed daemon, a held daemon, a lost gateway and the operator's delete.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawnSync } from "node:child_process";

const OPS = { operations: ["find", "read", "write", "capture", "infer"] };
const cap = (g: Gateway, form: object, deadline_ms = 5000, wait = 20000) => g.ask({ capture: { request_id: g.rid(), handle: g.handle, deadline_ms, ...form } }, wait);
/** The scripted model: one lasting rule of the user's for each user message of the prompt, quoted whole. */
function model(prompt: string): string {
  const p = JSON.parse(prompt);
  return JSON.stringify({ version: 1, decisions: p.messages.map((m: any) => ({ message_id: m.id, memories: m.role === "user" ? [{ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" }] : [] })) });
}
async function work(g: Gateway, tries = 12, gapMs = 250) {
  let w: any;
  for (let i = 0; i < tries; i++) { w = await cap(g, { work: {} }); if (w.outcome === "work") return w; await sleep(gapMs); }
  return w;
}
/** Asks for work until idle, running the scripted model on each piece; returns the words of each step. */
async function drain(g: Gateway, max = 6) {
  const words: string[] = [];
  for (let i = 0; i < max; i++) {
    const w = await work(g, 6);
    if (w.outcome !== "work") { words.push(short(w)); break; }
    const r = await cap(g, { result: { work_id: w.work_id, output: model(w.prompt) } });
    words.push(`work(${JSON.parse(w.prompt).messages.length} msg)->result ${short(r)}`);
  }
  return words;
}
const grep = (sc: Scene, m: string) => spawnSync("grep", ["-rlaF", m, `${sc.root}/data`]).stdout.toString().trim().split("\n").filter(Boolean).map((p) => p.replace(sc.root + "/data/", ""));
const offer = (g: Gateway, id: string, text: string) => cap(g, { offer: { parts: [{ id, by: "user", text }] } });

async function untilDone(sc: Scene, args: string[], tries = 40) {
  let e = sc.host(args), n = 1;
  while (e.status !== 0 && n < tries) { await sleep(700); e = sc.host(args); n++; }
  return { e, n };
}
const word = (e: { status: number | null; out: string; err: string }) => `exit ${e.status} ${e.out.trim().slice(0, 200) || "(no line)"}${e.out.trim() ? "" : " | " + e.err.trim().slice(0, 160)}`;
const result = (g: Gateway, w: any, deadline = 5000) => cap(g, { result: { work_id: w.work_id, output: model(w.prompt) } }, deadline);

walk("P3-lease-stands-host-and-daemon-killed-host-back", async (sc) => {
  sc.start();
  const T = "Write every changelog entry under the heading kp93.";
  let g = await bound(sc, "A", "ws", OPS);
  const o = await offer(g, "m1", T);
  const w1 = await work(g);
  g.kill();
  await sc.killAndWait();
  sc.start();
  g = await bound(sc, "B", "ws", OPS);
  const t0 = Date.now();
  const w2 = await work(g, 40, 250);
  const waited = Date.now() - t0;
  const r2 = w2.outcome === "work" ? await result(g, w2) : null;
  const late = await result(g, w1);
  const d = await drain(g);
  const s = await standing(sc, "ws", "kp93");
  say(`offer -> ${short(o)}; work -> ${short(w1)}; gateway killed, daemon killed, started; the same host session asks work -> ${short(w2)} after ${waited} ms; its result -> ${short(r2)}; the first lease's result, late -> ${short(late)}; then ${d.join(", ")}; a Find names ${s.count}`);
  await g.close();
  const ok = s.count === 1 && late.outcome === "expired";
  return { pair: "lease stands -> host and daemon killed -> the host back under its session, then the first lease's late result", gap: `late result: ${short(late)}`, twice: `${s.count} record(s)`, back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("P4-delete-memory-while-a-lease-stands-then-the-late-result", async (sc) => {
  sc.start();
  const T = "Name every staging bucket with the suffix vx58.";
  const g = await bound(sc, "A", "ws", OPS);
  const o = await offer(g, "m1", T);
  const w1 = await work(g);
  const del = await untilDone(sc, ["workspace", "delete-memory", "--workspace", "ws", "--operator", "op"]);
  const f0 = grep(sc, "vx58");
  const late = await result(g, w1);
  await sleep(1500);
  const d = await drain(g);
  const s = await standing(sc, "ws", "vx58");
  const f1 = grep(sc, "vx58");
  say(`offer -> ${short(o)}; work -> ${short(w1)}; delete-memory x${del.n} -> ${word(del.e)}; files with the word then: ${f0.length} ${f0.join(",")}; the lease's result, handed back behind the delete -> ${short(late)}; then ${d.join(", ")}; a Find names ${s.count}; files with the word: ${f1.length} ${f1.join(",")}`);
  await sc.killAndWait(); sc.start();
  const h = await bound(sc, "B", "ws", OPS);
  const d2 = await drain(h);
  const s2 = await standing(sc, "ws", "vx58");
  const f2 = grep(sc, "vx58");
  const o2 = await offer(h, "m1", T);
  const d3 = await drain(h);
  const s3 = await standing(sc, "ws", "vx58");
  say(`daemon killed and started: work -> ${d2.join(", ")}; a Find names ${s2.count}; files ${f2.length}; the same part offered again -> ${short(o2)}; work -> ${d3.join(", ")}; a Find names ${s3.count}`);
  await g.close(); await h.close();
  const ok = del.e.status === 0 && s.count === 0 && s2.count === 0 && f1.length === 0 && f2.length === 0;
  return { pair: "source deletion (delete-memory, done) while a lease stands -> the late result -> daemon killed", gap: `late result: ${short(late)}`, twice: "-", back: `Find ${s.count} then ${s2.count}; files ${f1.length} then ${f2.length}; the part offered again: Find ${s3.count}`, verdict: ok ? "HOLDS" : "FAILS", note: `the same part offered again behind the delete is stored ${s3.count} time(s)` };
});

walk("P5-result-and-offer-at-a-held-daemon", async (sc) => {
  sc.start();
  const T = "Tag every release commit with the word jt71.";
  const g = await bound(sc, "A", "ws", OPS);
  sc.signal("STOP");
  const o1 = await cap(g, { offer: { parts: [{ id: "m1", by: "user", text: T }] } }, 1000);
  sc.signal("CONT");
  const o2 = await offer(g, "m1", T);
  const w1 = await work(g);
  sc.signal("STOP");
  const r1 = await result(g, w1, 1000);
  sc.signal("CONT");
  const r2 = await result(g, w1);
  const d = await drain(g);
  const s = await standing(sc, "ws", "jt71");
  say(`daemon held: offer(1000 ms) -> ${short(o1)}; it goes on: the offer again -> ${short(o2)}; work -> ${short(w1)} (${w1.prompt ? JSON.parse(w1.prompt).messages.length : 0} msg); held: result(1000 ms) -> ${short(r1)}; it goes on: the result again -> ${short(r2)}; then ${d.join(", ")}; a Find names ${s.count}`);
  await g.close();
  const ok = s.count === 1;
  return { pair: "timeout on an offer and on a result (held daemon) -> each sent again", gap: `offer ${short(o1)}, result ${short(r1)}`, twice: `${s.count} record(s)`, back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("P7-memory-off-and-archive-while-a-lease-stands", async (sc) => {
  sc.start();
  const seen: string[] = []; let ok = true;
  for (const [i, how] of ["memory off", "archive"].entries()) {
    const wd = `rb${i}6zz`, T = `Keep the retry budget at ${wd} attempts.`;
    const g = await bound(sc, "A", "ws", OPS);
    const o = await offer(g, `m${i}`, T);
    const w1 = await work(g);
    if (how === "memory off") sc.userConfig({ memory: { enabled: false } });
    else sc.host(["workspace", "archive", "--workspace", "ws", "--operator", "op"]);
    await sleep(1200);
    const r1 = await result(g, w1);
    const sOff = await standing(sc, "ws", wd);
    await sc.killAndWait(); sc.start();
    if (how === "memory off") sc.userConfig(null);
    else sc.host(["workspace", "restore", "--workspace", "ws", "--operator", "op"]);
    await sleep(1200);
    const h = await bound(sc, "B", "ws", OPS);
    const late = await result(h, w1);
    const d = await drain(h, 4);
    const sOn = await standing(sc, "ws", wd);
    await g.close(); await h.close();
    const line = `${how} while a lease stands: the result -> ${short(r1)}; a new binding's Find names ${sOff.count}; daemon killed and started, ${how === "memory off" ? "memory on" : "restore"}; the result again -> ${short(late)}; work -> ${d.join(", ")}; a Find names ${sOn.count}`;
    seen.push(line); say(line);
    if (sOn.count > 1 || sOff.count > 0) ok = false;
  }
  return { pair: "memory off / archive while a lease stands -> result -> daemon killed -> on again", gap: "see steps", twice: ok ? "no statement twice" : "see steps", back: "nothing served while off", verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
