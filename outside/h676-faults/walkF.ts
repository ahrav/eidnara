// Family F: the operator's erase and delete around a killed daemon, and a write sent again behind them.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";

const grep = (sc: Scene, m: string) => spawnSync("grep", ["-rlaF", m, `${sc.root}/data`]).stdout.toString().trim().split("\n").filter(Boolean).map((p) => p.replace(sc.root + "/data/", ""));
const eraseArgs = (key: string) => ["workspace", "erase-record", "--workspace", "ws", "--key", key, "--operator", "op"];
const word = (e: { status: number | null; out: string; err: string }) => `exit ${e.status} ${e.out.trim() || "(no line)"}${e.out.trim() ? "" : " | " + e.err.trim().slice(0, 160)}`;
async function untilDone(sc: Scene, args: string[], tries = 30) {
  let e = sc.host(args), n = 1;
  while (e.status !== 0 && n < tries) { await sleep(700); e = sc.host(args); n++; }
  return { e, n };
}
function hostAsync(sc: Scene, args: string[]): Promise<{ status: number | null; out: string; err: string }> {
  return new Promise((res) => {
    const c = spawn(BIN, args, { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
    let out = "", err = "";
    c.stdout!.on("data", (d) => (out += d)); c.stderr!.on("data", (d) => (err += d));
    c.on("exit", (code) => res({ status: code, out, err }));
  });
}

walk("F1-erase-done-then-kill-then-the-put-sent-again", async (sc) => {
  sc.start();
  const text = "the zephyrquill marker lives in harbor nine";
  const g = await bound(sc, "A", "ws");
  const w = await g.write("W1", put(text));
  await g.close();
  const { e, n } = await untilDone(sc, eraseArgs(w.key));
  const g1 = grep(sc, "zephyrquill");
  say(`put W1 -> ${short(w)}; erase-record run ${n} time(s) -> ${word(e)}; files under the data root that hold the word: ${g1.length} ${g1.join(",")}`);
  await sc.killAndWait();
  sc.start();
  const h = await bound(sc, "B", "ws", { session: "s-2" });
  let a = await h.write("W1", put(text));
  for (let i = 0; i < 8 && a.outcome === "unavailable"; i++) { await sleep(300); a = await h.write("W1", put(text)); }
  const f = await h.find("zephyrquill"), r = await h.read(w.key, 1);
  const ret = await h.write("W2", { retire: { key: w.key, revision: 1 } });
  await h.close();
  const g2 = grep(sc, "zephyrquill");
  say(`daemon killed and started; the put sent again -> ${short(a)}; Find ${short(f)}; Read ${short(r)}; a retire of the pair -> ${short(ret)}; files that hold the word: ${g2.length} ${g2.join(",")}`);
  const ok = e.status === 0 && a.refusal === "write_id_reused" && (f.results ?? []).length === 0 && r.outcome === "missing" && g1.length === 0 && g2.length === 0;
  return { pair: "erase (done) -> daemon killed -> the erased put sent again", gap: `resend: ${short(a)}`, twice: "-", back: `Find ${(f.results ?? []).length}, Read ${short(r)}, files ${g2.length}`, verdict: ok ? "HOLDS" : "FAILS" };
});

walk("F2-kill-inside-the-erase", async (sc) => {
  sc.start();
  const seen: string[] = []; let ok = true;
  for (const [i, delay] of [0, 10, 30, 80, 200, 600, 2000, 5200].entries()) {
    const M = `yarrowmund${i}`, text = `the ${M} marker lives in harbor ${i}`;
    const g = await bound(sc, "A", "ws");
    const w = await g.write(`W${i}`, put(text));
    await g.close();
    const p = hostAsync(sc, eraseArgs(w.key));
    await sleep(delay);
    await sc.killAndWait();
    const e = await p;
    const gk = grep(sc, M);
    sc.start();
    const h = await bound(sc, "B", "ws", { session: "s-2" });
    let r = await h.read(w.key, 1);
    for (let j = 0; j < 10 && r.outcome === "unavailable"; j++) { await sleep(300); r = await h.read(w.key, 1); }
    const f = await h.find(M);
    await h.close();
    const applied = r.outcome === "missing";
    const printedApplied = /"state"/.test(e.out);
    const saidNothingWritten = /nothing was written/.test(e.err) && !printedApplied;
    const { e: e2, n } = await untilDone(sc, eraseArgs(w.key));
    const gd = grep(sc, M);
    const h2 = await bound(sc, "C", "ws", { session: "s-3" });
    const a = await h2.write(`W${i}`, put(text));
    const f2 = await h2.find(M);
    await h2.close();
    let bad = "";
    if (printedApplied && !applied) bad = "PRINTED APPLIED BUT READ GIVES THE TEXT";
    if (saidNothingWritten && applied) bad = "SAID NOTHING WAS WRITTEN BUT THE ERASE STANDS";
    if (e2.status !== 0) bad += " NO DONE";
    if (gd.length) bad += ` FILES STILL HOLD THE WORD BEHIND DONE: ${gd.join(",")}`;
    if (a.refusal !== "write_id_reused" || (f2.results ?? []).length) bad += ` RESEND ${short(a)} Find ${(f2.results ?? []).length}`;
    if (bad) ok = false;
    const line = `cut ${delay} ms: erase said [${word(e)}]; files with the word while the daemon was dead: ${gk.length}; after the start Read ${short(r)}, Find ${(f.results ?? []).length}; erase again x${n} -> ${word(e2)}; files ${gd.length}; the put sent again -> ${short(a)}${bad ? " <<< " + bad : ""}`;
    seen.push(line); say(line);
  }
  return { pair: "erase -> daemon killed inside it -> start -> erase again", gap: "see steps", twice: "-", back: ok ? "no erased text read, found or left in a file behind done" : "see steps", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("F3-delete-memory-then-kill-then-late-writes", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const w = await g.write("W1", put("the hesperwyn marker lives in harbor one"));
  const rf = await g.write("R1", { refer: { key: "docs/plan-7", revision: 4, order: 3, fields: ["the tollivane plan", "team north"] } }, "host_references");
  await g.close();
  const del = ["workspace", "delete-memory", "--workspace", "ws", "--operator", "op"];
  const p = hostAsync(sc, del);
  await sleep(40);
  await sc.killAndWait();
  const e0 = await p;
  sc.start();
  const { e, n } = await untilDone(sc, del);
  say(`put -> ${short(w)}; refer order 3 -> ${short(rf)}; delete-memory cut by a SIGKILL of the daemon 40 ms in -> ${word(e0)}; started; delete-memory x${n} -> ${word(e)}`);
  await sc.killAndWait(); sc.start();
  const h = await bound(sc, "B", "ws", { session: "s-2" });
  let a = await h.write("W1", put("the hesperwyn marker lives in harbor one"));
  for (let j = 0; j < 10 && a.outcome === "unavailable"; j++) { await sleep(300); a = await h.write("W1", put("the hesperwyn marker lives in harbor one")); }
  const b = await h.write("R1", { refer: { key: "docs/plan-7", revision: 4, order: 3, fields: ["the tollivane plan", "team north"] } }, "host_references");
  const b2 = await h.write("R0", { refer: { key: "docs/plan-7", revision: 3, order: 2, fields: ["the tollivane plan, older", "team north"] } }, "host_references");
  const f = await h.find("hesperwyn"), fr = await h.find("tollivane", ["host_references"]);
  await h.close();
  const gm = grep(sc, "hesperwyn"), gr = grep(sc, "tollivane");
  say(`killed and started; the put sent again -> ${short(a)}; the refer sent again at its order 3 -> ${short(b)}; an older refer at order 2 -> ${short(b2)}; Find memory ${short(f)}; Find references ${short(fr)}; files with the memory's word ${gm.length}, with the reference's ${gr.length} ${gr.join(",")}`);
  const ok = e.status === 0 && a.refusal === "write_id_reused" && (f.results ?? []).length === 0 && (fr.results ?? []).length === 0 && b.outcome !== "written" && b2.outcome !== "written";
  return { pair: "delete-memory -> daemon killed inside it -> late put and late refer", gap: `put again: ${short(a)}; refer again: ${short(b)}; older refer: ${short(b2)}`, twice: "-", back: `Find memory ${(f.results ?? []).length}, references ${(fr.results ?? []).length}`, verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
