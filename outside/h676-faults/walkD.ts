// Family D: a daemon killed with its session store's log standing, and the start behind it on a volume that has no
// room for the copy that the start makes of that store (strace refuses each copy_file_range of the start and of the
// daemon it spawns with ENOSPC; ending strace is the volume with room again).
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";
import { readdirSync, statSync, existsSync } from "node:fs";

const OPS = { operations: ["find", "read", "write", "capture", "infer"] };
const cap = (g: Gateway, form: object, deadline_ms = 5000) => g.ask({ capture: { request_id: g.rid(), handle: g.handle, deadline_ms, ...form } });
function model(prompt: string): string {
  const p = JSON.parse(prompt);
  return JSON.stringify({ version: 1, decisions: p.messages.map((m: any) => ({ message_id: m.id, memories: m.role === "user" ? [{ category: "PROJECT_RULES", content: m.text, quote: m.text, speaker: "user", lifetime: "lasting" }] : [] })) });
}
async function settled(g: Gateway, id: string, form: object) {
  let a = await g.write(id, form);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form); }
  return a;
}
const context = (sc: Scene) => `${sc.root}/data/eidnara/context`;
const ls = (sc: Scene) => readdirSync(context(sc)).filter((n) => n.startsWith("store.db") || n.startsWith(".inspect")).map((n) => `${n}:${statSync(`${context(sc)}/${n}`).isDirectory() ? "dir[" + readdirSync(`${context(sc)}/${n}`).join(",") + "]" : statSync(`${context(sc)}/${n}`).size}`).join(" ");

for (const [id, when, label] of [["D1", "1+", "every copy refused"], ["D2", "3+", "the copy of the store's file lands and that of its log is refused"]] as const) {
  walk(`${id}-start-behind-a-kill-with-no-room-for-the-stores-copy`, async (sc) => {
    sc.start();
    const g = await bound(sc, "A", "ws", OPS);
    const kept = await settled(g, "Wk", put("the lantern rests under the third stair"));
    const o = await cap(g, { offer: { parts: [{ id: "m1", by: "user", text: "Always name temporary files with the prefix zq17." }] } });
    g.kill();
    await sc.killAndWait();
    say(`put -> ${short(kept)}; offer -> ${short(o)}; gateway and daemon killed; the session store's files: ${ls(sc)}`);
    const trace = `${sc.root}/strace.txt`;
    const st = spawn("strace", ["-I", "2", "-f", "-o", trace, "-e", "trace=copy_file_range", "-e", `inject=copy_file_range:error=ENOSPC:when=${when}`, BIN, "start", "--payload-dir", `${sc.root}/payload`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
    let out = "";
    st.stdout!.on("data", (d) => (out += d));
    for (let i = 0; i < 300 && !out.includes("\n"); i++) await sleep(250);
    const rec = (() => { try { return JSON.parse(out.trim().split("\n")[0]); } catch { return { state: "?", reason: out.slice(0, 100) }; } })();
    await sleep(1500);
    const injected = spawnSync("grep", ["-c", "INJECTED", trace]).stdout.toString().trim();
    const status = sc.status();
    const h = new Gateway(sc, "B");
    const b = await h.bind("ws", OPS);
    let f: any = null, r: any = null, w: any = null, o2: any = null, wk: any = null;
    if (h.handle) {
      f = await h.find("lantern");
      for (let i = 0; i < 20 && f.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(500); f = await h.find("lantern"); }
      r = await h.read(kept.key, 1);
      w = await h.write("Wn", put("the ombrelgate crane is rated for nine tons"));
      o2 = await cap(h, { offer: { parts: [{ id: "m2", by: "user", text: "Begin every branch with hx42." }] } });
      wk = await cap(h, { work: {} });
    }
    const log = sc.log().split("\n").filter((l) => /open failed|store|inspect|space/i.test(l)).slice(-4).join(" / ").slice(0, 500);
    say(`start with ${label} (${injected} calls refused) -> ${rec.state}/${rec.reason}; status -> ${status.json?.state}/${status.json?.reason} checks ${JSON.stringify((status.json?.checks ?? []).filter((c: any) => c.status !== "pass")).slice(0, 300)}; Bind -> ${short(b)}; Find -> ${short(f)}; Read -> ${short(r)}; a new put -> ${short(w)}; an offer -> ${short(o2)}; work -> ${short(wk)}; files: ${ls(sc)}; log: ${log}`);
    // room again: strace ends, the daemon goes on
    st.kill("SIGINT");
    const ended = await Promise.race([new Promise((res) => st.on("exit", () => res("ended"))), sleep(5000).then(() => "STILL RUNNING")]);
    say(`strace: ${ended}; calls refused by then: ${spawnSync("grep", ["-c", "INJECTED", trace]).stdout.toString().trim()}`);
    let o3: any = null, wk2: any = null, f2: any = null;
    const t0 = Date.now();
    if (h.handle) {
      for (let i = 0; i < 24; i++) { o3 = await cap(h, { offer: { parts: [{ id: "m2", by: "user", text: "Begin every branch with hx42." }] } }); if (o3.outcome === "accepted") break; await sleep(2500); }
      wk2 = await cap(h, { work: {} });
      f2 = await h.find("lantern");
    }
    say(`room again (strace ended), no restart: for ${Math.round((Date.now() - t0) / 1000)} s an offer -> ${short(o3)}; work -> ${short(wk2)}; Find -> ${short(f2)}; files: ${ls(sc)}`);
    await h.close();
    const rs = sc.host(["restart", "--payload-dir", `${sc.root}/payload`]);
    const k = await bound(sc, "C", "ws", OPS);
    let o4 = await cap(k, { offer: { parts: [{ id: "m2", by: "user", text: "Begin every branch with hx42." }] } });
    for (let i = 0; i < 20 && o4.outcome === "unavailable"; i++) { await sleep(300); o4 = await cap(k, { offer: { parts: [{ id: "m2", by: "user", text: "Begin every branch with hx42." }] } }); }
    const words: string[] = [];
    for (let i = 0; i < 6; i++) {
      let wq = await cap(k, { work: {} });
      for (let j = 0; j < 6 && wq.outcome !== "work"; j++) { await sleep(250); wq = await cap(k, { work: {} }); }
      if (wq.outcome !== "work") { words.push(short(wq)); break; }
      const rr = await cap(k, { result: { work_id: wq.work_id, output: model(wq.prompt) } });
      words.push(`work(${JSON.parse(wq.prompt).messages.length} msg)->${short(rr)}`);
    }
    const s1 = await standing(sc, "ws", "zq17"), s2 = await standing(sc, "ws", "hx42"), s3 = await standing(sc, "ws", "lantern");
    await k.close();
    say(`restart -> ${rs.json?.state}/${rs.json?.reason}; the offer again -> ${short(o4)}; ${words.join(", ")}; Finds name: the statement offered before the kill ${s1.count}, the one offered behind it ${s2.count}, the kept put ${s3.count}; files: ${ls(sc)}`);
    const ok = s3.count === 1 && s1.count <= 1 && s2.count <= 1;
    return { pair: `daemon killed -> start with no room for the copy of the session store (${label}) -> room again -> restart`, gap: `no room: Find ${short(f)}, Read ${short(r)}, put ${short(w)}, offer ${short(o2)}, work ${short(wk)}`, twice: `kept ${s3.count}, statements ${s1.count} and ${s2.count}`, back: "-", verdict: ok ? "HOLDS" : "FAILS", note: `the statement offered before the kill is stored ${s1.count} time(s) at the end` };
  });
}
await run();
