// R2: which failed read closes a store for good: one read (EIO) of a store's file refused inside a start, at the n-th
// pread64 of that file in each thread, behind a stop and behind a kill.
import { Scene, Gateway, content, short, sleep, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

async function settled(g: Gateway, id: string, form: object) {
  let a = await g.write(id, form);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form); }
  return a;
}
walk("R2-the-read-that-closes-a-store-behind-a-stop-and-behind-a-kill", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const kept = await settled(g, "Wk", put("the lantern rests under the third stair"));
  for (let i = 0; i < 30; i++) await settled(g, `F${i}`, put(`filler line ${i} of the harbor log ${"x".repeat(300)}`));
  await g.close();
  const ctx = `${sc.root}/data/eidnara/context`;
  const logPath = `${sc.root}/data/.eidnara-coordination/eidnara.log`;
  const rows: string[] = [];
  for (const mode of ["stop", "kill"] as const) {
    for (const file of ["kernel/kernel.sqlite", "store.db"]) {
      for (const when of [1, 2, 3, 4, 6, 9]) {
        // a whole daemon first, so that the store's log stands (kill) or is written back (stop) from the same state
        if (sc.daemonPid() === null) sc.start();
        const h0 = await bound(sc, "W", "ws", { session: "s-w" });
        await settled(h0, `T-${mode}-${file}-${when}`, put(`a line written ahead of the ${mode}`));
        await h0.close();
        if (mode === "stop") sc.stop(); else await sc.killAndWait();
        await sc.killAndWait();
        const logBefore = readFileSync(logPath, "utf8").length;
        const trace = `${sc.root}/strace.txt`;
        const st = spawn("strace", ["-I", "2", "-f", "-o", trace, "-P", `${ctx}/${file}`, "-e", "trace=pread64", "-e", `inject=pread64:error=EIO:when=${when}`, BIN, "start", "--payload-dir", `${sc.root}/payload`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
        let out = "";
        st.stdout!.on("data", (d) => (out += d));
        for (let i = 0; i < 300 && !out.includes("\n"); i++) await sleep(250);
        const h = new Gateway(sc, "B");
        let opened = -1; const t0 = Date.now();
        for (let i = 0; i < 40 && opened < 0; i++) {
          if (!h.handle) { await h.bind("ws", { session: "s-b" }); if (!h.handle) { await sleep(300); continue; } }
          const f = await h.find("lantern");
          if (f.sources?.[0]?.outcome === "complete" && (f.results ?? []).length === 1) opened = Date.now() - t0; else await sleep(400);
        }
        await h.close();
        const injected = spawnSync("grep", ["-c", "INJECTED", trace]).stdout.toString().trim();
        st.kill("SIGINT");
        await sleep(300);
        const log = readFileSync(logPath, "utf8").slice(logBefore).split("\n").filter((l) => /open (attempt )?failed|open expired/.test(l)).map((l) => l.replace(/^\S+ daemon: /, "").replace(/"\/[^"]*"/g, "<file>").slice(0, 110));
        const status = sc.status();
        const row = `${mode} | ${file} | read ${when} (${injected} refused) | ${opened >= 0 ? `serves after ${opened} ms` : "NOT SERVED in 16 s"} | status ${status.json?.state}/${status.json?.reason} | ${[...new Set(log)].join(" ;; ") || "no line of a failed open"}`;
        rows.push(row); say(row);
      }
    }
  }
  const closed = rows.filter((r) => r.includes("NOT SERVED")).length;
  return { pair: "one failed read inside a start, behind a stop and behind a kill, by the read's place", gap: `${closed} of ${rows.length} starts left the store closed`, twice: "-", back: "-", verdict: "SEE ROWS" };
});
await run();
