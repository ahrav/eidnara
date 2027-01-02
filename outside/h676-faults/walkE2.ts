// Family E: the mismatched version. A root that the tip's daemon filled and took things out of is given to the pinned
// build of release 1 (its daemon and its gateway, version 1 of the contract), and then back to the tip.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { readFileSync } from "node:fs";

const SCR = process.env.H676_SCRATCH!;
const PIN = `${SCR}/contract/build/payload/bin/eidnara-host`;
const PINARGS = ["--payload-dir", `${SCR}/contract/build`, "--payload-manifest-digest", readFileSync(`${SCR}/contract/digest.txt`, "utf8").trim()];
async function untilDone(sc: Scene, args: string[], tries = 40) {
  let e = sc.host(args), n = 1;
  while (e.status !== 0 && n < tries) { await sleep(700); e = sc.host(args); n++; }
  return { e, n };
}
async function settled(g: Gateway, id: string, form: object, source = "memory") {
  let a = await g.write(id, form, source);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form, source); }
  return a;
}

walk("E2-deletions-of-the-tip-then-a-kill-read-by-the-pinned-build", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const kept = await settled(g, "Wk", put("the lantern rests under the third stair"));
  const ret = await settled(g, "Wr", put("the anchor hangs behind the green door"));
  const era = await settled(g, "We", put("the zephyrquill ledger closes at noon"));
  const cor = await settled(g, "Wc", put("the quenbarrow chart shows nine shoals"));
  const r1 = await settled(g, "Wr2", { retire: { key: ret.key, revision: 1 } });
  const c1 = await settled(g, "Wc2", { correct: { key: cor.key, revision: 1, content: content("the quenbarrow chart shows eleven reefs") } });
  await g.close();
  const e1 = await untilDone(sc, ["workspace", "erase-record", "--workspace", "ws", "--key", era.key, "--operator", "op"]);
  const g2 = await bound(sc, "B", "ws-del");
  const del = await settled(g2, "Wd", put("the hesperwyn valve opens to the left"));
  await g2.close();
  const d1 = await untilDone(sc, ["workspace", "delete-memory", "--workspace", "ws-del", "--operator", "op"]);
  const g3 = await bound(sc, "C", "ws-arch");
  const arc = await settled(g3, "Wa", put("the ombrelgate crane is rated for nine tons"));
  await g3.close();
  const a1 = sc.host(["workspace", "archive", "--workspace", "ws-arch", "--operator", "op"]);
  say(`tip: put kept ${short(kept)}, retired ${short(ret)} -> ${short(r1)}, erased ${short(era)} -> erase exit ${e1.e.status} ${e1.e.out.trim()}, corrected ${short(cor)} -> ${short(c1)}, deleted workspace's ${short(del)} -> delete exit ${d1.e.status} ${d1.e.out.trim()}, archived workspace's ${short(arc)} -> ${a1.out.trim()}`);
  const stop = { json: { reason: `killed (pid ${await sc.killAndWait()})` } };
  // the pinned build over the same root
  const st = sc.host(["start", ...PINARGS], { bin: PIN });
  say(`tip stop -> ${stop.json?.reason}; pinned build start -> ${st.json?.state}/${st.json?.reason} ${st.err.trim().slice(0, 200)}`);
  const rows: string[] = []; let back = 0, lost = 0;
  const ask = async (ws: string, word: string, key: string, expect: "served" | "absent" | "documented") => {
    const p = new Gateway(sc, "pin", { bin: PIN });
    const b = await p.bind(ws, { versions: [1], sources: ["memory"], operations: ["find", "read"] });
    if (!p.handle) { rows.push(`${ws}/${word}: bind ${short(b)}`); await p.close(); return; }
    let f = await p.find(word);
    for (let i = 0; i < 20 && f.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(300); f = await p.find(word); }
    const r = await p.read(key, 1);
    await p.close();
    const n = (f.results ?? []).length;
    rows.push(`${ws}/${word} (${expect}): Find ${short(f)}; Read rev 1 ${short(r)}${r.content ? " «" + r.content.summary + "»" : ""}`);
    if (expect === "absent" && (n > 0 || r.outcome === "content")) back++;
    if (expect === "served" && !(n === 1 && r.outcome === "content")) lost++;
  };
  await ask("ws", "lantern", kept.key, "served");
  await ask("ws", "anchor", ret.key, "absent");
  await ask("ws", "zephyrquill", era.key, "absent");
  await ask("ws", "shoals", cor.key, "absent");
  await ask("ws", "reefs", cor.key, "documented");
  await ask("ws-del", "hesperwyn", del.key, "absent");
  await ask("ws-arch", "ombrelgate", arc.key, "documented");
  for (const r of rows) say(`pinned build: ${r}`);
  const pstop = { json: { reason: `killed (pid ${await sc.killAndWait()})` } };
  const st2 = sc.start();
  const t = await bound(sc, "T", "ws");
  let fk = await t.find("lantern");
  for (let i = 0; i < 20 && fk.sources?.[0]?.outcome === "unavailable"; i++) { await sleep(300); fk = await t.find("lantern"); }
  const fr = await t.find("anchor"), fe = await t.find("zephyrquill");
  const again = await settled(t, "We", put("the zephyrquill ledger closes at noon"));
  await t.close();
  say(`pinned stop -> ${pstop.json?.reason}; tip start -> ${st2.json?.state}/${st2.json?.reason}; tip: Find kept ${short(fk)}, retired ${short(fr)}, erased ${short(fe)}; the erased put sent again -> ${short(again)}`);
  const ok = back === 0 && lost === 0 && (fk.results ?? []).length === 1 && (fr.results ?? []).length === 0 && (fe.results ?? []).length === 0 && again.refusal === "write_id_reused";
  return { pair: "source deletion by the tip -> tip daemon killed -> the root served by the pinned build of release 1 -> pinned daemon killed -> back to the tip", gap: rows.join(" | ").slice(0, 900), twice: "-", back: `${back} deleted text(s) served by the pinned build, ${lost} kept one(s) not served`, verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
