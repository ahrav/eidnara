// Family T: the words and the times of an old gateway's answers while its daemon is held, dead, or another process.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";

async function timed(p: Promise<any>) { const t = Date.now(); const a = await p; return { a, ms: Date.now() - t }; }

walk("T1-requests-at-a-held-daemon-are-answered-at-their-deadlines", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const w = await g.write("W1", put("the ulmerhaven marker stands in bay six"));
  sc.signal("STOP");
  const f = await timed(g.find("ulmerhaven", ["memory"], 1000));
  const r = await timed(g.read(w.key, 1, "memory", 1000));
  const x = await timed(g.write("W2", { retire: { key: w.key, revision: 1 } }, "memory", 1000));
  // five lines at once
  const t0 = Date.now();
  for (let i = 0; i < 5; i++) g.send({ read: { request_id: `p${i}`, handle: g.handle, source: "memory", key: w.key, revision: 1, deadline_ms: 1000 } });
  const burst: string[] = [];
  for (let i = 0; i < 5; i++) { const a = await g.next(15000); burst.push(`${short(a)}@${Date.now() - t0}ms`); }
  say(`daemon held: Find(1000 ms) -> ${short(f.a)} in ${f.ms} ms; Read -> ${short(r.a)} in ${r.ms} ms; retire -> ${short(x.a)} in ${x.ms} ms; five Reads sent at once -> ${burst.join(", ")}`);
  sc.signal("CONT");
  await sleep(300);
  const r2 = await timed(g.read(w.key, 1));
  const x2 = await timed(g.write("W2", { retire: { key: w.key, revision: 1 } }));
  const r3 = await g.read(w.key, 1);
  say(`daemon goes on: Read -> ${short(r2.a)} in ${r2.ms} ms; the retire again -> ${short(x2.a)}; Read -> ${short(r3)}; gateway exit ${await g.close()}`);
  const ok = f.a.sources?.[0]?.outcome === "unavailable" && r.a.outcome === "unavailable" && x.a.outcome === "unavailable" && f.ms < 1400 && r.ms < 1400 && x.ms < 1400 && r2.a.outcome === "content" && x2.a.outcome === "written" && r3.outcome === "missing";
  return { pair: "timeout (held daemon) -> more requests while it is held -> it goes on", gap: `Find ${short(f.a)} ${f.ms} ms, Read ${short(r.a)} ${r.ms} ms, retire ${short(x.a)} ${x.ms} ms`, twice: "-", back: `retired once the daemon goes on: Read ${short(r3)}`, verdict: ok ? "HOLDS" : "FAILS" };
});

walk("T2-an-old-gateway-at-a-dead-and-at-a-new-daemon", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const w = await g.write("W1", put("the ulmerhaven marker stands in bay six"));
  await sc.killAndWait();
  const f = await timed(g.find("ulmerhaven", ["memory"], 1000));
  const r = await timed(g.read(w.key, 1, "memory", 1000));
  const code1 = await Promise.race([g.exit, sleep(1500).then(() => "still running")]);
  say(`daemon killed: the old gateway's Find -> ${short(f.a)} in ${f.ms} ms; Read -> ${short(r.a)} in ${r.ms} ms; gateway: ${code1}; its log's last lines: ${g.errLines.slice(-2).join(" / ").slice(0, 300)}`);
  await g.close();
  // a second old gateway, which sends nothing until a new daemon stands, with memory turned off meanwhile
  sc.start();
  const h = await bound(sc, "B", "ws");
  await sc.killAndWait();
  sc.userConfig({ memory: { enabled: false } });
  sc.start();
  const fresh = await standing(sc, "ws", "ulmerhaven");
  const f2 = await timed(h.find("ulmerhaven", ["memory"], 1000));
  const r2 = await timed(h.read(w.key, 1, "memory", 1000));
  const x2 = await timed(h.write("W2", { retire: { key: w.key, revision: 1 } }, "memory", 1000));
  const code2 = await Promise.race([h.exit, sleep(1500).then(() => "still running")]);
  say(`a gateway bound before a kill, memory then turned off, a new daemon started: a new binding's Find names ${fresh.count}; the old gateway's Find -> ${short(f2.a)} in ${f2.ms} ms; Read -> ${short(r2.a)}; retire -> ${short(x2.a)}; gateway: ${code2}; log: ${h.errLines.slice(-2).join(" / ").slice(0, 300)}`);
  await h.close();
  sc.userConfig(null);
  const served = (f2.a.results ?? []).length > 0 || r2.a.outcome === "content" || x2.a.outcome === "written";
  const ok = !served && f.a.sources?.[0]?.outcome === "unavailable" && fresh.count === 0;
  return { pair: "daemon killed -> memory turned off -> new daemon -> the gateway bound before the kill asks", gap: `dead daemon: Find ${short(f.a)}, Read ${short(r.a)}; new daemon: Find ${short(f2.a)}, Read ${short(r2.a)}, retire ${short(x2.a)}`, twice: "-", back: served ? "THE OLD GATEWAY WAS SERVED BY THE NEW DAEMON" : "the old gateway is served nothing by the new daemon", verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
