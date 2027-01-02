// Seat h706 (attack, load): one harness-like client of the daemon, through the plugins' own client (`HostClient`) and the
// shared-memory addon, as a Pi or OpenCode session holds one. It asks on a `context` route, lane by lane, each lane one
// request at a time, and counts every request it sent and every settlement (an answer or an error with its code).
// usage: bun run wclient.ts <root> <project> <name> <lanes> <seconds> <timeout ms> [think ms]
import { HostClient } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-client/index.ts";
const [root, project, name, lanesText, secondsText, timeoutText, thinkText] = process.argv.slice(2);
const LANES = Number(lanesText), seconds = Number(secondsText), timeoutMs = Number(timeoutText), think = Number(thinkText ?? "0");
const identity = { project_root: project, harness: "pi", session: `h706-${name}` };
const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
const out = (o: Record<string, unknown>) => console.log(JSON.stringify({ w: name, ...o }));
const stat: Record<string, number> = {};
const bump = (k: string) => { stat[k] = (stat[k] ?? 0) + 1; };
const EDGES = [1, 10, 100, 300, 1000, 2000, 5000, timeoutMs - 1, timeoutMs + 1000, Infinity];
const hist = EDGES.map(() => 0);
let sent = 0, settled = 0, connects = 0, connectFails = 0, errLines = 0, maxOkMs = 0;
let client: any = null, route: any = null, connecting = false;
const laneStart: number[] = Array.from({ length: LANES }, () => 0);
const PADS = (process.env.H706_PADS ?? "").split(",").filter(Boolean).map(Number);
const PAD_TEXT = PADS.length ? "p".repeat(Math.max(...PADS)) : "";
const tEnd = Date.now() + seconds * 1000;
async function connect() {
  if (connecting) return;
  connecting = true;
  const old = client; client = null; route = null;
  if (old) await Promise.race([old.closeAsync().catch(() => undefined), sleep(3000)]);
  while (Date.now() < tEnd) {
    const t0 = Date.now();
    try {
      const c: any = await HostClient.connect({ connectionFile: `${root}/eidnara/run/connection.json`, identity, targetKind: "tool_provider" } as any);
      const r = await c.routeOpen({ kind: "tool_provider", module_id: "context" } as any, identity as any, {} as any);
      client = c; route = r; connects++;
      out({ ev: "connected", t: Date.now(), ms: Date.now() - t0, n: connects });
      break;
    } catch (e: any) {
      connectFails++;
      if (errLines++ < 400) out({ ev: "connect_failed", t0, t1: Date.now(), key: `${e?.name}:${e?.kind ?? ""}:${e?.code ?? ""}`, msg: String(e?.message).slice(0, 200) });
      await sleep(200);
    }
  }
  connecting = false;
}
async function lane(l: number) {
  let n = 0, bad = 0;
  while (Date.now() < tEnd) {
    const c = client, r = route;
    if (!c) { await sleep(20); continue; }
    const method = process.env.H706_METHOD ?? ((n++ + l) % 2 === 0 ? "session.status" : "kernel.read");
    const pad = PADS.length ? PADS[Math.floor(Math.random() * PADS.length)] : 0;
    const body: Record<string, unknown> = method === "session.status" ? { method } : { method, surface: "explicit_search", gated: false };
    if (pad) body.pad = PAD_TEXT.slice(0, pad);
    const t0 = Date.now();
    laneStart[l] = t0; sent++;
    try {
      const a: any = await c.request(r, { session_id: identity.session, project_root: project, ...body } as any, { timeoutMs } as any);
      const ms = Date.now() - t0;
      settled++; laneStart[l] = 0; bad = 0;
      hist[EDGES.findIndex((e) => ms < e)]++;
      if (ms > maxOkMs) maxOkMs = ms;
      const ok = method === "session.status" ? a && typeof a === "object" && "epochs" in a : Array.isArray(a?.rows);
      bump(ok ? `ok.${method}` : `WRONG_SHAPE.${method}`);
      if (!ok) out({ ev: "wrong", method, got: JSON.stringify(a).slice(0, 300) });
    } catch (e: any) {
      const t1 = Date.now();
      settled++; laneStart[l] = 0; bad++;
      hist[EDGES.findIndex((x) => t1 - t0 < x)]++;
      const key = `${e?.name}:${e?.kind ?? ""}:${e?.code ?? ""}`;
      if (pad >= 1048576 && e?.code === "invalid_params") { bump("ok.refused_over_1MiB"); bad = 0; if (think) await sleep(think); continue; }
      bump(`err.${key}`);
      if (errLines++ < 400) out({ ev: "err", lane: l, method, t0, t1, ms: t1 - t0, key, msg: String(e?.message).slice(0, 200) });
      if (e?.code === "memory_cap" || e?.code === "server_busy") bad = 0;
      if (client === c && (e?.code === "generation_retired" || (e?.kind === "not_sent" && e?.code !== "memory_cap") || (bad >= 3 && e?.code === "deadline_expired"))) void connect();
      await sleep(5);
    }
    if (think) await sleep(think);
  }
}
await connect();
const tick = setInterval(() => {
  const now = Date.now();
  const oldest = Math.max(0, ...laneStart.map((t) => (t ? now - t : 0)));
  out({ ev: "tick", t: now, sent, settled, connects, connectFails, oldest_in_flight_ms: oldest, max_ok_ms: maxOkMs, stat, hist });
}, 1000);
await Promise.all(Array.from({ length: LANES }, (_, l) => lane(l)));
clearInterval(tick);
out({ ev: "end", t: Date.now(), sent, settled, connects, connectFails, max_ok_ms: maxOkMs, stat, hist, edges: EDGES.map((e) => (e === Infinity ? "inf" : e)) });
if (client) await Promise.race([client.closeAsync().catch(() => undefined), sleep(3000)]);
process.exit(0);
