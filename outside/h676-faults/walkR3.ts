// R3: the place of the one failed read of kernel.sqlite that ends the kernel store's open for good, read by read,
// behind a stop and behind a kill.
import { Scene, Gateway, content, short, sleep, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

async function settled(g: Gateway, id: string, form: object) {
  let a = await g.write(id, form);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form); }
  return a;
}
walk("R3-the-reads-of-kernel-sqlite-that-end-its-open-for-good", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  await settled(g, "Wk", put("the lantern rests under the third stair"));
  for (let i = 0; i < 30; i++) await settled(g, `F${i}`, put(`filler line ${i} of the harbor log ${"x".repeat(300)}`));
  await g.close();
  const store = `${sc.root}/data/eidnara/context/kernel/kernel.sqlite`;
  const logPath = `${sc.root}/data/.eidnara-coordination/eidnara.log`;
  const table: Record<string, string[]> = { stop: [], kill: [] };
  for (const mode of ["stop", "kill"] as const) {
    for (let when = 1; when <= 16; when++) {
      if (sc.daemonPid() === null) sc.start();
      const h0 = await bound(sc, "W", "ws", { session: "s-w" });
      await settled(h0, `T-${mode}-${when}`, put(`a line written ahead of the ${mode}`));
      await h0.close();
      if (mode === "stop") sc.stop(); else await sc.killAndWait();
      await sc.killAndWait();
      const logBefore = readFileSync(logPath, "utf8").length;
      const trace = `${sc.root}/strace.txt`;
      const st = spawn("strace", ["-I", "2", "-f", "-o", trace, "-P", store, "-e", "trace=pread64", "-e", `inject=pread64:error=EIO:when=${when}`, BIN, "start", "--payload-dir", `${sc.root}/payload`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
      let out = "";
      st.stdout!.on("data", (d) => (out += d));
      for (let i = 0; i < 300 && !out.includes("\n"); i++) await sleep(250);
      const h = new Gateway(sc, "B");
      let opened = false;
      for (let i = 0; i < 16 && !opened; i++) {
        if (!h.handle) { await h.bind("ws", { session: "s-b" }); if (!h.handle) { await sleep(300); continue; } }
        const f = await h.find("lantern");
        opened = f.sources?.[0]?.outcome === "complete" && (f.results ?? []).length === 1;
        if (!opened) await sleep(400);
      }
      await h.close();
      const injected = spawnSync("grep", ["-c", "INJECTED", trace]).stdout.toString().trim();
      st.kill("SIGINT");
      await sleep(300);
      const log = readFileSync(logPath, "utf8").slice(logBefore);
      const word = /identity could not be established safely/.test(log) ? "ENDED (identity could not be established safely)" : /kernel store open failed/.test(log) ? "ENDED (another line)" : /kernel store open attempt failed/.test(log) ? "tried again and opened" : "opened";
      table[mode].push(`${when}:${opened ? "" : "not served; "}${word} [${injected} refused]`);
    }
    say(`behind a ${mode}, the n-th pread64 of kernel.sqlite in each thread refused once: ${table[mode].join(" | ")}`);
  }
  const ended = (m: string) => table[m].filter((r) => r.includes("ENDED")).map((r) => r.split(":")[0]).join(", ");
  return { pair: "one failed read of kernel.sqlite inside a start, read 1 to 16, behind a stop and behind a kill", gap: `the open ended for good at reads ${ended("stop") || "none"} behind a stop and at reads ${ended("kill") || "none"} behind a kill`, twice: "-", back: "-", verdict: "FAILS (a failed read is answered as a store this build cannot use)" };
});
await run();
