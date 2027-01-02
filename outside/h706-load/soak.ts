// Seat h706 (attack, load): gateways of a scripted host on one daemon while one end is kept from running.
// usage: bun run soak.ts <root> <out dir> <daemon pid> <gateways> <minutes> <chaos> <seed> [cap per gateway] [workspace]
// chaos is a list joined by "+": none, stop-daemon, stop-gw, duty-daemon, duty-gw, quota-daemon, quota-gw, kill-gw, late
// Every line sent and every answer that came is counted; what is not as the contract gives is written to anomalies.jsonl.
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { spawn } from "bun";
import { Gateway, hostCmd, mulberry, sleep, type Answer } from "./lib";

const [root, out, daemonPidText, gwText, minText, chaosText, seedText, capText, wsText] = process.argv.slice(2);
const daemonPid = Number(daemonPidText);
const K = Number(gwText);
const minutes = Number(minText);
const chaos = new Set((chaosText ?? "none").split("+"));
const seed = Number(seedText ?? "1");
const CAP = Number(capText ?? "300");
const WS = wsText ?? `ws-load-${seed}`;
const STARVE = process.env.H706_STARVE ?? "/data/tsw/tmp/h706.1jT5yo/s/starve";
const PERIOD_US = Number(process.env.H706_PERIOD_US ?? "100000");
const RUN_US = Number(process.env.H706_RUN_US ?? "1000");
const HARD_MS = Number(process.env.H706_HARD_MS ?? "120000");
const DEADLINE = Number(process.env.H706_DEADLINE_MS ?? "5000");
const GRACE = 250;
const BIG = 131072 - 4; // the three strings of a content hold at most 131,072 bytes together; the category is "note"
mkdirSync(out, { recursive: true });
const rnd = mulberry(seed);
const t00 = performance.now();
const tEnd = t00 + minutes * 60000;
const FILL = "abcdefghi ".repeat(13200);

type Rec = { token: string; key: string; rev: number; big: boolean; state: "live" | "retired" | "unknown"; writeId: string };
type Slot = { i: number; name: string; principal: string; gw: Gateway | null; gen: number; recs: Rec[]; unsettled: Map<string, { body: any; rec?: Rec; token?: string; big?: boolean }>; puts: number; helper: any; relay: any; lastUnavailableAt: number };
const slots: Slot[] = [];
const stat: Record<string, number> = {};
const bump = (k: string, n = 1) => { stat[k] = (stat[k] ?? 0) + n; };
const EDGES = [1, 10, 100, 1000, DEADLINE, DEADLINE + GRACE, DEADLINE + 1000, 2 * DEADLINE + GRACE, 30000, 62000, Infinity];
const hist: Record<string, number[]> = {};
let maxMs: Record<string, { ms: number; at: number; note: string }> = {};
let anomalies = 0;
const anomalyCount: Record<string, number> = {};
function anomaly(type: string, detail: Record<string, unknown>) {
  anomalies++;
  anomalyCount[type] = (anomalyCount[type] ?? 0) + 1;
  if (anomalyCount[type] <= 200) appendFileSync(`${out}/anomalies.jsonl`, JSON.stringify({ t: Math.round(performance.now() - t00), type, ...detail }) + "\n");
}
// Stops of the seat's own processes, so that a late answer can be laid beside the time its ends could not run.
const stopIv = new Map<number, [number, number][]>();
const stoppedNow = new Map<number, number>();
function stop(pid: number) { if (stoppedNow.has(pid)) return; try { process.kill(pid, "SIGSTOP"); stoppedNow.set(pid, performance.now()); bump("chaos.stops"); } catch {} }
function cont(pid: number) { const t = stoppedNow.get(pid); try { process.kill(pid, "SIGCONT"); } catch {} if (t !== undefined) { stoppedNow.delete(pid); const l = stopIv.get(pid) ?? []; l.push([t, performance.now()]); stopIv.set(pid, l); } }
function overlap(pid: number, a: number, b: number): number {
  let sum = 0;
  const l = stopIv.get(pid) ?? [];
  for (let j = l.length - 1; j >= 0 && l[j][1] > a; j--) sum += Math.max(0, Math.min(b, l[j][1]) - Math.max(a, l[j][0]));
  const cur = stoppedNow.get(pid);
  if (cur !== undefined) sum += Math.max(0, b - Math.max(a, cur));
  return sum;
}
const token = (i: number, n: number) => `x${seed.toString(36)}s${i.toString(36).padStart(2, "0")}n${n.toString(36).padStart(6, "0")}x`;
const summaryOf = (r: { token: string; big: boolean }) => (r.big ? (r.token + " " + FILL).slice(0, BIG) : `${r.token} harbor note of the soak`);

function account(kind: string, a: Answer, s: Slot, deadline: number, t0: number): string {
  const o = a.obj;
  if (s.relay) kind = "L." + kind;
  const outcome = o === null ? "ENDED" : (o.outcome ?? (o.refusal ? `refusal:${o.refusal}` : o.handle ? "bound" : o.sources ? `find:${o.sources.map((x: any) => x.outcome + (x.gap ? "/" + x.gap : "")).join(",")}` : "?"));
  bump(`${kind}.${outcome}`);
  const h = (hist[kind] ??= EDGES.map(() => 0));
  h[EDGES.findIndex((e) => a.ms < e)]++;
  if (o !== null && deadline > 0) {
    const t1 = t0 + a.ms;
    const self = s.gw ? overlap(s.gw.pid, t0, t1) : 0;
    const dmn = overlap(daemonPid, t0, t1);
    if (!maxMs[kind] || a.ms > maxMs[kind].ms) maxMs[kind] = { ms: Math.round(a.ms), at: Math.round(t0 - t00), note: `${outcome} self_stopped=${Math.round(self)} daemon_stopped=${Math.round(dmn)}` };
    if (a.ms > deadline + GRACE) {
      bump(`${kind}.late`);
      // Late beyond the time this gateway itself stood stopped: the gateway could run and gave no answer at its deadline.
      if (a.ms - self > deadline + GRACE && !chaos.has("duty-gw") && !chaos.has("quota-gw") && !s.relay) anomaly("late_beyond_own_stop", { slot: s.name, kind, ms: Math.round(a.ms), deadline, self_stopped: Math.round(self), daemon_stopped: Math.round(dmn), outcome, id: o.request_id });
    }
    if (outcome === "unavailable" || outcome.includes("unavailable")) {
      s.lastUnavailableAt = t1;
      if (chaos.has("restart-daemon") && nearRestart()) bump(`${kind}.unavailable_at_a_restart`);
      else if (dmn === 0 && self === 0 && !chaos.has("duty-daemon") && !chaos.has("quota-daemon") && !chaos.has("duty-gw") && !chaos.has("quota-gw") && !s.relay) anomaly("unavailable_with_both_ends_running", { slot: s.name, kind, ms: Math.round(a.ms), outcome, id: o.request_id });
    }
  }
  return outcome;
}

async function withHard(p: Promise<Answer>, s: Slot, kind: string): Promise<Answer> {
  let timer: any;
  const hard = new Promise<null>((r) => { timer = setTimeout(() => r(null), HARD_MS); });
  const a = await Promise.race([p, hard]);
  clearTimeout(timer);
  if (a !== null) return a;
  const gw = s.gw!;
  anomaly("no_answer_within_hard_limit", { slot: s.name, kind, hard_ms: HARD_MS, gateway_stopped_now: stoppedNow.has(gw.pid), daemon_stopped_now: stoppedNow.has(daemonPid), pending: gw.pending.size });
  killedGen.set(s.i, s.gen);
  gw.kill();
  return await p; // the output's end answers it with obj null
}
const killedGen = new Map<number, number>();

async function startGateway(s: Slot): Promise<boolean> {
  if (s.helper) { try { s.helper.kill("SIGTERM"); } catch {} s.helper = null; }
  if (s.gw && !s.gw.ended) { killedGen.set(s.i, s.gen); s.gw.kill(); }
  retireCounts(s);
  s.gw = null;
  s.gen++;
  const relay = chaos.has("late") && s.i >= K - 2;
  const gw = new Gateway(root, `${s.name}g${s.gen}`, process.env.H706_ERRLOG ? `${out}/${s.name}g${s.gen}.err` : undefined, [], relay);
  s.gw = gw;
  s.relay = relay;
  if (relay) await gw.findRelay();
  const t0 = performance.now();
  const a = await withHard(gw.bind(WS, s.principal, `hs-${s.name}-${s.gen}`), s, "bind");
  const outcome = account("bind", a, s, 0, t0);
  if (outcome !== "bound") { killedGen.set(s.i, s.gen); gw.kill(); await sleep(50); return false; }
  const mode = chaos.has("quota-gw") ? "quota" : chaos.has("duty-gw") ? "duty" : null;
  if (mode) s.helper = spawn([STARVE, mode, String(PERIOD_US), String(RUN_US), String(minutes * 60 + 900), String(gw.pid)], { stdin: "ignore", stdout: "ignore", stderr: "ignore" });
  return true;
}

async function sendWrite(s: Slot, writeId: string, body: any, meta: { rec?: Rec; token?: string; big?: boolean }, again: boolean) {
  const t0 = performance.now();
  const a = await withHard(s.gw!.ask("write", body), s, "write");
  const kind = body.put ? "put" : "retire";
  const outcome = account(again ? `${kind}.again` : kind, a, s, DEADLINE, t0);
  if (outcome === "written") {
    if (body.put) s.recs.push({ token: meta.token!, key: a.obj.key, rev: a.obj.revision, big: meta.big!, state: "live", writeId });
    else meta.rec!.state = "retired";
    s.unsettled.delete(writeId);
  } else if (outcome === "unavailable" || outcome === "ENDED") {
    s.unsettled.set(writeId, { body, ...meta });
    if (meta.rec) meta.rec.state = "unknown";
    if (a.ms < 50) await sleep(20);
  } else {
    anomaly("write_unexpected_answer", { slot: s.name, kind, again, raw: a.raw.slice(0, 300) });
    s.unsettled.delete(writeId);
    if (meta.rec) meta.rec.state = "unknown";
  }
}
async function read(s: Slot, rec: Rec) {
  const t0 = performance.now();
  const a = await withHard(s.gw!.ask("read", { source: "memory", key: rec.key, revision: rec.rev, deadline_ms: DEADLINE }), s, "read");
  const outcome = account("read", a, s, DEADLINE, t0);
  if (rec.state === "unknown" || outcome === "unavailable" || outcome === "ENDED") return;
  if (outcome === "content") {
    if (rec.state !== "live" || a.obj.revision !== rec.rev || a.obj.content?.summary !== summaryOf(rec)) anomaly("read_wrong_content", { slot: s.name, token: rec.token, state: rec.state, got: a.raw.slice(0, 200) });
  } else if (outcome === "missing") {
    if (rec.state !== "retired") anomaly("read_missing_of_live", { slot: s.name, token: rec.token, key: rec.key });
  } else anomaly("read_unexpected_answer", { slot: s.name, raw: a.raw.slice(0, 300) });
}
async function find(s: Slot, rec: Rec) {
  const t0 = performance.now();
  const a = await withHard(s.gw!.ask("find", { query: rec.token, sources: ["memory"], limit: 8, deadline_ms: DEADLINE }), s, "find");
  account("find", a, s, DEADLINE, t0);
  if (rec.state === "unknown" || a.obj === null) return;
  const src = a.obj.sources?.[0];
  if (!src) { anomaly("find_unexpected_answer", { slot: s.name, raw: a.raw.slice(0, 300) }); return; }
  if (src.outcome !== "complete") return; // an explicit gap, counted by its name
  const rs = a.obj.results ?? [];
  if (rec.state === "live" && !(rs.length === 1 && rs[0].key === rec.key && rs[0].revision === rec.rev)) anomaly("find_complete_but_wrong", { slot: s.name, token: rec.token, key: rec.key, got: a.raw.slice(0, 300) });
  if (rec.state === "retired" && rs.length !== 0) anomaly("find_returns_retired", { slot: s.name, token: rec.token, got: a.raw.slice(0, 300) });
}
function newPut(s: Slot) {
  const n = ++s.puts;
  const big = rnd() < 0.03;
  const tok = token(s.i, n);
  return { writeId: `w-${tok}`, meta: { token: tok, big }, body: { source: "memory", write_id: `w-${tok}`, deadline_ms: DEADLINE, put: { content: { category: "note", summary: summaryOf({ token: tok, big }), rationale: "" } } } };
}
const pick = <T,>(l: T[]) => l[Math.floor(rnd() * l.length)];

async function step(s: Slot) {
  const r = rnd();
  if (s.unsettled.size && r < 0.6) { const [wid, u] = s.unsettled.entries().next().value!; await sendWrite(s, wid, u.body, u, true); return; }
  if (s.recs.length === 0 || (s.puts < CAP && r < 0.15) || r < 0.002) { const p = newPut(s); await sendWrite(s, p.writeId, p.body, p.meta, false); return; }
  const rec = pick(s.recs);
  if (r < 0.165 && rec.state === "live" && s.recs.indexOf(rec) % 10 === 3) { const wid = `t-${rec.token}`; await sendWrite(s, wid, { source: "memory", write_id: wid, deadline_ms: DEADLINE, retire: { key: rec.key, revision: rec.rev } }, { rec }, false); return; }
  if (r < 0.40) await find(s, rec);
  else await read(s, rec);
}
// A host that reads late: it writes a burst of lines, lets its reader stand for a while, and then takes every answer.
async function burst(s: Slot) {
  const gw = s.gw!;
  const n = 1 + Math.floor(rnd() * Number(process.env.H706_BURST_MAX ?? "120"));
  const x = rnd();
  const standMs = x < 0.5 ? rnd() * 300 : x < 0.85 ? 300 + rnd() * 3000 : DEADLINE + rnd() * 4000;
  if (gw.relayPid) stop(gw.relayPid);
  const ps: Promise<void>[] = [];
  for (let j = 0; j < n; j++) { const rec = pick(s.recs); ps.push(rnd() < 0.3 ? find(s, rec) : read(s, rec)); }
  await sleep(standMs);
  if (gw.relayPid) cont(gw.relayPid);
  bump("late.bursts"); bump("late.lines", n);
  await Promise.all(ps);
}
async function slotLoop(s: Slot) {
  while (performance.now() < tEnd) {
    if (!s.gw || s.gw.ended) {
      if (s.gw && killedGen.get(s.i) !== s.gen) { if (restartWindow()) bump("gateway_ended_at_a_restart"); else anomaly("gateway_ended_by_itself", { slot: s.name, gen: s.gen, exit: s.gw.exitCode, daemon_stopped_now: stoppedNow.has(daemonPid) }); }
      if (!(await startGateway(s))) continue;
    }
    if (s.relay && s.recs.length >= 20) await burst(s);
    else await step(s);
  }
}

const gap = (mean: number) => -Math.log(1 - rnd()) * mean;
const stand = () => { const x = rnd(); return x < 0.6 ? 1 + rnd() * 200 : x < 0.9 ? 200 + rnd() * 2800 : DEADLINE + 500 + rnd() * 3500; };
async function chaosStopDaemon() {
  while (performance.now() < tEnd) { await sleep(gap(1500)); if (performance.now() >= tEnd) break; stop(daemonPid); await sleep(stand()); cont(daemonPid); }
}
async function chaosStopGateway() {
  while (performance.now() < tEnd) {
    await sleep(gap(400));
    const s = pick(slots);
    if (!s.gw || s.gw.ended || performance.now() >= tEnd) continue;
    const pid = s.gw.pid;
    stop(pid); await sleep(stand()); cont(pid);
  }
}
// The daemon is restarted by its own command while the gateways ask. A gateway that finds its daemon lost ends, as the
// contract gives it; its host binds a new one.
let lastRestartFrom = -1e12, lastRestartTo = -1e12;
const nearRestart = () => performance.now() - lastRestartFrom < 120000 && (lastRestartTo < lastRestartFrom || performance.now() - lastRestartTo < 8000);
const restartWindow = () => performance.now() - lastRestartFrom < 60000 && (lastRestartTo < lastRestartFrom || performance.now() - lastRestartTo < 15000);
async function chaosRestartDaemon() {
  while (performance.now() < tEnd) {
    await sleep(gap(Number(process.env.H706_RESTART_GAP_MS ?? "20000")));
    if (performance.now() >= tEnd) break;
    lastRestartFrom = performance.now();
    const p = spawn([`${import.meta.dir}/daemon.sh`, root, "restart"], { stdin: "ignore", stdout: "pipe", stderr: "pipe", env: { ...process.env } as Record<string, string> });
    const [outText, code] = await Promise.all([new Response(p.stdout as any).text(), p.exited]);
    lastRestartTo = performance.now();
    let wordOf = `exit ${code}`;
    try { const j = JSON.parse(outText); wordOf = `${j.state}/${j.reason}`; } catch {}
    bump("chaos.restarts"); bump(`restart.${wordOf}`);
    appendFileSync(`${out}/restarts.jsonl`, JSON.stringify({ from: Math.round(lastRestartFrom - t00), to: Math.round(lastRestartTo - t00), answer: wordOf }) + "\n");
    if (lastRestartTo - lastRestartFrom > (maxMs["restart"]?.ms ?? 0)) maxMs["restart"] = { ms: Math.round(lastRestartTo - lastRestartFrom), at: Math.round(lastRestartFrom - t00), note: wordOf };
  }
}
async function chaosKillGateway() {
  while (performance.now() < tEnd) {
    await sleep(gap(Number(process.env.H706_KILL_GAP_MS ?? "400")));
    const s = pick(slots);
    if (!s.gw || s.gw.ended || !s.gw.handle) continue;
    killedGen.set(s.i, s.gen); bump("chaos.kills"); s.gw.kill();
  }
}
function progress(final = false) {
  const sent = slots.reduce((n, s) => n + sentOf[s.i] + (s.gw?.sent ?? 0), 0);
  const answered = slots.reduce((n, s) => n + answeredOf[s.i] + (s.gw?.answered ?? 0), 0);
  const line = { t_s: Math.round((performance.now() - t00) / 1000), sent, answered, anomalies, anomalyCount, stat, maxMs, hist, edges: EDGES.map((e) => (e === Infinity ? "inf" : e)) };
  appendFileSync(`${out}/progress.jsonl`, JSON.stringify(line) + "\n");
  if (final) writeFileSync(`${out}/summary.json`, JSON.stringify({ chaos: [...chaos], gateways: K, minutes, seed, cap: CAP, workspace: WS, deadline_ms: DEADLINE, period_us: PERIOD_US, run_us: RUN_US, ...line, twice: twiceAll, stray: strayAll, census }, null, 1) + "\n");
  console.log(`[${line.t_s}s] sent=${sent} answered=${answered} anomalies=${anomalies} ${JSON.stringify(anomalyCount)}`);
}
// A replaced gateway's counts are kept here, and its lines that came twice or under no pending id.
const sentOf: number[] = [], answeredOf: number[] = [];
const twiceAll: string[] = [], strayAll: string[] = [];
function retireCounts(s: Slot) { if (!s.gw) return; for (const p of [s.gw.pid, s.gw.relayPid]) if (p && stoppedNow.has(p)) cont(p); sentOf[s.i] += s.gw.sent; answeredOf[s.i] += s.gw.answered; twiceAll.push(...s.gw.twice.slice(0, 20)); strayAll.push(...s.gw.stray.slice(0, 20)); bump("answers_twice", s.gw.twice.length); bump("answers_stray", s.gw.stray.length); }
const census: Record<string, unknown> = {};

for (let i = 0; i < K; i++) { slots.push({ i, name: `s${i.toString(36)}`, principal: `p-${i}`, gw: null, gen: 0, recs: [], unsettled: new Map(), puts: 0, helper: null, relay: false, lastUnavailableAt: 0 }); sentOf.push(0); answeredOf.push(0); }

let daemonHelper: any = null;
const dmode = chaos.has("quota-daemon") ? "quota" : chaos.has("duty-daemon") ? "duty" : null;
if (dmode) daemonHelper = spawn([STARVE, dmode, String(PERIOD_US), String(RUN_US), String(minutes * 60 + 900), String(daemonPid)], { stdin: "ignore", stdout: "pipe", stderr: "ignore" });
const ticker = setInterval(() => progress(), 30000);
const loops: Promise<void>[] = slots.map((s) => slotLoop(s));
if (chaos.has("stop-daemon")) loops.push(chaosStopDaemon());
if (chaos.has("stop-gw")) loops.push(chaosStopGateway());
if (chaos.has("kill-gw")) loops.push(chaosKillGateway());
if (chaos.has("restart-daemon")) loops.push(chaosRestartDaemon());
await Promise.all(loops);
clearInterval(ticker);
// The unfair part is over: every end runs again.
for (const pid of [...stoppedNow.keys()]) cont(pid);
if (daemonHelper) { daemonHelper.kill("SIGTERM"); census.daemon_helper = (await new Response(daemonHelper.stdout).text()).trim(); }
for (const s of slots) if (s.helper) { try { s.helper.kill("SIGTERM"); } catch {} s.helper = null; }
chaos.clear();
progress();
const stat0 = JSON.stringify(stat);
await sleep(1500);
// Settle every write whose outcome is open, then ask for every record once: one memory for each put, none for a retired one.
let settleLeft = 0, recsAll = 0, live = 0, retired = 0, unknown = 0, okOne = 0, okZero = 0, notComplete = 0;
const wrong: unknown[] = [];
const tSettle = performance.now();
await Promise.all(slots.map(async (s) => {
  for (let tries = 0; tries < 200 && (!s.gw || s.gw.ended || s.relay); tries++) { s.relay = false; if (s.gw && !s.gw.ended) { killedGen.set(s.i, s.gen); s.gw.kill(); } await startGateway(s); }
  for (let tries = 0; tries < 100 && s.unsettled.size; tries++) { const [wid, u] = s.unsettled.entries().next().value!; await sendWrite(s, wid, u.body, u, true); }
  settleLeft += s.unsettled.size;
  for (const rec of s.recs) {
    recsAll++;
    if (rec.state === "live") live++; else if (rec.state === "retired") retired++; else unknown++;
    const a = await s.gw!.ask("find", { query: rec.token, sources: ["memory"], limit: 8, deadline_ms: DEADLINE });
    const src = a.obj?.sources?.[0];
    if (src?.outcome !== "complete") { notComplete++; continue; }
    const n = (a.obj.results ?? []).length;
    if (rec.state === "live" && n === 1 && a.obj.results[0].key === rec.key) okOne++;
    else if (rec.state === "retired" && n === 0) okZero++;
    else if (wrong.length < 50) wrong.push({ token: rec.token, state: rec.state, results: n, raw: a.raw.slice(0, 200) });
    else wrong.push(1);
  }
}));
const show = await hostCmd(root, ["workspace", "show", "--workspace", WS]);
Object.assign(census, { settle_and_census_s: Math.round((performance.now() - tSettle) / 1000), writes_left_open: settleLeft, records: recsAll, live, retired, unknown, find_one_ok: okOne, find_zero_ok: okZero, find_not_complete: notComplete, wrong_count: wrong.length, wrong: wrong.filter((w) => w !== 1), workspace_show: show.out.trim(), stat_before_census: JSON.parse(stat0) });
for (const s of slots) { retireCounts(s); if (s.gw) { const g = s.gw; s.gw = null; killedGen.set(s.i, s.gen); g.close().catch(() => {}); } }
progress(true);
await sleep(300);
process.exit(0);
