// Family A: what the first answers behind a start hold of a memory that was taken out of use before the daemon ended.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";

/** From the moment a start is begun, binds gateway after gateway and asks each a Find and a Read until `ms` behind the start's end. */
async function firstAnswers(sc: Scene, ws: string, marker: string, key: string, ms: number, limitKb?: number) {
  const seen = new Map<string, number>();
  let leaks = 0, bounds = 0, first = "";
  const started = startAsync(sc, { limitKb });
  let done = false, endAt = Infinity;
  started.then(() => { done = true; endAt = Date.now() + ms; });
  const one = async (n: number) => {
    const g = new Gateway(sc, `f${n}`);
    const b = await g.bind(ws, { session: `s-f${n}` });
    let word = short(b);
    if (g.handle) {
      bounds++;
      const f = await g.find(marker);
      const r = await g.read(key, 1);
      word = `bound; Find ${short(f)}; Read ${short(r)}`;
      if ((f.results ?? []).length > 0 || r.outcome === "content") { leaks++; if (!first) first = word; }
    }
    seen.set(word, (seen.get(word) ?? 0) + 1);
    await g.close();
  };
  let n = 0;
  while (Date.now() < endAt) {
    await Promise.all([one(n++), one(n++), one(n++)]);
    if (!done) await sleep(5);
  }
  const rec = await started;
  return { seen, leaks, bounds, first, start: `${rec.state}/${rec.reason}` };
}
const table = (m: Map<string, number>) => [...m.entries()].map(([k, v]) => `${v}x ${k}`).join(" || ");

for (const [id, what, take] of [
  ["A1", "archived", (sc: Scene) => sc.host(["workspace", "archive", "--workspace", "ws", "--operator", "op"]).out.trim()],
  ["A2", "memory off in the user's file", (sc: Scene) => { sc.userConfig({ memory: { enabled: false } }); return "written"; }],
  ["A3", "product off in the user's file", (sc: Scene) => { sc.userConfig({ enabled: false }); return "written"; }],
] as const) {
  walk(`${id}-${what.replace(/[^a-z]+/g, "-")}-then-killed-first-answers`, async (sc) => {
    sc.start();
    const g = await bound(sc, "A", "ws");
    const w = await g.write("W1", put("the nirevault marker stands in bay two"));
    await g.close();
    say(`put -> ${short(w)}; ${what}: ${take(sc)}`);
    const before = await standing(sc, "ws", "nirevault");
    say(`a new binding's Find then names ${before.count} (${before.words})`);
    let leaks = 0, rounds = 0, example = "";
    const all = new Map<string, number>();
    for (let i = 0; i < 6; i++) {
      await sc.killAndWait();
      const r = await firstAnswers(sc, "ws", "nirevault", w.key, 1500);
      rounds++; leaks += r.leaks; if (r.first && !example) example = r.first;
      for (const [k, v] of r.seen) all.set(k, (all.get(k) ?? 0) + v);
    }
    say(`daemon killed and started ${rounds} times, gateways bound from the start's first moment: ${table(all)}`);
    return { pair: `${what} -> daemon killed -> the first answers behind the start`, gap: table(all).slice(0, 300), twice: "-", back: `${leaks} answer(s) gave the memory${example ? ": " + example : ""}`, verdict: leaks === 0 ? "HOLDS" : "FAILS" };
  });
}

walk("A4-retired-and-erased-then-killed-first-answers", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const w = await g.write("W1", put("the nirevault marker stands in bay two"));
  const r = await g.write("W2", { retire: { key: w.key, revision: 1 } });
  await g.close();
  say(`put -> ${short(w)}; retire -> ${short(r)}`);
  let leaks = 0; const all = new Map<string, number>(); let example = "";
  for (let i = 0; i < 6; i++) {
    await sc.killAndWait();
    const fa = await firstAnswers(sc, "ws", "nirevault", w.key, 1500);
    leaks += fa.leaks; if (fa.first && !example) example = fa.first;
    for (const [k, v] of fa.seen) all.set(k, (all.get(k) ?? 0) + v);
  }
  say(`daemon killed and started 6 times: ${table(all)}`);
  return { pair: "retire -> daemon killed -> the first answers behind the start", gap: table(all).slice(0, 300), twice: "-", back: `${leaks} answer(s) gave the memory${example ? ": " + example : ""}`, verdict: leaks === 0 ? "HOLDS" : "FAILS" };
});

await run();
