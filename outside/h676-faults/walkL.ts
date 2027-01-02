// Family L: lifecycle commands that race behind a kill: two harnesses that both find the daemon gone and both start
// it, a stop that crosses a start, and what runs on the data root afterwards.
import { Scene, Gateway, content, short, sleep, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { readdirSync, readlinkSync } from "node:fs";

async function cmd(sc: Scene, args: string[]) {
  const c = Bun.spawn([BIN, ...args], { env: sc.env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [out, status] = await Promise.all([new Response(c.stdout).text(), c.exited]);
  let json: any = null;
  try { json = JSON.parse(out.trim().split("\n").pop() ?? ""); } catch {}
  return { status, json };
}
/** The processes of this build whose standard error is this data root's log: the daemons of the root. */
function daemons(sc: Scene): number[] {
  const log = `${sc.root}/data/.eidnara-coordination/eidnara.log`;
  const found: number[] = [];
  for (const name of readdirSync("/proc")) {
    if (!/^\d+$/.test(name)) continue;
    try {
      if (readlinkSync(`/proc/${name}/fd/2`) === log && readlinkSync(`/proc/${name}/exe`) === BIN) found.push(Number(name));
    } catch {}
  }
  return found;
}

walk("L1-eight-starts-at-once-behind-a-kill", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  let w = await g.write("W1", put("the nirevault marker stands in bay two"));
  for (let i = 0; i < 40 && w.outcome === "unavailable"; i++) { await sleep(150); w = await g.write("W1", put("the nirevault marker stands in bay two")); }
  await g.close();
  const seen = new Map<string, number>(); let wrong = 0; const rounds = 15;
  for (let round = 0; round < rounds; round++) {
    await sc.killAndWait();
    const answers = await Promise.all(Array.from({ length: 8 }, () => cmd(sc, ["start", "--payload-dir", `${sc.root}/payload`])));
    const words = answers.map((a) => `${a.json?.state}/${a.json?.reason}`).sort().join(",");
    await sleep(300);
    const procs = daemons(sc);
    const s = await (async () => { for (let i = 0; i < 20; i++) { const st = await standing(sc, "ws", "nirevault"); if (st.count === 1) return st; await sleep(300); } return await standing(sc, "ws", "nirevault"); })();
    const key = `${procs.length} daemon(s); starts: ${words}; Find names ${s.count}`;
    seen.set(key, (seen.get(key) ?? 0) + 1);
    if (procs.length !== 1 || s.count !== 1) wrong++;
  }
  say(`${rounds} rounds of a kill and eight starts at once: ${[...seen.entries()].map(([k, v]) => `${v}x [${k}]`).join(" || ")}`);
  return { pair: "daemon killed -> eight starts at once (15 rounds)", gap: "-", twice: `${wrong} round(s) with another count of daemons than one, or without the memory`, back: "-", verdict: wrong === 0 ? "HOLDS" : "FAILS" };
});

walk("L2-a-stop-crosses-the-start-behind-a-kill", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  let w = await g.write("W1", put("the nirevault marker stands in bay two"));
  for (let i = 0; i < 40 && w.outcome === "unavailable"; i++) { await sleep(150); w = await g.write("W1", put("the nirevault marker stands in bay two")); }
  await g.close();
  const seen: string[] = []; let wrong = 0;
  for (const delay of [0, 20, 60, 120, 200, 350, 600, 1000]) {
    await sc.killAndWait();
    const starting = cmd(sc, ["start", "--payload-dir", `${sc.root}/payload`]);
    await sleep(delay);
    const stopped = await cmd(sc, ["stop"]);
    const started = await starting;
    await sleep(400);
    const procs = daemons(sc);
    const status = await cmd(sc, ["status"]);
    const consistent = (status.json?.state === "running") === (procs.length === 1) && procs.length <= 1;
    if (!consistent) wrong++;
    seen.push(`${delay}ms: start ${started.json?.state}/${started.json?.reason}, stop ${stopped.json?.state}/${stopped.json?.reason}; then ${procs.length} daemon(s), status ${status.json?.state}/${status.json?.reason}`);
  }
  say(`a stop sent into the start behind a kill: ${seen.join(" | ")}`);
  await sc.killAndWait();
  const st = sc.start();
  const s = await (async () => { for (let i = 0; i < 20; i++) { const x = await standing(sc, "ws", "nirevault"); if (x.count === 1) return x; await sleep(300); } return await standing(sc, "ws", "nirevault"); })();
  say(`a last start -> ${st.json?.state}/${st.json?.reason}; a Find names ${s.count}`);
  return { pair: "daemon killed -> start -> a stop inside it (8 cuts)", gap: "-", twice: `${wrong} cut(s) in which status and the processes disagree`, back: "-", verdict: wrong === 0 && s.count === 1 ? "HOLDS" : "FAILS" };
});
await run();
