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

walk("P1-result-twice-and-offer-twice", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws", OPS);
  const T = "Always name temporary files with the prefix zq17.";
  const o = await offer(g, "m1", T);
  const w = await work(g);
  const r1 = await cap(g, { result: { work_id: w.work_id, output: model(w.prompt) } });
  const r2 = await cap(g, { result: { work_id: w.work_id, output: model(w.prompt) } });
  const o2 = await offer(g, "m1", T);
  const d = await drain(g);
  const s = await standing(sc, "ws", "zq17");
  const rd = s.keys.length ? await g.read(s.keys[0].split("@")[0], Number(s.keys[0].split("@")[1])) : null;
  say(`offer -> ${short(o)}; work -> ${short(w)} lease ${w.lease_ms} ms; result -> ${short(r1)}; the result again -> ${short(r2)}; the offer again -> ${short(o2)}; then ${d.join(", ")}; a Find names ${s.count}; Read -> ${JSON.stringify(rd).slice(0, 400)}`);
  await g.close();
  const ok = r1.outcome === "taken" && r2.outcome === "expired" && s.count === 1;
  return { pair: "late reply (a result handed back twice) -> the same offer again", gap: `second result: ${short(r2)}`, twice: `${s.count} record(s)`, back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("P2-daemon-killed-inside-a-result", async (sc) => {
  sc.start();
  const seen: string[] = []; let ok = true;
  for (const [i, delay] of [0, 1, 2, 4, 8, 15, 30, 60, 120, 400].entries()) {
    const word = `kq${i}vex`, T = `Begin every branch name with the word ${word}.`;
    let g = await bound(sc, "A", "ws", OPS);
    const o = await offer(g, `m${i}`, T);
    const w = await work(g);
    if (w.outcome !== "work") { seen.push(`cut ${delay} ms: no work (${short(w)})`); ok = false; await g.close(); continue; }
    g.send({ capture: { request_id: g.rid(), handle: g.handle, deadline_ms: 5000, result: { work_id: w.work_id, output: model(w.prompt) } } });
    await sleep(delay);
    await sc.killAndWait();
    const first = await g.next(3000);
    await g.close();
    sc.start();
    g = await bound(sc, "B", "ws", OPS);
    let again = await cap(g, { result: { work_id: w.work_id, output: model(w.prompt) } });
    for (let j = 0; j < 10 && again.outcome === "unavailable"; j++) { await sleep(300); again = await cap(g, { result: { work_id: w.work_id, output: model(w.prompt) } }); }
    const s0 = await standing(sc, "ws", word);
    const d = await drain(g);
    const s1 = await standing(sc, "ws", word);
    await g.close();
    const line = `cut ${delay} ms behind the result's line: first answer ${short(first)}; after the start the result again -> ${short(again)}, a Find names ${s0.count}; then ${d.join(", ")}; a Find names ${s1.count}`;
    seen.push(line); say(line);
    if (s1.count > 1) ok = false;
  }
  const lost = seen.filter((l) => / a Find names 0$/.test(l)).length;
  return { pair: "daemon killed inside a result -> start -> the result again, then work until idle", gap: "see steps", twice: ok ? "no statement stands twice" : "A STATEMENT STANDS TWICE", back: "-", verdict: ok ? (lost ? `HOLDS (${lost} of 10 statements not yet stored when the walk ended)` : "HOLDS") : "FAILS", note: `${lost} statements named by no Find at the walk's end` };
});
await run();
