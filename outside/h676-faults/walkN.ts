// Family N: a start behind a kill under a low limit on open files (a descriptor shortage while the first fault is mended).
import { Scene, Gateway, content, short, sleep, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn } from "node:child_process";

function startUnder(sc: Scene, n: number): Promise<any> {
  return new Promise((res) => {
    const q = (s: string) => `'${s.replace(/'/g, `'\\''`)}'`;
    const child = spawn("bash", ["-c", `ulimit -n ${n}; exec ${q(BIN)} start --payload-dir ${q(sc.root + "/payload")}`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
    let out = "", err = "";
    child.stdout!.on("data", (d) => (out += d)); child.stderr!.on("data", (d) => (err += d));
    child.on("exit", () => { try { res(JSON.parse(out.trim().split("\n").pop() ?? "")); } catch { res({ state: "?", reason: (out + err).slice(0, 200) }); } });
  });
}
for (const n of [24, 40, 64, 100]) {
  walk(`N${n}-start-behind-a-kill-under-a-limit-of-${n}-open-files`, async (sc) => {
    sc.start();
    const g = await bound(sc, "A", "ws");
    let w = await g.write("W1", put("the nirevault marker stands in bay two"));
    for (let i = 0; i < 40 && w.outcome === "unavailable"; i++) { await sleep(150); w = await g.write("W1", put("the nirevault marker stands in bay two")); }
    const r0 = await g.write("W2", put("the corvanth marker is retired"));
    const r1 = await g.write("W3", { retire: { key: r0.key, revision: 1 } });
    g.kill();
    await sc.killAndWait();
    const rec = await Promise.race([startUnder(sc, n), sleep(75000).then(() => ({ state: "?", reason: "start still running after 75 s" }))]);
    const seen = new Map<string, number>(); let wrong = 0;
    for (let i = 0; i < 12; i++) {
      const h = new Gateway(sc, `f${i}`);
      const b = await h.bind("ws", { session: `s-${i}` });
      let word = short(b);
      if (h.handle) {
        const f = await h.find("nirevault"), r = await h.read(w.key, 1), fr = await h.find("corvanth"), rr = await h.read(r0.key, 1);
        const x = await h.write("W1", put("the nirevault marker stands in bay two"));
        word = `bound; Find ${short(f)}; Read ${short(r)}; the put again ${short(x)}; retired: Find ${short(fr)}, Read ${short(rr)}`;
        const silent = (f.sources?.[0]?.outcome === "complete" && (f.results ?? []).length !== 1) || r.outcome === "missing" || (fr.results ?? []).length > 0 || rr.outcome === "content" || (x.outcome === "written" && x.key !== w.key);
        if (silent) wrong++;
      }
      seen.set(word, (seen.get(word) ?? 0) + 1);
      await h.close();
      await sleep(400);
    }
    const st = sc.status();
    say(`put -> ${short(w)}; a second put retired -> ${short(r1)}; daemon killed; start under ulimit -n ${n} -> ${rec.state}/${rec.reason}; status ${st.json?.state}/${st.json?.reason}; twelve gateways over 5 s: ${[...seen.entries()].map(([k, v]) => `${v}x ${k}`).join(" || ")}`);
    await sc.killAndWait(); sc.stop();
    const st2 = sc.start();
    const s = await standing(sc, "ws", "nirevault"), s2 = await standing(sc, "ws", "corvanth");
    say(`limit lifted: start -> ${st2.json?.state}/${st2.json?.reason}; Finds name ${s.count} and the retired one ${s2.count}`);
    const ok = wrong === 0 && s.count === 1 && s2.count === 0;
    return { pair: `daemon killed -> start under a limit of ${n} open files -> limit lifted`, gap: [...seen.entries()].map(([k, v]) => `${v}x ${k}`).join(" || ").slice(0, 500), twice: `${s.count} record(s)`, back: `${wrong} wrong answer(s) under the limit; retired named ${s2.count} behind it`, verdict: ok ? "HOLDS" : "FAILS" };
  });
}
await run();
