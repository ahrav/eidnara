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

import { readdirSync, existsSync } from "node:fs";
const result = (g: Gateway, w: any, deadline = 5000) => cap(g, { result: { work_id: w.work_id, output: model(w.prompt) } }, deadline);

walk("P8-host-killed-before-its-result-and-back-under-another-name", async (sc) => {
  sc.start();
  const T = "Keep every migration script under the folder mg27.";
  const a = await bound(sc, "A", "ws", { ...OPS, session: "s-1" });
  const o1 = await offer(a, "m1", T);
  const w1 = await work(a);
  a.kill();
  // the host comes back under another host session and hands the same sentence in
  const b = await bound(sc, "B", "ws", { ...OPS, session: "s-2" });
  const o2 = await offer(b, "m1", T);
  const d2 = await drain(b);
  const s2 = await standing(sc, "ws", "mg27");
  // the daemon is ended and started: the first lease is gone with it
  await sc.killAndWait(); sc.start();
  const c = await bound(sc, "C", "ws", { ...OPS, session: "s-1" });
  const d1 = await drain(c);
  const s1 = await standing(sc, "ws", "mg27");
  // and a third name: another principal
  const p = await bound(sc, "D", "ws", { ...OPS, session: "s-1", principal: "p-2" });
  const o3 = await offer(p, "m1", T);
  const d3 = await drain(p);
  const s3 = await standing(sc, "ws", "mg27");
  const s3b = await standing(sc, "ws", "mg27", { principal: "p-2" });
  say(`host session s-1: offer -> ${short(o1)}, work -> ${short(w1)}, gateway killed; back as s-2: the same part -> ${short(o2)}, ${d2.join(", ")}; a Find names ${s2.count}; daemon killed and started; s-1 again asks work: ${d1.join(", ")}; a Find names ${s1.count} (${s1.keys.join(",")}); principal p-2 hands the part in: ${short(o3)}, ${d3.join(", ")}; a Find as p-1 names ${s3.count}, as p-2 ${s3b.count}`);
  await b.close(); await c.close(); await p.close();
  return { pair: "host killed between work and result -> back under another host session -> daemon killed -> the first session back", gap: "-", twice: `${s1.count} record(s) for one sentence under two host sessions of one principal; ${s3b.count} visible to a second principal that handed it in too`, back: "-", verdict: s1.count <= 1 ? "HOLDS" : "BY CONTRACT (a part of another host session is a part of its own)" };
});

walk("K1-what-a-kill-inside-a-start-leaves-beside-the-session-store", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws", OPS);
  const o = await offer(g, "m1", "Always name temporary files with the prefix zq17.");
  g.kill();
  const ctx = `${sc.root}/data/eidnara/context`;
  const inspect = () => readdirSync(ctx).filter((n) => n.startsWith(".inspect")).map((n) => `${n.slice(0, 40)}[${readdirSync(`${ctx}/${n}`).join(",")}]`);
  const seen: string[] = []; let left = 0;
  for (const delay of [40, 70, 100, 130, 160, 200, 250, 300, 400, 550]) {
    await sc.killAndWait();
    const p = startAsync(sc);
    await sleep(delay);
    const pid = await sc.killAndWait();
    const dirs = inspect();
    const holds = spawnSync("grep", ["-rlaF", "zq17", ctx]).stdout.toString().trim().split("\n").filter((l) => l.includes(".inspect")).length;
    if (dirs.length) left++;
    seen.push(`${delay}ms:${pid === null ? "no daemon yet" : "killed"}:${dirs.length ? dirs.join("+") + ` (${holds} file(s) there hold the waiting sentence)` : "none"}`);
    await Promise.race([p, sleep(70000)]);
  }
  say(`ten starts behind a kill, each killed: the copies left beside the session store: ${seen.join(" | ")}`);
  await sc.killAndWait();
  sc.start();
  const h = await bound(sc, "B", "ws", OPS);
  let o2 = await offer(h, "m1", "Always name temporary files with the prefix zq17.");
  for (let i = 0; i < 20 && o2.outcome === "unavailable"; i++) { await sleep(300); o2 = await offer(h, "m1", "Always name temporary files with the prefix zq17."); }
  const after = inspect();
  const del = sc.host(["workspace", "delete-memory", "--workspace", "ws", "--operator", "op"]);
  let e = del, n = 1;
  while (e.status !== 0 && n < 30) { await sleep(700); e = sc.host(["workspace", "delete-memory", "--workspace", "ws", "--operator", "op"]); n++; }
  const files = grep(sc, "zq17");
  say(`a whole start: copies left: ${after.length ? after.join("+") : "none"}; delete-memory x${n} -> exit ${e.status} ${e.out.trim()}; files under the data root that hold the waiting sentence: ${files.length} ${files.join(",")}`);
  await h.close();
  const ok = after.length === 0 && e.status === 0 && files.length === 0;
  return { pair: "daemon killed -> killed again inside the start (ten times) -> a whole start -> delete-memory", gap: "-", twice: "-", back: `${left} of 10 cuts left a copy of the session store beside it; behind a whole start ${after.length} stand; behind the delete's done ${files.length} file(s) hold the sentence`, verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
