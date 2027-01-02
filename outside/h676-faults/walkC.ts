// Family C: the integration turned off and on around a deletion, with a killed daemon between (O4.5's last clause).
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";

async function settled(g: Gateway, id: string, form: object, source = "memory") {
  let a = await g.write(id, form, source);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form, source); }
  return a;
}
async function untilDone(sc: Scene, args: string[], tries = 40) {
  let e = sc.host(args), n = 1;
  while (e.status !== 0 && n < tries) { await sleep(700); e = sc.host(args); n++; }
  return { e, n };
}
const OFF = { memory: { enabled: false } };

walk("C1-retire-denied-while-off-then-kill-then-on", async (sc) => {
  sc.start();
  const a = await bound(sc, "A", "ws");
  const w = await settled(a, "W1", put("the falconridge key hangs in locker seven"));
  const rf = await settled(a, "R1", { refer: { key: "docs/plan-7", revision: 4, order: 1, fields: ["the tollivane plan"] } }, "host_references");
  await a.close();
  sc.userConfig(OFF);
  const b = await bound(sc, "B", "ws", { session: "s-2" });
  const f1 = await b.find("falconridge"), r1 = await b.read(w.key, 1);
  const x1 = await b.write("W2", { retire: { key: w.key, revision: 1 } });
  const y1 = await b.write("R2", { retire: { key: "docs/plan-7", revision: 4, order: 1 } }, "host_references");
  await b.close();
  say(`on: put -> ${short(w)}, refer -> ${short(rf)}; memory off; a new binding: Find ${short(f1)}, Read ${short(r1)}, retire of the memory -> ${short(x1)}, retire of the reference -> ${short(y1)}`);
  await sc.killAndWait(); sc.start();
  const c = await bound(sc, "C", "ws", { session: "s-3" });
  const x2 = await settled(c, "W2", { retire: { key: w.key, revision: 1 } });
  await c.close();
  sc.userConfig(null);
  const d = await bound(sc, "D", "ws", { session: "s-4" });
  let f3 = await d.find("falconridge");
  for (let i = 0; i < 20 && f3.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(300); f3 = await d.find("falconridge"); }
  const g3 = await d.find("tollivane", ["host_references"]);
  const r3 = await d.read(w.key, 1);
  say(`daemon killed and started, still off: the retire again -> ${short(x2)}; memory on; a new binding: Find memory ${short(f3)}, Read ${short(r3)}, Find references ${short(g3)}`);
  const x4 = await settled(d, "W2", { retire: { key: w.key, revision: 1 } });
  const y4 = await settled(d, "R2", { retire: { key: "docs/plan-7", revision: 4, order: 1 } }, "host_references");
  const f4 = await d.find("falconridge"), g4 = await d.find("tollivane", ["host_references"]);
  await d.close();
  await sc.killAndWait(); sc.start();
  const s5 = await standing(sc, "ws", "falconridge"), t5 = await standing(sc, "ws", "tollivane", { source: "host_references" });
  say(`the owed retires sent again on that binding: memory -> ${short(x4)}, reference -> ${short(y4)}; Find memory ${short(f4)}, references ${short(g4)}; daemon killed and started: Finds name ${s5.count} and ${t5.count}`);
  const asDocumented = x1.outcome === "denied" && y1.outcome === "denied" && x2.outcome === "denied" && (f1.results ?? []).length === 0 && x4.outcome === "written" && y4.outcome === "written" && s5.count === 0 && t5.count === 0;
  return { pair: "memory off -> source deletion (retire: denied) -> daemon killed -> on again -> the owed retire", gap: `while off: retire ${short(x1)} / ${short(y1)}, again ${short(x2)}`, twice: "-", back: `once on again and until the owed retire is sent: a Find names the memory ${(f3.results ?? []).length} time(s) and the reference ${(g3.results ?? []).length}; behind the retire: ${s5.count} and ${t5.count}`, verdict: asDocumented ? "HOLDS (as the contract words it: the text is served again until the host's owed retire lands)" : "FAILS" };
});

walk("C2-operator-erase-while-off-then-kill-then-on", async (sc) => {
  sc.start();
  const a = await bound(sc, "A", "ws");
  const w = await settled(a, "W1", put("the falconridge key hangs in locker seven"));
  await a.close();
  sc.userConfig(OFF);
  await sleep(300);
  const er = await untilDone(sc, ["workspace", "erase-record", "--workspace", "ws", "--key", w.key, "--operator", "op"]);
  await sc.killAndWait(); sc.start();
  sc.userConfig(null);
  const d = await bound(sc, "D", "ws", { session: "s-4" });
  let f = await d.find("falconridge");
  for (let i = 0; i < 20 && f.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(300); f = await d.find("falconridge"); }
  const r = await d.read(w.key, 1);
  const again = await settled(d, "W1", put("the falconridge key hangs in locker seven"));
  await d.close();
  say(`put -> ${short(w)}; memory off; erase-record x${er.n} -> exit ${er.e.status} ${er.e.out.trim()}; daemon killed and started; memory on; Find ${short(f)}, Read ${short(r)}, the put sent again -> ${short(again)}`);
  const ok = er.e.status === 0 && (f.results ?? []).length === 0 && r.outcome === "missing" && again.refusal === "write_id_reused";
  return { pair: "memory off -> operator's erase (done) -> daemon killed -> on again -> the erased put sent again", gap: `put again: ${short(again)}`, twice: "-", back: `Find ${(f.results ?? []).length}, Read ${short(r)}`, verdict: ok ? "HOLDS" : "FAILS" };
});

walk("C3-retire-unanswered-then-off-then-kill-then-on", async (sc) => {
  sc.start();
  const a = await bound(sc, "A", "ws");
  const w = await settled(a, "W1", put("the falconridge key hangs in locker seven"));
  sc.signal("STOP");
  const x0 = await a.write("W2", { retire: { key: w.key, revision: 1 } }, "memory", 1000);
  await sc.killAndWait();
  await a.close();
  sc.userConfig(OFF);
  sc.start();
  const b = await bound(sc, "B", "ws", { session: "s-2" });
  const x1 = await settled(b, "W2", { retire: { key: w.key, revision: 1 } });
  await b.close();
  sc.userConfig(null);
  const d = await bound(sc, "D", "ws", { session: "s-4" });
  let f = await d.find("falconridge");
  for (let i = 0; i < 20 && f.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(300); f = await d.find("falconridge"); }
  const x2 = await settled(d, "W2", { retire: { key: w.key, revision: 1 } });
  const f2 = await d.find("falconridge");
  const x3 = await settled(d, "W2", { retire: { key: w.key, revision: 1 } });
  await d.close();
  say(`put -> ${short(w)}; daemon held: retire(1000 ms) -> ${short(x0)}; daemon killed; memory off; started: the retire again -> ${short(x1)}; memory on: Find ${short(f)}; the retire again -> ${short(x2)}; Find ${short(f2)}; and once more -> ${short(x3)}`);
  const ok = x0.outcome === "unavailable" && x1.outcome === "denied" && x2.outcome === "written" && (f2.results ?? []).length === 0 && x3.outcome === "written";
  return { pair: "timeout on a retire (held daemon) -> daemon killed -> memory off -> on again -> the retire again", gap: `${short(x0)}, then ${short(x1)} while off`, twice: `the retire a third time: ${short(x3)}`, back: `before the resend lands a Find names ${(f.results ?? []).length}; behind it ${(f2.results ?? []).length}`, verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
