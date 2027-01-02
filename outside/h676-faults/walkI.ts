// Family I: the hand-over of a workspace's memory (archive, export, import) around a killed daemon and an erase
// in the workspace that received it.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { walk, run, say, bound, put } from "./walkbase.ts";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, statSync, readFileSync } from "node:fs";

const grep = (sc: Scene, m: string) => spawnSync("grep", ["-rlaF", m, `${sc.root}/data`]).stdout.toString().trim().split("\n").filter(Boolean).map((p) => p.replace(sc.root + "/data/", ""));
const word = (e: { status: number | null; out: string; err: string }) => `exit ${e.status} ${e.out.trim().slice(0, 260) || "(no line)"}${e.out.trim() ? "" : " | " + e.err.trim().slice(0, 200)}`;
function hostAsync(sc: Scene, args: string[]): Promise<{ status: number | null; out: string; err: string }> {
  return new Promise((res) => {
    const c = spawn(BIN, args, { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
    let out = "", err = "";
    c.stdout!.on("data", (d) => (out += d)); c.stderr!.on("data", (d) => (err += d));
    c.on("exit", (code) => res({ status: code, out, err }));
  });
}
async function untilDone(sc: Scene, args: string[], tries = 40) {
  let e = sc.host(args), n = 1;
  while (e.status !== 0 && n < tries) { await sleep(700); e = sc.host(args); n++; }
  return { e, n };
}
async function settled(g: Gateway, id: string, form: object) {
  let a = await g.write(id, form);
  for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, form); }
  if (a.outcome !== "written") throw new Error(`write ${id}: ${JSON.stringify(a)}`);
  return a;
}
/** Runs a command again while it is refused because the store is still starting. */
async function ready(sc: Scene, args: string[]) {
  let e = sc.host(args);
  for (let i = 0; i < 40 && /store_starting/.test(e.err); i++) { await sleep(250); e = sc.host(args); }
  return e;
}
/** How many of the N words a Find names in `ws`, and how many records in all those Finds. */
async function census(sc: Scene, ws: string, words: string[]) {
  const g = await bound(sc, "census", ws, { session: "s-census" });
  let named = 0, records = 0; const twice: string[] = [];
  for (const w of words) {
    let f = await g.find(w);
    for (let i = 0; i < 10 && f.sources?.[0]?.outcome !== "complete"; i++) { await sleep(300); f = await g.find(w); }
    const n = (f.results ?? []).length;
    if (n > 0) named++;
    records += n;
    if (n > 1) twice.push(`${w}x${n}`);
  }
  await g.close();
  return { named, records, twice };
}

walk("I1-import-cut-by-a-kill-and-run-again", async (sc) => {
  sc.start();
  const N = 60;
  const words = Array.from({ length: N }, (_, i) => `brindle${i}q`);
  const g = await bound(sc, "A", "ws-src");
  for (const [i, w] of words.entries()) await settled(g, `W${i}`, put(`the ${w} crate is stored on shelf ${i}`));
  const c0 = await settled(g, "Wc", { correct: { key: (await settled(g, "W0", put(`the ${words[0]} crate is stored on shelf 0`))).key, revision: 1, content: content(`the ${words[0]} crate is stored on shelf 0, second row`) } });
  await g.close();
  const file = `${sc.root}/handover.jsonl`;
  const arch = await ready(sc, ["workspace", "archive", "--workspace", "ws-src", "--operator", "op"]);
  const exp = await ready(sc, ["workspace", "export", "--workspace", "ws-src", "--operator", "op", "--to", file]);
  say(`${N} puts and one correction (${short(c0)}) in ws-src; archive -> ${word(arch)}; export -> ${word(exp)}; file ${existsSync(file) ? statSync(file).size : "absent"} bytes, ${existsSync(file) ? readFileSync(file, "utf8").split("\n").filter(Boolean).length : 0} lines`);
  const imp = ["workspace", "import", "--workspace", "ws-dst", "--operator", "op", "--from", file, "--principal", "p-1=p-1"];
  const seen: string[] = []; let ok = exp.status === 0;
  for (const delay of [5, 15, 30, 60, 120, 250]) {
    const p = hostAsync(sc, imp);
    await sleep(delay);
    await sc.killAndWait();
    const e = await p;
    sc.start();
    const mid = await census(sc, "ws-dst", words);
    seen.push(`cut ${delay} ms: import said [${word(e).slice(0, 150)}]; after the start ${mid.named} of ${N} words named, ${mid.records} records${mid.twice.length ? " TWICE " + mid.twice.join(",") : ""}`);
    if (mid.twice.length) ok = false;
  }
  for (const l of seen) say(l);
  const { e, n } = await untilDone(sc, imp, 5);
  const end = await census(sc, "ws-dst", words);
  const again = sc.host(imp);
  const end2 = await census(sc, "ws-dst", words);
  say(`import to its end x${n} -> ${word(e)}; ${end.named} of ${N} words named, ${end.records} records${end.twice.length ? " TWICE " + end.twice.join(",") : ""}; the import once more -> ${word(again)}; ${end2.named} named, ${end2.records} records`);
  if (end.named !== N || end.records !== N || end2.records !== N) ok = false;
  return { pair: "import -> daemon killed inside it (six times) -> the import again", gap: "see steps", twice: `${end2.records} records for ${N} memories`, back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("I2-erase-in-the-receiving-workspace-then-kill-then-the-import-again", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws-src");
  const a = await settled(g, "W1", put("the falconridge key hangs in locker seven"));
  const b = await settled(g, "W2", put("the tamberlyn key hangs in locker eight"));
  await g.close();
  const file = `${sc.root}/handover.jsonl`;
  await ready(sc, ["workspace", "archive", "--workspace", "ws-src", "--operator", "op"]);
  const exp = await ready(sc, ["workspace", "export", "--workspace", "ws-src", "--operator", "op", "--to", file]);
  const imp = ["workspace", "import", "--workspace", "ws-dst", "--operator", "op", "--from", file, "--principal", "p-1=p-1"];
  const i1 = await ready(sc, imp);
  const s1 = await standing(sc, "ws-dst", "falconridge");
  const key = s1.keys[0]?.split("@")[0] ?? "";
  const er = await untilDone(sc, ["workspace", "erase-record", "--workspace", "ws-dst", "--key", key, "--operator", "op"]);
  const s2 = await standing(sc, "ws-dst", "falconridge");
  say(`export -> ${word(exp).slice(0, 120)}; import into ws-dst -> ${word(i1)}; a Find there names ${s1.count} (${s1.keys.join(",")}); erase-record of it x${er.n} -> ${word(er.e)}; a Find names ${s2.count}`);
  await sc.killAndWait(); sc.start();
  const i2 = await ready(sc, imp);
  const s3 = await standing(sc, "ws-dst", "falconridge");
  const s4 = await standing(sc, "ws-dst", "tamberlyn");
  const files = grep(sc, "falconridge");
  say(`daemon killed and started; the import again -> ${word(i2)}; a Find names the erased one ${s3.count} time(s) and the other ${s4.count}; files under the data root that hold the erased word: ${files.join(",") || "none"} (the archived ws-src still holds it by design)`);
  const ok = s3.count === 0 && s4.count === 1 && er.e.status === 0;
  return { pair: "erase in the workspace that an import wrote to -> daemon killed -> the import again", gap: `import again: ${word(i2).slice(0, 200)}`, twice: `the other memory: ${s4.count}`, back: `the erased memory: a Find names ${s3.count}`, verdict: ok ? "HOLDS" : "FAILS" };
});
await run();
