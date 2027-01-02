// The walks of seat h676: each is one ordered pair of faults around a write or a deletion, on a scene of its own.
import { Scene, Gateway, content, short, sleep, startAsync, standing, BIN } from "./lib.ts";
import { appendFileSync, rmSync, existsSync, mkdirSync, cpSync } from "node:fs";
import { spawnSync } from "node:child_process";

const SCR = process.env.H676_SCRATCH!;
const OUT = process.env.H676_OUT ?? `${process.env.HOME}/research/outside/h676/rows.jsonl`;
type Row = { walk: string; pair: string; steps: string[]; gap: string; twice: string; back: string; verdict: string; note?: string };
const steps: string[] = [];
const say = (s: string) => { steps.push(s); console.log("   " + s); };

async function withScene(name: string, f: (sc: Scene) => Promise<Omit<Row, "walk" | "steps">>) {
  const root = `${SCR}/w/${name.split("-")[0]}`;
  mkdirSync(`${SCR}/w`, { recursive: true });
  if (existsSync(root)) rmSync(root, { recursive: true, force: true });
  const sc = new Scene(root);
  steps.length = 0;
  console.log(`== ${name}`);
  let row: Row;
  try {
    const r = await f(sc);
    row = { walk: name, steps: [...steps], ...r };
  } catch (e: any) {
    row = { walk: name, pair: "?", steps: [...steps, `threw: ${e?.stack ?? e}`], gap: "?", twice: "?", back: "?", verdict: "ERROR" };
  }
  sc.stop();
  await sc.killAndWait();
  appendFileSync(OUT, JSON.stringify(row) + "\n");
  console.log(`   => ${row.verdict}: gap=${row.gap} twice=${row.twice} back=${row.back}`);
  if (row.verdict === "HOLDS" && !process.env.H676_KEEP) rmSync(root, { recursive: true, force: true });
  return row;
}
const walks: Record<string, () => Promise<Row>> = {};
const walk = (name: string, f: (sc: Scene) => Promise<Omit<Row, "walk" | "steps">>) => { walks[name] = () => withScene(name, f); };

/** Binds a fresh gateway, failing loudly where it is refused. */
async function bound(sc: Scene, name: string, ws: string, o: any = {}) {
  const g = new Gateway(sc, name);
  const b = await g.bind(ws, o);
  if (!g.handle) throw new Error(`bind of ${name} refused: ${JSON.stringify(b)}`);
  return g;
}
const put = (text: string) => ({ put: { content: content(text) } });

// ---- Family B: a write's receipt under a held daemon (timeout, late effect), a lost gateway and a killed daemon.
walk("B2-timeout-late-effect-resend", async (sc) => {
  sc.start();
  const M = "vorlinthap";
  const text = `the ${M} ledger closes at noon`;
  const gA = await bound(sc, "A", "ws", { session: "s-1" });
  sc.signal("STOP");
  const t0 = Date.now();
  const a1 = await gA.write("W1", put(text), "memory", 1000);
  say(`daemon held (SIGSTOP); put W1, deadline 1000 ms -> ${short(a1)} after ${Date.now() - t0} ms`);
  sc.signal("CONT");
  await sleep(1500);
  const s1 = await standing(sc, "ws", M);
  say(`daemon goes on; before any resend a Find names ${s1.count} record(s) (${s1.words})`);
  const gB = await bound(sc, "B", "ws", { session: "s-2" });
  const a2 = await gB.write("W1", put(text));
  say(`the same write on a new gateway of another host session -> ${short(a2)}`);
  const s2 = await standing(sc, "ws", M);
  say(`then a Find names ${s2.count} record(s)`);
  await gA.close(); await gB.close();
  const ok = a1.outcome === "unavailable" && a2.outcome === "written" && s2.count === 1;
  return { pair: "timeout (held daemon) -> late effect -> host back on a new gateway", gap: `first send: ${short(a1)}`, twice: `${s2.count} record(s)`, back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("B3-two-sends-of-one-write-meet-a-held-daemon", async (sc) => {
  sc.start();
  const M = "quenbarrow";
  const text = `the ${M} tide table is kept in drawer four`;
  const gA = await bound(sc, "A", "ws", { session: "s-1" });
  const gB = await bound(sc, "B", "ws", { session: "s-2" });
  const gC = await bound(sc, "C", "ws", { session: "s-1" });
  sc.signal("STOP");
  gA.sendWrite("W1", put(text)); gB.sendWrite("W1", put(text)); gC.sendWrite("W1", put(text));
  await sleep(400);
  sc.signal("CONT");
  const [a, b, c] = await Promise.all([gA.next(), gB.next(), gC.next()]);
  say(`three gateways (two host sessions, one of them twice) send put W1 into a held daemon; it goes on -> ${short(a)} | ${short(b)} | ${short(c)}`);
  const s = await standing(sc, "ws", M);
  say(`a Find names ${s.count} record(s)`);
  await gA.close(); await gB.close(); await gC.close();
  const keys = new Set([a.key, b.key, c.key]);
  const ok = s.count === 1 && keys.size === 1 && a.outcome === "written";
  return { pair: "timeout window -> the same write from three gateways at once", gap: "-", twice: `${s.count} record(s), ${keys.size} key(s) answered`, back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("B4-gateway-lost-then-daemon-killed-then-resend", async (sc) => {
  sc.start();
  const counts: string[] = [];
  let ok = true;
  for (const [i, delay] of [0, 1, 3, 8, 20, 60].entries()) {
    const M = `drellowick${i}`;
    const text = `the ${M} crane is rated for nine tons`;
    const gA = await bound(sc, "A", "ws", { session: "s-1" });
    gA.sendWrite(`W${i}`, put(text));
    await sleep(delay);
    gA.kill();
    await sc.killAndWait();
    const st = sc.start();
    const gB = await bound(sc, "B", "ws", { session: "s-2" });
    let a = await gB.write(`W${i}`, put(text));
    let tries = 1;
    while (a.outcome === "unavailable" && tries < 6) { await sleep(300); a = await gB.write(`W${i}`, put(text)); tries++; }
    const s = await standing(sc, "ws", M);
    await gB.close();
    counts.push(`${delay}ms:${short(a)}/${s.count}`);
    say(`put W${i} sent, gateway killed ${delay} ms later, daemon killed, started (${st.json?.reason}); resend on a new gateway -> ${short(a)} after ${tries} send(s); a Find names ${s.count}`);
    if (!(a.outcome === "written" && s.count === 1)) ok = false;
  }
  return { pair: "gateway lost between write and answer -> daemon killed -> resend", gap: "resend answered written each time", twice: counts.join(" "), back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

walk("B5-timeout-then-daemon-killed-while-held-then-resend", async (sc) => {
  sc.start();
  const M = "sarnoquist";
  const text = `the ${M} valve opens to the left`;
  const gA = await bound(sc, "A", "ws", { session: "s-1" });
  sc.signal("STOP");
  const a1 = await gA.write("W1", put(text), "memory", 1000);
  say(`daemon held; put W1 deadline 1000 ms -> ${short(a1)}`);
  await sc.killAndWait();
  const e = await gA.next(3000);
  say(`daemon killed while held; the first gateway then: ${short(e)}; exit ${await gA.close()}`);
  sc.start();
  const gB = await bound(sc, "B", "ws", { session: "s-2" });
  const a2 = await gB.write("W1", put(text));
  const s = await standing(sc, "ws", M);
  say(`started again; resend -> ${short(a2)}; a Find names ${s.count}`);
  await gB.close();
  const ok = a1.outcome === "unavailable" && a2.outcome === "written" && s.count === 1;
  return { pair: "timeout (held daemon) -> daemon killed -> resend", gap: `first send: ${short(a1)}`, twice: `${s.count} record(s)`, back: "-", verdict: ok ? "HOLDS" : "FAILS" };
});

// ---- Family H: a kill inside the start that mends a kill, and a kill inside a stop.
walk("H1-kill-inside-the-start-that-mends-a-kill", async (sc) => {
  sc.start();
  const g = await bound(sc, "A", "ws");
  const kept = await g.write("Wk", put("the harlquist marker is kept"));
  const gone = await g.write("Wg", put("the mivrendal marker is retired"));
  const ret = await g.write("Wr", { retire: { key: gone.key, revision: gone.revision } });
  say(`put kept -> ${short(kept)}; put gone -> ${short(gone)}; retire gone -> ${short(ret)}`);
  g.kill();
  await sc.killAndWait();
  const seen: string[] = [];
  for (const delay of [20, 60, 120, 250, 400, 700, 1100]) {
    const p = startAsync(sc);
    await sleep(delay);
    const pid = await sc.killAndWait();
    const rec = await Promise.race([p, sleep(70000).then(() => ({ reason: "(start still running)" }))]);
    seen.push(`${delay}ms:${pid === null ? "no daemon yet" : "killed"}/${rec.reason ?? rec.state}`);
  }
  say(`seven starts, each cut by SIGKILL of the daemon: ${seen.join(" ")}`);
  const st = sc.start();
  say(`eighth start -> ${st.json?.state}/${st.json?.reason}`);
  const h = await bound(sc, "B", "ws");
  let fk = await h.find("harlquist"), fg = await h.find("mivrendal");
  for (let i = 0; i < 10 && (fk.sources?.[0]?.outcome !== "complete"); i++) { await sleep(300); fk = await h.find("harlquist"); fg = await h.find("mivrendal"); }
  const rk = await h.read(kept.key, 1), rg = await h.read(gone.key, 1);
  say(`Find kept -> ${short(fk)}; Read kept -> ${short(rk)}; Find retired -> ${short(fg)}; Read retired -> ${short(rg)}`);
  const again = await h.write("Wk", put("the harlquist marker is kept"));
  const s = await standing(sc, "ws", "harlquist");
  say(`the kept put sent again -> ${short(again)}; a Find names ${s.count}`);
  await h.close();
  const ok = (fk.results ?? []).length === 1 && rk.outcome === "content" && (fg.results ?? []).length === 0 && rg.outcome === "missing" && s.count === 1 && again.key === kept.key;
  return { pair: "daemon killed -> killed again inside each of seven starts", gap: "-", twice: `${s.count} record(s)`, back: `retired: Find ${(fg.results ?? []).length}, Read ${short(rg)}`, verdict: ok ? "HOLDS" : "FAILS" };
});

walk("H2-kill-inside-a-stop", async (sc) => {
  const seen: string[] = [];
  let ok = true;
  sc.start();
  for (const [i, delay] of [0, 5, 15, 40, 100, 250].entries()) {
    const g = await bound(sc, "A", "ws");
    const kept = await g.write(`Wk${i}`, put(`the oskelvane${i} marker is kept`));
    const gone = await g.write(`Wg${i}`, put(`the pirrowend${i} marker is retired`));
    const ret = await g.write(`Wr${i}`, { retire: { key: gone.key, revision: gone.revision } });
    await g.close();
    const stopping = new Promise<void>((res) => { const c = Bun.spawn([BIN, "stop"], { env: sc.env, stdin: "ignore", stdout: "ignore", stderr: "ignore" }); c.exited.then(() => res()); });
    await sleep(delay);
    const pid = await sc.killAndWait();
    await stopping;
    const st = sc.start();
    const h = await bound(sc, "B", "ws");
    let fk = await h.find(`oskelvane${i}`);
    for (let j = 0; j < 10 && fk.sources?.[0]?.outcome !== "complete"; j++) { await sleep(300); fk = await h.find(`oskelvane${i}`); }
    const fg = await h.find(`pirrowend${i}`);
    const rg = await h.read(gone.key, 1);
    await h.close();
    const good = ret.outcome === "written" && (fk.results ?? []).length === 1 && (fg.results ?? []).length === 0 && rg.outcome === "missing";
    if (!good) ok = false;
    seen.push(`${delay}ms:${pid === null ? "already gone" : "killed"}:kept ${(fk.results ?? []).length}/retired ${(fg.results ?? []).length},${short(rg)}`);
  }
  say(`six stops, each cut by SIGKILL, then a start: ${seen.join(" | ")}`);
  return { pair: "stop -> SIGKILL inside it -> start", gap: "-", twice: "-", back: seen.join(" "), verdict: ok ? "HOLDS" : "FAILS" };
});

const pick = process.argv.slice(2);
for (const name of Object.keys(walks)) {
  if (pick.length && !pick.some((p) => name.startsWith(p))) continue;
  await walks[name]();
}
process.exit(0);
