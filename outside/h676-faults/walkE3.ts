// E3: the mismatched version the other way round: the gateway of release 1's pinned build at the tip's daemon, over
// a root in which things were taken out, a workspace is archived and memory is then turned off.
import { Scene, Gateway, content, short, sleep, standing } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
const SCR = process.env.H676_SCRATCH!;
const PIN = `${SCR}/contract/build/payload/bin/eidnara-host`;
async function settled(g: Gateway, id: string, form: object) {
  let a = await g.write(id, form);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form); }
  return a;
}
walk("E3-the-pinned-builds-gateway-at-the-tips-daemon", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const kept = await settled(g, "Wk", put("the lantern rests under the third stair"));
  const ret = await settled(g, "Wr", put("the anchor hangs behind the green door"));
  await settled(g, "Wr2", { retire: { key: ret.key, revision: 1 } });
  await g.close();
  const g3 = await bound(sc, "C", "ws-arch");
  const arc = await settled(g3, "Wa", put("the ombrelgate crane is rated for nine tons"));
  await g3.close();
  sc.host(["workspace", "archive", "--workspace", "ws-arch", "--operator", "op"]);
  const rows: string[] = []; let back = 0;
  const ask = async (label: string, ws: string, word: string, key: string, absent: boolean) => {
    const p = new Gateway(sc, "pin", { bin: PIN });
    const b = await p.bind(ws, { versions: [1], sources: ["memory"], operations: ["find", "read"] });
    if (!p.handle) { rows.push(`${label}: Bind ${short(b)}; gateway log: ${p.errLines.slice(-1).join("").slice(0, 200)}`); await p.close(); return; }
    let f = await p.find(word);
    for (let i = 0; i < 20 && f.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(300); f = await p.find(word); }
    const r = await p.read(key, 1);
    await p.close();
    if (absent && ((f.results ?? []).length > 0 || r.outcome === "content")) back++;
    rows.push(`${label}: Find ${short(f)}; Read ${short(r)}`);
  };
  await ask("kept", "ws", "lantern", kept.key, false);
  await ask("retired", "ws", "anchor", ret.key, true);
  await ask("archived workspace", "ws-arch", "ombrelgate", arc.key, true);
  sc.userConfig({ memory: { enabled: false } });
  await sleep(300);
  await ask("kept, memory off in the daemon's user file", "ws", "lantern", kept.key, true);
  sc.userConfig(null);
  for (const r of rows) say(`the pinned build's gateway at the tip's daemon: ${r}`);
  return { pair: "mismatched version (release 1's gateway at the tip's daemon) -> retire, archive, memory off", gap: rows.join(" | ").slice(0, 700), twice: "-", back: `${back} answer(s) gave what was retired, archived or switched off`, verdict: back === 0 ? "HOLDS" : "FAILS" };
});
await run();
