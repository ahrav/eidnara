// Outside seat h718: the daemon's new start behind a kill is itself cut by SIGKILL at the N-th call of one kind
// (of whichever process of the start reaches it first: the `start` command or the daemon it launches), and the write
// that was answered before is sent again behind the next, whole start.
// usage: bun startkill.ts <room> <out.jsonl> <call> <fromN> <toN> <workers>
import { appendFileSync, mkdirSync, readFileSync, existsSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, outFile, call, fromN, toN, workersArg] = process.argv.slice(2);
const workers = Number(workersArg ?? 8);
const nonce = Date.now().toString(36);
const traces = `${room}/traces`;
mkdirSync(traces, { recursive: true });
type Row = Record<string, unknown>;

const startArgs = [HOST, "start", "--payload-dir", `${room}/payload`];
async function startDaemon(root: string) {
  const r = await run(startArgs, envOf(room, root));
  try {
    const j = JSON.parse(r.out.trim().split("\n").pop() ?? "{}");
    return { ok: j.ok === true, reason: `${j.state}/${j.reason}`, err: r.err.slice(0, 200) };
  } catch {
    return { ok: false, reason: `unparsed:${r.out.slice(0, 160)}|${r.err.slice(0, 200)}`, err: "" };
  }
}
async function bound(root: string, session: string, tries = 40) {
  let last = "";
  for (let i = 0; i < tries; i++) {
    const g = new Gateway(envOf(room, root));
    const a = await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-h718", principal: "p-1",
      host_session: session, sources: ["memory"], operations: ["find", "read", "write"] } }, 10000);
    last = String(a);
    try {
      const j = JSON.parse(String(a));
      if (typeof j.handle === "string") return { g, handle: j.handle as string, binds: i + 1 };
    } catch {}
    await g.close();
    await sleep(250);
  }
  throw new Error(`no bind under ${root}: ${last.slice(0, 200)}`);
}
const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 start" });
const writeLine = (rid: string, handle: string, wid: string, body: Record<string, unknown>) =>
  ({ write: { request_id: rid, handle, source: "memory", write_id: wid, deadline_ms: 5000, ...body } });
async function waitDead(pid: number, ms: number) {
  const end = Date.now() + ms;
  while (Date.now() < end) { if (!alive(pid)) return true; await sleep(20); }
  return !alive(pid);
}

async function trial(worker: number, root: string, n: number): Promise<Row> {
  const tag = `k-${call}-${n}`;
  const marker = `mk${nonce}k${call.slice(0, 3)}n${n}w${worker}e`;
  const row: Row = { arm: "startkill", call, n, worker, marker };
  let pid = daemonPid(root);
  if (!pid || !alive(pid)) row.pre_start = (await startDaemon(root)).reason;
  pid = daemonPid(root)!;
  const first = await bound(root, `s-${tag}-a`);
  const body = { put: { content: content(`${marker} first text`) } };
  const writeId = `${tag}-w${worker}-${nonce}`;
  row.a1 = String(await first.g.ask(writeLine("w-1", first.handle, writeId, body), 9000));
  await first.g.close();
  process.kill(pid, 9);
  await waitDead(pid, 3000);
  // The start that is cut.
  const traceFile = `${traces}/${tag}-${nonce}.trace`;
  const cut = await run([STRACE, "-f", "-y", "-o", traceFile, "-e", `trace=${call}`, "-e", `inject=${call}:signal=SIGKILL:when=${n}`, ...startArgs],
    envOf(room, root), 6000);
  row.cut_start = (cut.out.trim().split("\n").pop() ?? "").replace(/^.*"ok":/, "ok:").slice(0, 90) || `none|${cut.err.slice(0, 120)}`;
  const lines = existsSync(traceFile) ? readFileSync(traceFile, "utf8").split("\n").filter((l) => l.length > 0) : [];
  const killedAt = lines.findIndex((l) => l.includes("killed by SIGKILL"));
  row.cut_reached = killedAt >= 0;
  const victim = killedAt > 0 ? [...lines.slice(0, killedAt)].reverse().find((l) => l.includes("= ?")) ?? lines[killedAt - 1] : "";
  row.victim = victim.replace(/"[^"]*"\.{0,3}/g, '""').replace(/\/data\/tsw\/tmp\/[^/]+\/[^/]+\/d\//g, "").slice(0, 170);
  // A daemon that the cut start left running is ended too: the case is a machine that went down inside a start.
  const left = daemonPid(root);
  if (left && alive(left)) { row.left_running = true; process.kill(left, 9); await waitDead(left, 3000); }
  const starts: string[] = [];
  for (let i = 0; i < 6; i++) {
    const s = await startDaemon(root);
    starts.push(s.ok ? s.reason : `${s.reason}|${s.err.slice(0, 120)}`);
    if (s.ok) break;
    await sleep(700);
  }
  row.next_starts = starts;
  try {
    const second = await bound(root, `s-${tag}-b`, 12);
    row.a2 = String(await second.g.ask(writeLine("w-2", second.handle, writeId, body), 9000));
    row.fresh = String(await second.g.ask(writeLine("w-f", second.handle, `${writeId}-fresh`, { put: { content: content(`${marker} fresh text`) } }), 9000));
    const find = String(await second.g.ask({ find: { request_id: "f-1", handle: second.handle, query: marker,
      sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 9000));
    try { row.find = JSON.parse(find).results.length; } catch { row.find = find.slice(0, 100); }
    await second.g.close();
  } catch (error) {
    row.bind_error = String(error).slice(0, 300);
  }
  return row;
}

async function worker(i: number, queue: number[]) {
  const root = `${room}/k${i}/d`;
  mkdirSync(`${room}/k${i}`, { recursive: true });
  if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
  while (queue.length) {
    const n = queue.shift()!;
    let row: Row;
    try { row = await trial(i, root, n); } catch (error) {
      row = { arm: "startkill", call, n, worker: i, harness_error: String(error).slice(0, 400) };
      const pid = daemonPid(root);
      if (pid && alive(pid)) { try { process.kill(pid, 9); } catch {} }
      await sleep(500);
    }
    appendFileSync(outFile, JSON.stringify(row) + "\n");
  }
  await run([HOST, "stop"], envOf(room, root));
}
const queue: number[] = [];
for (let n = Number(fromN); n <= Number(toN); n++) queue.push(n);
await Promise.all(Array.from({ length: workers }, (_, i) => worker(i, queue)));
console.log(`done startkill ${call} ${fromN}..${toN}`);
