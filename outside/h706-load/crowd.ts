// Seat h706 (attack, load): clients that are owed more answers than their connection holds are stopped all at once, and
// a gateway and a small session beside them are timed: how long until they are served again, against the contract's
// "about 2 seconds for each such client that stands ahead".
// usage: bun run crowd.ts <root> <project of large rows> <small project> <out dir> <hogs> <lanes> <hold seconds> [hog timeout ms]
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { spawn } from "bun";
import { Gateway, envFor, hostCmd, sleep } from "./lib";
const [root, bigProject, smallProject, out, hogsText, lanesText, holdText, hogTimeoutText] = process.argv.slice(2);
const H = Number(hogsText), hold = Number(holdText), hogTimeout = hogTimeoutText ?? "30000";
mkdirSync(out, { recursive: true });
const t00 = Date.now();
const rel = (t = Date.now()) => Math.round(t - t00);
const WARM = 8000, TAIL = 40000;
const total = Math.ceil((WARM + hold * 1000 + TAIL) / 1000) + 5;
const log = (o: Record<string, unknown>) => appendFileSync(`${out}/timeline.jsonl`, JSON.stringify({ t: rel(), ...o }) + "\n");
function client(name: string, project: string, lanes: string, timeout: string, think: string, method?: string) {
  const proc = spawn(["bun", "run", `${import.meta.dir}/wclient.ts`, root, project, name, lanes, String(total), timeout, think], { env: { ...envFor(root), ...(method ? { H706_METHOD: method } : {}) }, stdin: "ignore", stdout: "pipe", stderr: Bun.file(`${out}/${name}.stderr`) });
  const w = { name, proc, pid: proc.pid, last: null as any, lines: 0 };
  (async () => {
    const rd = (proc.stdout as ReadableStream<Uint8Array>).getReader();
    const dec = new TextDecoder();
    let buf = "";
    for (;;) {
      const { value, done } = await rd.read();
      if (done) break;
      buf += dec.decode(value, { stream: true });
      for (;;) {
        const at = buf.indexOf("\n"); if (at < 0) break;
        const raw = buf.slice(0, at); buf = buf.slice(at + 1);
        let o: any; try { o = JSON.parse(raw); } catch { continue; }
        if (o.ev === "tick" || o.ev === "end") { w.last = o; if (name === "small") log({ who: name, ev: o.ev, sent: o.sent, settled: o.settled, oldest_in_flight_ms: o.oldest_in_flight_ms, connects: o.connects, connect_fails: o.connectFails, stat: o.stat }); }
        else if (w.lines++ < 60) log({ who: name, ev: o.ev, lane: o.lane, sent_at: o.t0 ? rel(o.t0) : undefined, ms: o.ms ?? (o.t1 && o.t0 ? o.t1 - o.t0 : undefined), key: o.key, msg: o.msg, n: o.n });
      }
    }
  })();
  return w;
}
const hogs = Array.from({ length: H }, (_, i) => client(`hog${i}`, bigProject, lanesText, hogTimeout, "0", "kernel.read"));
const small = client("small", smallProject, "1", "10000", "50");
// The meter: one gateway, one Read of a small record every 50 ms, each with the longest deadline.
const g = new Gateway(root, "meter", `${out}/meter.err`);
const b = await g.bind("ws-meter", "meter", "meter-1");
const w = await g.ask("write", { source: "memory", write_id: "meter-rec-1", deadline_ms: 5000, put: { content: { category: "note", summary: "meter record of the crowd run", rationale: "" } } });
log({ who: "meter", ev: "bound", bind: b.obj?.handle ? "bound" : b.raw.slice(0, 200), write: w.obj?.outcome });
const reads: { t: number; ms: number; outcome: string }[] = [];
let stopMeter = false;
const meter = (async () => {
  while (!stopMeter) {
    const t = rel();
    const a = await g.ask("read", { source: "memory", key: w.obj.key, revision: w.obj.revision, deadline_ms: 5000 });
    const outcome = a.obj === null ? "ENDED" : (a.obj.outcome ?? `refusal:${a.obj.refusal}`);
    reads.push({ t, ms: Math.round(a.ms), outcome });
    appendFileSync(`${out}/meter-reads.jsonl`, JSON.stringify({ t, ms: Math.round(a.ms), outcome }) + "\n");
    if (a.obj === null) break;
    await sleep(Math.max(0, 50 - a.ms));
  }
})();
await sleep(WARM);
const status0 = await hostCmd(root, ["status"]);
log({ who: "seat", ev: "before_stop", hogs_sent: hogs.map((h) => h.last?.sent ?? 0), hogs_settled: hogs.map((h) => h.last?.settled ?? 0), status: status0.out.slice(0, 160) });
const tStop = rel();
for (const h of hogs) process.kill(h.pid, "SIGSTOP");
log({ who: "seat", ev: "SIGSTOP", hogs: H });
// While they stand: the daemon's own word, and a Bind of one more gateway.
const probes: Record<string, unknown>[] = [];
for (const at of [3000, 15000, 40000, 70000]) {
  if (at > hold * 1000 - 1000) break;
  await sleep(Math.max(0, tStop + at - rel()));
  const st = await hostCmd(root, ["status"]);
  const g2 = new Gateway(root, `probe${at}`);
  const t0 = performance.now();
  const b2 = await Promise.race([g2.bind("ws-meter", "probe", `probe-${at}`), sleep(65000).then(() => null)]);
  const p = { at_ms_after_stop: at, status_ms: Math.round(st.ms), status: (() => { try { const j = JSON.parse(st.out); return `${j.state}/${j.reason}`; } catch { return st.out.slice(0, 120) + st.err.slice(0, 120); } })(), bind_ms: Math.round(performance.now() - t0), bind: b2 === null ? "no answer in 65 s" : b2.obj?.handle ? "bound" : (b2.obj?.refusal ?? b2.raw.slice(0, 120)) };
  probes.push(p); log({ who: "seat", ev: "probe", ...p });
  g2.kill();
}
await sleep(Math.max(0, tStop + hold * 1000 - rel()));
const tCont = rel();
for (const h of hogs) process.kill(h.pid, "SIGCONT");
log({ who: "seat", ev: "SIGCONT", hogs: H });
await sleep(TAIL - 5000);
stopMeter = true;
await Promise.race([meter, sleep(8000)]);
// The stretches in which the meter's Read was not answered with its content, or took over a second.
const gaps: { from: number; to: number; reads: number; outcomes: Record<string, number>; max_ms: number }[] = [];
let cur: (typeof gaps)[number] | null = null;
for (const r of reads) {
  const bad = r.outcome !== "content" || r.ms > 1000;
  if (bad) { cur ??= { from: r.t, to: r.t, reads: 0, outcomes: {}, max_ms: 0 }; cur.to = r.t + r.ms; cur.reads++; cur.outcomes[r.outcome] = (cur.outcomes[r.outcome] ?? 0) + 1; cur.max_ms = Math.max(cur.max_ms, r.ms); }
  else if (cur) { gaps.push(cur); cur = null; }
}
if (cur) gaps.push(cur);
const summary = { hogs: H, lanes: Number(lanesText), hold_s: hold, stop_at_ms: tStop, cont_at_ms: tCont, meter_reads: reads.length, meter_outcomes: reads.reduce((m, r) => { m[r.outcome] = (m[r.outcome] ?? 0) + 1; return m; }, {} as Record<string, number>), meter_gaps: gaps.map((x) => ({ ...x, from_after_stop_ms: x.from - tStop, to_after_stop_ms: x.to - tStop })), probes, hogs_end: hogs.map((h) => ({ name: h.name, sent: h.last?.sent, settled: h.last?.settled, connects: h.last?.connects, connect_fails: h.last?.connectFails, stat: h.last?.stat })), small_end: small.last ? { sent: small.last.sent, settled: small.last.settled, connects: small.last.connects, stat: small.last.stat, max_ok_ms: small.last.max_ok_ms } : null, gateway_twice: g.twice.length, gateway_stray: g.stray.length, gateway_ended: g.ended, gateway_exit: g.exitCode };
writeFileSync(`${out}/summary.json`, JSON.stringify(summary, null, 1) + "\n");
console.log(JSON.stringify(summary));
for (const h of [...hogs, small]) { try { process.kill(h.pid, "SIGCONT"); h.proc.kill("SIGKILL"); } catch {} }
g.kill();
process.exit(0);
