// Seat h706 (attack, load): harness-like clients (wclient.ts) on one daemon while one end is kept from running.
// usage: bun run wsoak.ts <root> <project> <out dir> <daemon pid> <workers> <lanes> <minutes> <chaos> <timeout ms> [think ms]
// chaos is a list joined by "+": none, stop-daemon, stop-client, duty-daemon, duty-client, quota-daemon, quota-client
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { spawn } from "bun";
import { envFor, mulberry, sleep } from "./lib";
const [root, project, out, daemonPidText, wText, lanesText, minText, chaosText, timeoutText, thinkText] = process.argv.slice(2);
const daemonPid = Number(daemonPidText), W = Number(wText), minutes = Number(minText), timeoutMs = Number(timeoutText);
const chaos = new Set((chaosText ?? "none").split("+"));
const STARVE = process.env.H706_STARVE ?? "/data/tsw/tmp/h706.1jT5yo/s/starve";
const PERIOD_US = Number(process.env.H706_PERIOD_US ?? "100000"), RUN_US = Number(process.env.H706_RUN_US ?? "1000");
mkdirSync(out, { recursive: true });
const rnd = mulberry(Number(process.env.H706_SEED ?? "5"));
const tEnd = Date.now() + minutes * 60000;
const stopIv = new Map<number, [number, number][]>();
const stoppedNow = new Map<number, number>();
let stops = 0;
function stop(pid: number) { if (stoppedNow.has(pid)) return; try { process.kill(pid, "SIGSTOP"); stoppedNow.set(pid, Date.now()); stops++; } catch {} }
function cont(pid: number) { const t = stoppedNow.get(pid); try { process.kill(pid, "SIGCONT"); } catch {} if (t !== undefined) { stoppedNow.delete(pid); const l = stopIv.get(pid) ?? []; const t1 = Date.now(); l.push([t, t1]); stopIv.set(pid, l); appendFileSync(`${out}/stops.jsonl`, JSON.stringify({ who: pid === daemonPid ? "daemon" : (workers.find((w) => w.pid === pid)?.name ?? String(pid)), t0: t, t1, ms: t1 - t }) + "\n"); } }
function overlap(pid: number, a: number, b: number): number {
  let sum = 0;
  const l = stopIv.get(pid) ?? [];
  for (let j = l.length - 1; j >= 0 && l[j][1] > a; j--) sum += Math.max(0, Math.min(b, l[j][1]) - Math.max(a, l[j][0]));
  const cur = stoppedNow.get(pid);
  if (cur !== undefined) sum += Math.max(0, b - Math.max(a, cur));
  return sum;
}
type Worker = { name: string; proc: any; pid: number; last: any; end: any; helper: any };
const workers: Worker[] = [];
const count: Record<string, number> = {};
const bump = (k: string) => { count[k] = (count[k] ?? 0) + 1; };
function onLine(w: Worker, raw: string) {
  let o: any;
  try { o = JSON.parse(raw); } catch { appendFileSync(`${out}/events.jsonl`, JSON.stringify({ w: w.name, ev: "stderr_or_noise", raw: raw.slice(0, 300) }) + "\n"); return; }
  if (o.ev === "tick") { w.last = o; return; }
  if (o.ev === "end") { w.end = o; w.last = o; return; }
  if (o.ev === "err" || o.ev === "connect_failed") {
    o.daemon_stopped = Math.round(overlap(daemonPid, o.t0, o.t1));
    o.client_stopped = Math.round(overlap(w.pid, o.t0, o.t1));
    const timed = /deadline|timeout|timed/i.test(o.key + " " + o.msg);
    if (o.ev === "err" && timed && o.daemon_stopped + o.client_stopped < 0.2 * o.ms && !["duty-daemon", "quota-daemon", "duty-client", "quota-client"].some((c) => chaos.has(c))) { o.unexplained = true; bump("timeouts_with_both_ends_running"); }
    bump(`${o.ev}:${o.key}`);
  } else bump(o.ev);
  appendFileSync(`${out}/events.jsonl`, JSON.stringify(o) + "\n");
}
for (let i = 0; i < W; i++) {
  const name = `w${i}`;
  const proc = spawn([...(process.env.H706_NODE ? [process.env.H706_NODE] : [process.env.H706_BUN ?? "bun", "run"]), process.env.H706_WCLIENT ?? `${import.meta.dir}/wclient.ts`, root, project, name, lanesText, String(minutes * 60), timeoutText, thinkText ?? "0"], { env: { ...envFor(root), ...(process.env.H706_BUN ? { BUN_BE_BUN: "1" } : {}), ...(process.env.H706_PADS ? { H706_PADS: process.env.H706_PADS } : {}), ...(process.env.H706_METHOD ? { H706_METHOD: process.env.H706_METHOD } : {}) }, stdin: "ignore", stdout: "pipe", stderr: Bun.file(`${out}/${name}.stderr`) });
  const w: Worker = { name, proc, pid: proc.pid, last: null, end: null, helper: null };
  workers.push(w);
  (async () => {
    const rd = (proc.stdout as ReadableStream<Uint8Array>).getReader();
    const dec = new TextDecoder();
    let buf = "";
    for (;;) { const { value, done } = await rd.read(); if (done) break; buf += dec.decode(value, { stream: true }); for (;;) { const at = buf.indexOf("\n"); if (at < 0) break; onLine(w, buf.slice(0, at)); buf = buf.slice(at + 1); } }
  })();
  const mode = chaos.has("quota-client") ? "quota" : chaos.has("duty-client") ? "duty" : null;
  if (mode) { await sleep(1500); w.helper = spawn([STARVE, mode, String(PERIOD_US), String(RUN_US), String(minutes * 60 + 60), String(proc.pid)], { stdin: "ignore", stdout: "ignore", stderr: "ignore" }); }
}
let daemonHelper: any = null;
const dmode = chaos.has("quota-daemon") ? "quota" : chaos.has("duty-daemon") ? "duty" : null;
if (dmode) { await sleep(2500); daemonHelper = spawn([STARVE, dmode, String(PERIOD_US), String(RUN_US), String(minutes * 60 + 60), String(daemonPid)], { stdin: "ignore", stdout: "pipe", stderr: "ignore" }); }
const gap = (mean: number) => -Math.log(1 - rnd()) * mean;
const stand = () => { const x = rnd(); return x < 0.6 ? 1 + rnd() * 200 : x < 0.9 ? 200 + rnd() * 2800 : timeoutMs * 0.6 + rnd() * timeoutMs * 0.8; };
async function chaosStop(target: () => number, mean: number) { while (Date.now() < tEnd) { await sleep(gap(mean)); if (Date.now() >= tEnd) break; const pid = target(); stop(pid); await sleep(stand()); cont(pid); } }
function aggregate() {
  const sum = (f: (t: any) => number) => workers.reduce((n, w) => n + (w.last ? f(w.last) : 0), 0);
  const stat: Record<string, number> = {};
  let hist: number[] = [];
  for (const w of workers) if (w.last) { for (const [k, v] of Object.entries(w.last.stat as Record<string, number>)) stat[k] = (stat[k] ?? 0) + v; hist = (w.last.hist as number[]).map((v, i) => v + (hist[i] ?? 0)); }
  return { t: new Date().toISOString(), sent: sum((t) => t.sent), settled: sum((t) => t.settled), connects: sum((t) => t.connects), connect_fails: sum((t) => t.connectFails), oldest_in_flight_ms: Math.max(0, ...workers.map((w) => w.last?.oldest_in_flight_ms ?? 0)), max_ok_ms: Math.max(0, ...workers.map((w) => w.last?.max_ok_ms ?? 0)), stops, stat, hist, events: count };
}
const ticker = setInterval(() => { const a = aggregate(); appendFileSync(`${out}/progress.jsonl`, JSON.stringify(a) + "\n"); console.log(JSON.stringify({ t: a.t, sent: a.sent, settled: a.settled, connects: a.connects, oldest: a.oldest_in_flight_ms, events: a.events })); }, 30000);
const loops: Promise<void>[] = [];
if (chaos.has("stop-daemon")) loops.push(chaosStop(() => daemonPid, 1500));
if (chaos.has("stop-client")) loops.push(chaosStop(() => workers[Math.floor(rnd() * W)].pid, 600));
await Promise.all(loops);
await sleep(Math.max(0, tEnd - Date.now()));
for (const pid of [...stoppedNow.keys()]) cont(pid);
let helperLine = "";
if (daemonHelper) { daemonHelper.kill("SIGTERM"); helperLine = (await new Response(daemonHelper.stdout).text()).trim(); }
for (const w of workers) if (w.helper) { try { w.helper.kill("SIGTERM"); } catch {} }
await Promise.race([Promise.all(workers.map((w) => w.proc.exited)), sleep(timeoutMs + 15000)]);
clearInterval(ticker);
const a = aggregate();
writeFileSync(`${out}/summary.json`, JSON.stringify({ chaos: [...chaos], workers: W, lanes: Number(lanesText), minutes, timeout_ms: timeoutMs, think_ms: Number(thinkText ?? "0"), period_us: PERIOD_US, run_us: RUN_US, ended_workers: workers.filter((w) => w.end).length, daemon_helper: helperLine, edges: workers.find((w) => w.end)?.end.edges, ...a }, null, 1) + "\n");
console.log("final " + JSON.stringify({ sent: a.sent, settled: a.settled, events: a.events, hist: a.hist }));
for (const w of workers) { try { w.proc.kill("SIGKILL"); } catch {} }
process.exit(0);
