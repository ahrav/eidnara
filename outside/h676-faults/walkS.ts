// S: failed reads (EIO) of the kernel store's file and log while the daemon serves: strace attached to the running
// daemon refuses every pread64 of the file for a few seconds, and a gateway asks a Find and a Read of a record
// that stands, and of one that was retired, all the while.
import { Scene, Gateway, content, short, sleep, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";

async function settled(g: Gateway, id: string, form: object) {
  let a = await g.write(id, form);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form); }
  return a;
}
walk("S1-failed-reads-of-the-kernel-store-while-it-serves", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const kept = await settled(g, "Wk", put("the lantern rests under the third stair"));
  const gone = await settled(g, "Wg", put("the anchor hangs behind the green door"));
  await settled(g, "Wr", { retire: { key: gone.key, revision: 1 } });
  for (let i = 0; i < 60; i++) await settled(g, `F${i}`, put(`filler line ${i} of the harbor log ${"x".repeat(300)}`));
  const rows: string[] = []; let wrong = 0;
  for (const file of ["kernel.sqlite", "kernel.sqlite-wal"]) {
    const pid = sc.daemonPid();
    const path = `${sc.root}/data/eidnara/context/kernel/${file}`;
    const trace = `${sc.root}/strace-${file}.txt`;
    const st = spawn("strace", ["-I", "2", "-f", "-p", String(pid), "-o", trace, "-P", path, "-e", "trace=pread64,preadv,preadv2,read", "-e", "inject=pread64,preadv,preadv2,read:error=EIO"], { stdio: ["ignore", "ignore", "ignore"] });
    await sleep(700);
    const seen = new Map<string, number>();
    const t0 = Date.now();
    while (Date.now() - t0 < 4000) {
      const f = await g.find("lantern"), r = await g.read(kept.key, 1), fg = await g.find("anchor"), rg = await g.read(gone.key, 1);
      const w = await g.write(`N-${file}-${Date.now()}`, put("a line written while reads fail"));
      const word = `Find ${short(f)}; Read ${short(r)}; retired: Find ${(fg.results ?? []).length} ${fg.sources?.[0]?.outcome ?? short(fg)}, Read ${short(rg)}; a put ${short(w).replace(/ mem_.*/, "")}`;
      seen.set(word, (seen.get(word) ?? 0) + 1);
      const silent = (f.sources?.[0]?.outcome === "complete" && (f.results ?? []).length !== 1) || r.outcome === "missing" || r.outcome === "changed" || (fg.results ?? []).length > 0 || rg.outcome === "content";
      if (silent) wrong++;
      if (f._ended) break;
      await sleep(40);
    }
    st.kill("SIGINT");
    await sleep(500);
    const injected = spawnSync("grep", ["-c", "INJECTED", trace]).stdout.toString().trim();
    const after = g.ended ? null : [await g.find("lantern"), await g.read(kept.key, 1)];
    const line = `${file}: every read of it refused for 4 s (${injected} refused): ${[...seen.entries()].map(([k, v]) => `${v}x [${k}]`).join(" ").slice(0, 700)}; fault lifted: ${after ? `Find ${short(after[0])}; Read ${short(after[1])}` : "the gateway's output had ended"}; daemon ${sc.daemonPid() === pid ? "the same process" : "another or none"}`;
    rows.push(line); say(line);
    if (g.ended) break;
  }
  const log = sc.log().split("\n").filter((l) => /kernel|store/.test(l) && !/memory-store: kept|source capture|search lifecycle|memory_reviewer|configuration/.test(l)).slice(-4).join(" / ").slice(0, 500);
  say(`the daemon's log: ${log || "no line of a store"}`);
  await g.close();
  return { pair: "failed reads of the kernel store's file and of its log while the daemon serves", gap: rows.join(" | ").slice(0, 600), twice: "-", back: `${wrong} answer(s) that said complete with none, missing or changed for the record that stands, or gave the retired one`, verdict: wrong === 0 ? "HOLDS" : "FAILS" };
});
await run();
