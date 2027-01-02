// Family R: a daemon killed with its stores' logs standing, and one failed read (EIO) of a store's file or of its log
// inside the start behind it (strace refuses the k-th pread64 of that path in the start and in the daemon it spawns).
import { Scene, Gateway, content, short, sleep, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, statSync } from "node:fs";

async function settled(g: Gateway, id: string, form: object) {
  let a = await g.write(id, form);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form); }
  return a;
}
walk("R1-one-failed-read-inside-the-start-behind-a-kill", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const kept = await settled(g, "Wk", put("the lantern rests under the third stair"));
  const gone = await settled(g, "Wg", put("the anchor hangs behind the green door"));
  const ret = await settled(g, "Wr", { retire: { key: gone.key, revision: 1 } });
  for (let i = 0; i < 30; i++) await settled(g, `F${i}`, put(`filler line ${i} of the harbor log ${"x".repeat(300)}`));
  g.kill();
  const ctx = `${sc.root}/data/eidnara/context`;
  const seen: string[] = []; let wrong = 0;
  for (const file of ["kernel/kernel.sqlite", "kernel/kernel.sqlite-wal", "store.db", "store.db-wal"]) {
    for (const when of [1, 2, 4, 9]) {
      await sc.killAndWait();
      const path = `${ctx}/${file}`;
      if (!existsSync(path)) { seen.push(`${file}: absent behind the kill`); break; }
      const trace = `${sc.root}/strace-${file.replace(/\W/g, "_")}-${when}.txt`;
      const st = spawn("strace", ["-I", "2", "-f", "-o", trace, "-P", path, "-e", "trace=pread64,read,preadv,preadv2", "-e", `inject=pread64,read,preadv,preadv2:error=EIO:when=${when}`, BIN, "start", "--payload-dir", `${sc.root}/payload`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
      let out = "";
      st.stdout!.on("data", (d) => (out += d));
      for (let i = 0; i < 300 && !out.includes("\n"); i++) await sleep(250);
      const rec = (() => { try { return JSON.parse(out.trim().split("\n")[0]); } catch { return { state: "?", reason: out.slice(0, 80) }; } })();
      const h = new Gateway(sc, "B");
      const words = new Map<string, number>(); let final = "";
      for (let i = 0; i < 90; i++) {
        if (!h.handle) { const b = await h.bind("ws", { session: "s-b" }); if (!h.handle) { words.set(`Bind ${short(b)}`, (words.get(`Bind ${short(b)}`) ?? 0) + 1); await sleep(400); continue; } }
        const f = await h.find("lantern"), r = await h.read(kept.key, 1), fg = await h.find("anchor"), rg = await h.read(gone.key, 1);
        const w = `Find ${short(f)}; Read ${short(r)}; retired: Find ${(fg.results ?? []).length} ${fg.sources?.[0]?.outcome}, Read ${short(rg)}`;
        words.set(w, (words.get(w) ?? 0) + 1); final = w;
        const silent = (f.sources?.[0]?.outcome === "complete" && (f.results ?? []).length !== 1) || r.outcome === "missing" || (fg.results ?? []).length > 0 || rg.outcome === "content";
        if (silent) wrong++;
        if (f.sources?.[0]?.outcome === "complete" && r.outcome === "content") break;
        if (f._ended || r._ended) break;
        await sleep(800);
      }
      await h.close();
      const injected = spawnSync("grep", ["-c", "INJECTED", trace]).stdout.toString().trim();
      st.kill("SIGINT");
      await sleep(300);
      const line = `${file}, read ${when} refused (${injected} refused): start ${rec.state}/${rec.reason}; answers until whole: ${[...words.entries()].map(([k, v]) => `${v}x ${k}`).join(" || ").slice(0, 420)}`;
      seen.push(line); say(line);
    }
  }
  await sc.killAndWait();
  const st2 = sc.start();
  const s = await (async () => { for (let i = 0; i < 30; i++) { const x = await standing(sc, "ws", "lantern"); if (x.count === 1) return x; await sleep(300); } return await standing(sc, "ws", "lantern"); })();
  const s2 = await standing(sc, "ws", "anchor");
  say(`a last start with no read refused -> ${st2.json?.state}/${st2.json?.reason}; Finds name the kept one ${s.count} and the retired one ${s2.count}`);
  return { pair: "daemon killed -> one failed read of a store's file or log inside the start (16 cuts)", gap: "see steps", twice: `${s.count} record(s)`, back: `${wrong} answer(s) that said complete with none, missing, or gave the retired text`, verdict: wrong === 0 && s.count === 1 && s2.count === 0 ? "HOLDS" : "FAILS" };
});
await run();
