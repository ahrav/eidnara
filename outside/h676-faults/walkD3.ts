// D3: the contract's sentence on a first store that did not open, behind a kill and a start with no room for the copy:
// "an operator sees it, once the daemon no longer tries, as the failing check readiness.storage of the host's status
// command, whose reason is storage_unavailable, and as a line of the daemon's log that holds the words store open failed".
import { Scene, Gateway, content, short, sleep, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";

walk("D3-status-once-the-daemon-no-longer-tries", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  let kept = await g.write("Wk", put("the lantern rests under the third stair"));
  for (let i = 0; i < 40 && kept.outcome === "unavailable"; i++) { await sleep(150); kept = await g.write("Wk", put("the lantern rests under the third stair")); }
  g.kill();
  await sc.killAndWait();
  const trace = `${sc.root}/strace.txt`;
  const st = spawn("strace", ["-I", "2", "-f", "-o", trace, "-e", "trace=copy_file_range", "-e", "inject=copy_file_range:error=ENOSPC", BIN, "start", "--payload-dir", `${sc.root}/payload`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
  let out = "";
  st.stdout!.on("data", (d) => (out += d));
  for (let i = 0; i < 300 && !out.includes("\n"); i++) await sleep(250);
  const early = sc.status();
  await sleep(66000);
  const late = sc.status();
  const h = new Gateway(sc, "B");
  const b = await h.bind("ws");
  const f = await h.find("lantern"), r = await h.read(kept.key, 1), f0 = await h.find("the");
  const log = sc.log().split("\n").filter((l) => /open failed|expired/i.test(l)).slice(-2).join(" / ").slice(0, 600);
  const fail = (s: any) => JSON.stringify((s.json?.checks ?? []).filter((c: any) => c.status !== "pass"));
  say(`put -> ${short(kept)}; daemon killed; start with each copy refused; status at once: ok ${early.json?.ok} ${early.json?.state}/${early.json?.reason} ${fail(early)}; 66 s later: ok ${late.json?.ok} ${late.json?.state}/${late.json?.reason} ${fail(late)} exit ${late.status}; Bind -> ${short(b)}; Find -> ${short(f)}; Read -> ${short(r)}; log: ${log}`);
  st.kill("SIGINT");
  await sleep(500);
  const rs = sc.host(["restart", "--payload-dir", `${sc.root}/payload`]);
  const k = await bound(sc, "C", "ws");
  let f2 = await k.find("lantern");
  for (let i = 0; i < 20 && f2.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(300); f2 = await k.find("lantern"); }
  await h.close(); await k.close();
  say(`room again and restart -> ${rs.json?.state}/${rs.json?.reason}; Find -> ${short(f2)}`);
  const check = (late.json?.checks ?? []).find((c: any) => c.id === "readiness.storage");
  const ok = check?.status === "fail" && check?.reason === "storage_unavailable" && /store open failed/.test(log) && f.sources?.[0]?.outcome === "unavailable" && r.outcome === "unavailable" && (f2.results ?? []).length === 1;
  return { pair: "daemon killed -> start with no room for the copy -> the 60 s of trying pass -> status, Find, Read -> room and restart", gap: `status ${late.json?.state}/${late.json?.reason} ${fail(late)}; Find ${short(f)}; Read ${short(r)}`, twice: "-", back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
