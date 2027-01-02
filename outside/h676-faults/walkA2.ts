// Family A, second part: a record that STANDS, asked for from the first moment of a start that mends a kill,
// with and without a file-size limit on the daemon (a volume that takes no growth).
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";

async function firstAnswers(sc: Scene, ws: string, marker: string, key: string, ms: number, limitKb?: number) {
  const seen = new Map<string, number>();
  let wrong = 0, first = "";
  const started = startAsync(sc, { limitKb });
  let done = false, endAt = Infinity;
  started.then(() => { done = true; endAt = Date.now() + ms; });
  const one = async (n: number) => {
    const g = new Gateway(sc, `f${n}`);
    const b = await g.bind(ws, { session: `s-f${n}` });
    let word = short(b);
    if (g.handle) {
      const f = await g.find(marker);
      const r = await g.read(key, 1);
      word = `bound; Find ${short(f)}; Read ${short(r)}`;
      const findSilent = f.sources?.[0]?.outcome === "complete" && (f.results ?? []).length === 0;
      if (findSilent || r.outcome === "missing" || r.outcome === "changed") { wrong++; if (!first) first = word; }
    }
    seen.set(word, (seen.get(word) ?? 0) + 1);
    await g.close();
  };
  let n = 0;
  const hardEnd = Date.now() + 75000;
  while (Date.now() < endAt && Date.now() < hardEnd) {
    await Promise.all([one(n++), one(n++), one(n++)]);
    if (!done) await sleep(5);
  }
  const rec = await Promise.race([started, sleep(1000).then(() => ({ state: "?", reason: "start still running" }))]);
  return { seen, wrong, first, start: `${rec.state}/${rec.reason}` };
}
const table = (m: Map<string, number>) => [...m.entries()].map(([k, v]) => `${v}x ${k}`).join(" || ");

for (const limit of [undefined, 0, 4, 16, 40, 128, 600, 800, 1024]) {
  const id = limit === undefined ? "A5" : `A6k${limit}`;
  walk(`${id}-a-standing-record-first-answers-behind-a-start${limit === undefined ? "" : "-under-a-file-size-limit"}`, async (sc) => {
    sc.start();
    const g = await bound(sc, "A", "ws");
    const w = await g.write("W1", put("the nirevault marker stands in bay two"));
    // forty more commits, so that the store's log is not empty when the daemon is killed
    for (let i = 0; i < 40; i++) await g.write(`F${i}`, put(`filler line ${i} of the harbor log ${"x".repeat(200)}`));
    await g.close();
    say(`put -> ${short(w)}, and forty other puts`);
    let wrong = 0; const all = new Map<string, number>(); let example = ""; const starts: string[] = [];
    for (let i = 0; i < 3; i++) {
      await sc.killAndWait();
      const fa = await firstAnswers(sc, "ws", "nirevault", w.key, 1500, limit);
      wrong += fa.wrong; if (fa.first && !example) example = fa.first; starts.push(fa.start);
      for (const [k, v] of fa.seen) all.set(k, (all.get(k) ?? 0) + v);
    }
    say(`daemon killed and started 3 times${limit === undefined ? "" : ` under ulimit -f ${limit}`} (starts: ${starts.join(", ")}): ${table(all)}`);
    // mend: the limit is lifted
    await sc.killAndWait();
    const st = sc.start();
    const h = await bound(sc, "B", "ws");
    let f = await h.find("nirevault");
    for (let j = 0; j < 20 && f.sources?.[0]?.outcome !== "complete"; j++) { await sleep(300); f = await h.find("nirevault"); }
    const r = await h.read(w.key, 1);
    const again = await h.write("W1", put("the nirevault marker stands in bay two"));
    const s = await standing(sc, "ws", "nirevault");
    await h.close();
    say(`limit lifted, started (${st.json?.state}/${st.json?.reason}): Find ${short(f)}; Read ${short(r)}; the put sent again -> ${short(again)}; a Find names ${s.count}`);
    const ok = wrong === 0 && (f.results ?? []).length === 1 && r.outcome === "content" && s.count === 1 && again.key === w.key;
    return { pair: `daemon killed -> ${limit === undefined ? "start" : `start under a file-size limit of ${limit} KB`} -> the first answers for a record that stands`, gap: table(all).slice(0, 400), twice: `${s.count} record(s)`, back: `${wrong} answer(s) said complete-with-nothing, missing or changed${example ? ": " + example : ""}`, verdict: ok ? "HOLDS" : "FAILS" };
  });
}
await run();
