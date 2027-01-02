// Outside seat h718: two more arms of one `write` under a fault.
//   gateway: the gateway that sent the write is ended by SIGKILL while the daemon stands held at its N-th call of one
//            kind, and the same line goes out through a second gateway that was bound before, while the daemon still holds.
//   tools:   the tool mode's `memory_write` while the daemon is ended by SIGKILL at its N-th call of one kind; the
//            README's sentences of "A lost daemon" are read off the call's result and the server's exit.
// usage: bun arms.ts <room> <out.jsonl> <arm> <form> <call> <fromN> <toN> <workers>
import { appendFileSync, mkdirSync, readFileSync, existsSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, outFile, arm, form, call, fromN, toN, workersArg] = process.argv.slice(2);
const workers = Number(workersArg ?? 8);
const nonce = Date.now().toString(36);
const WS = "ws-h718";
const traces = `${room}/traces`;
mkdirSync(traces, { recursive: true });
type Row = Record<string, unknown>;

const storeFiles = (root: string) =>
  ["kernel/kernel.sqlite", "kernel/kernel.sqlite-wal", "kernel/kernel.sqlite-shm", "kernel/acknowledged-commits",
    "store.db", "store.db-wal", "store.db-shm"].map((f) => `${root}/eidnara/context/${f}`);

async function startDaemon(root: string) {
  const r = await run([HOST, "start", "--payload-dir", `${room}/payload`], envOf(room, root));
  try {
    const j = JSON.parse(r.out.trim().split("\n").pop() ?? "{}");
    return { ok: j.ok === true, reason: `${j.state}/${j.reason}` };
  } catch {
    return { ok: false, reason: `unparsed:${r.out.slice(0, 160)}|${r.err.slice(0, 160)}` };
  }
}

const bindOf = (session: string) => ({ request_id: "launch", versions: [2], workspace: WS, principal: "p-1",
  host_session: session, sources: ["memory"], operations: ["find", "read", "write"] });

async function bound(root: string, session: string, tries = 40) {
  let last = "";
  for (let i = 0; i < tries; i++) {
    const g = new Gateway(envOf(room, root));
    const a = await g.ask({ bind: bindOf(session) }, 10000);
    last = String(a);
    try {
      const j = JSON.parse(String(a));
      if (typeof j.handle === "string") return { g, handle: j.handle as string, binds: i + 1 };
    } catch {}
    await g.close();
    await sleep(250);
  }
  throw new Error(`no bind under ${root}: ${last}`);
}

const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 arms" });
const writeLine = (rid: string, handle: string, wid: string, body: Record<string, unknown>) =>
  ({ write: { request_id: rid, handle, source: "memory", write_id: wid, deadline_ms: 5000, ...body } });

async function settled(ask: (i: number) => Promise<string>, tries: number) {
  const seen: string[] = [];
  for (let i = 0; i < tries; i++) {
    const a = await ask(i);
    seen.push(a);
    if (!a.includes('"unavailable"') && a !== "TIMEOUT") break;
    if (a === "null" || a === "NOT-SENT") break;
    await sleep(300);
  }
  return seen;
}

async function attach(pid: number, root: string, traceFile: string, inject: string) {
  const p = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", traceFile,
    ...storeFiles(root).flatMap((f) => ["-P", f]), "-e", inject], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
  const reader = (p.stderr as ReadableStream<Uint8Array>).getReader();
  const dec = new TextDecoder();
  let text = "";
  const deadline = Date.now() + 10000;
  let ok = false;
  while (Date.now() < deadline) {
    const { value, done } = await reader.read();
    if (done) break;
    text += dec.decode(value);
    if (text.includes("attached")) { ok = true; break; }
  }
  void (async () => { try { while (!(await reader.read()).done) {} } catch {} })();
  return { p, ok };
}

function traceTail(file: string) {
  if (!existsSync(file)) return { calls: 0, victim: "" };
  const lines = readFileSync(file, "utf8").split("\n").filter((l) => l.length > 0);
  const real = lines.filter((l) => !l.includes("+++") && !l.includes("resumed>"));
  const marked = lines.filter((l) => l.includes("INJECTED") || l.includes("DELAYED"));
  const short = (l: string) => l.replace(/^(\d+)\s+/, "t$1 ").replace(/"[^"]*"\.{0,3}/g, '""')
    .replace(/\/data\/tsw\/tmp\/[^/]+\/[^/]+\/d\/eidnara\/context\//g, "").slice(0, 200);
  return { calls: real.length, victim: short(marked[0] ?? real.at(-1) ?? ""), killed: lines.some((l) => l.includes("killed by SIGKILL")) };
}

async function waitDead(pid: number, ms: number) {
  const end = Date.now() + ms;
  while (Date.now() < end) { if (!alive(pid)) return true; await sleep(20); }
  return !alive(pid);
}

function brief(answer: string): string {
  try {
    const j = JSON.parse(answer);
    return JSON.stringify({ outcome: j.outcome ?? j.refusal, key: j.key, revision: j.revision, summary: j.content?.summary });
  } catch {
    return answer.slice(0, 80);
  }
}

async function gatewayTrial(worker: number, root: string, n: number): Promise<Row> {
  const tag = `g-${form}-${call}-${n}`;
  const marker = `mk${nonce}g${form[0]}${call.slice(0, 3)}n${n}w${worker}e`;
  const row: Row = { arm, form, call, n, worker, marker };
  let pid = daemonPid(root);
  if (!pid || !alive(pid)) row.pre_start = (await startDaemon(root)).reason;
  pid = daemonPid(root)!;
  const first = await bound(root, `s-${tag}-a`);
  const second = await bound(root, `s-${tag}-b`);
  const [g1, g2] = [first.g, second.g];
  let key = "";
  let body: Record<string, unknown> = { put: { content: content(`${marker} first text`) } };
  if (form !== "put") {
    const seed = String(await g1.ask(writeLine("w-seed", first.handle, `${tag}-w${worker}-${nonce}-seed`,
      { put: { content: content(`${marker} seed text`) } }), 9000));
    row.seed = brief(seed);
    key = JSON.parse(seed).key;
    body = form === "correct" ? { correct: { key, revision: 1, content: content(`${marker} corrected text`) } }
      : { retire: { key, revision: 1 } };
  }
  const writeId = `${tag}-w${worker}-${nonce}`;
  const traceFile = `${traces}/${tag}-${nonce}.trace`;
  const strace = await attach(pid, root, traceFile, `inject=${call}:delay_enter=600000:when=${n}`);
  row.attached = strace.ok;
  await sleep(150);
  const t0 = Date.now();
  g1.send(writeLine("w-1", first.handle, writeId, body));
  row.a1 = await g1.next(120);
  g1.proc.kill(9);
  await g1.proc.exited;
  row.g1_signal = g1.proc.signalCode;
  // The same line through the gateway that was bound before, while the daemon holds where it holds.
  const a2 = await settled((i) => g2.ask(writeLine(`w-2-${i}`, second.handle, writeId, body), 9000).then(String), 25);
  row.a2 = a2.at(-1);
  row.a2_sends = a2.length;
  row.a2_ms = Date.now() - t0;
  row.a3 = String(await g2.ask(writeLine("w-3", second.handle, writeId, body), 9000));
  strace.p.kill(15);
  await strace.p.exited;
  Object.assign(row, traceTail(traceFile));
  let k2 = key;
  try { k2 = JSON.parse(String(row.a2)).key ?? key; } catch {}
  const read = (revision: number) => g2.ask({ read: { request_id: `r-${revision}`, handle: second.handle,
    source: "memory", key: k2, revision, deadline_ms: 5000 } }, 9000);
  if (k2) {
    row.read1 = brief(String(await read(1)));
    if (form === "correct") row.read2 = brief(String(await read(2)));
  }
  row.find = String(await g2.ask({ find: { request_id: "f-1", handle: second.handle, query: marker,
    sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 9000)).slice(0, 700);
  row.g2_exit = await g2.close();
  row.daemon_alive = alive(pid);
  return row;
}

/** The parts of a tool call's result that the README's sentences are read from. */
function toolBrief(line: string | null): Record<string, unknown> {
  try {
    const j = JSON.parse(String(line));
    const blocks = (j.result?.content ?? []) as { text?: string }[];
    const first = JSON.parse(blocks[0]?.text ?? "{}");
    return { outcome: first.outcome ?? first.refusal, key: first.key, revision: first.revision,
      summary: first.content?.summary, results: Array.isArray(first.results) ? first.results.length : undefined,
      isError: j.result?.isError, error: j.error?.message,
      second: (blocks[1]?.text ?? "").slice(0, 420) };
  } catch {
    return { raw: String(line).slice(0, 200) };
  }
}

const toolCall = (id: number, name: string, args: Record<string, unknown>) =>
  ({ jsonrpc: "2.0", id, method: "tools/call", params: { name, arguments: args } });

async function server(root: string, session: string) {
  const s = new Gateway(envOf(room, root), ["--tools", JSON.stringify(bindOf(session))]);
  const init = await s.ask({ jsonrpc: "2.0", id: 1, method: "initialize",
    params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h718", version: "1" } } }, 10000);
  s.send({ jsonrpc: "2.0", method: "notifications/initialized" });
  return { s, ok: String(init).includes('"result"') };
}

async function toolTrial(worker: number, root: string, n: number): Promise<Row> {
  const tag = `t-${form}-${call}-${n}`;
  const marker = `mk${nonce}t${form[0]}${call.slice(0, 3)}n${n}w${worker}e`;
  const row: Row = { arm, form, call, n, worker, marker };
  let pid = daemonPid(root);
  if (!pid || !alive(pid)) row.pre_start = (await startDaemon(root)).reason;
  pid = daemonPid(root)!;
  const first = await server(root, `s-${tag}-a`);
  const s1 = first.s;
  let key = "";
  let body: Record<string, unknown> = { put: { content: content(`${marker} first text`) } };
  if (form !== "put") {
    const seed = toolBrief(await s1.ask(toolCall(5, "memory_write", { source: "memory",
      write_id: `${tag}-w${worker}-${nonce}-seed`, put: { content: content(`${marker} seed text`) } }), 9000));
    row.seed = seed.outcome;
    key = String(seed.key);
    body = form === "correct" ? { correct: { key, revision: 1, content: content(`${marker} corrected text`) } }
      : { retire: { key, revision: 1 } };
  }
  const writeId = `${tag}-w${worker}-${nonce}`;
  const args = { source: "memory", write_id: writeId, ...body };
  const traceFile = `${traces}/${tag}-${nonce}.trace`;
  const strace = await attach(pid, root, traceFile, `inject=${call}:signal=SIGKILL:when=${n}`);
  await sleep(150);
  const t0 = Date.now();
  const r1 = toolBrief(await s1.ask(toolCall(10, "memory_write", args), 9000));
  row.r1 = r1;
  row.r1_ms = Date.now() - t0;
  row.reached = await waitDead(pid, 1500);
  // "ends with status 1": the server's own end, with its input still open.
  const own = await Promise.race([s1.proc.exited, sleep(3000).then(() => "STILL-RUNS")]);
  row.s1_own_exit = own;
  if (own === "STILL-RUNS") row.s1_exit = await s1.close();
  if (alive(strace.p.pid)) strace.p.kill(15);
  await strace.p.exited;
  Object.assign(row, traceTail(traceFile));
  row.daemon_alive = alive(pid);
  if (row.daemon_alive) { process.kill(pid, 9); await waitDead(pid, 3000); }
  const starts: string[] = [];
  for (let i = 0; i < 10; i++) {
    const s = await startDaemon(root);
    starts.push(s.reason);
    if (s.ok) break;
    await sleep(500);
  }
  row.restart = starts;
  const second = await server(root, `s-${tag}-b`);
  const s2 = second.s;
  const r2 = await settled(async (i) => JSON.stringify(toolBrief(await s2.ask(toolCall(20 + i, "memory_write", args), 9000))), 25);
  row.r2 = JSON.parse(r2.at(-1)!);
  row.r2_sends = r2.length;
  row.r3 = toolBrief(await s2.ask(toolCall(60, "memory_write", args), 9000));
  const k2 = String((row.r2 as Record<string, unknown>).key ?? key);
  if (k2 !== "undefined" && k2 !== "") {
    row.read1 = toolBrief(await s2.ask(toolCall(70, "memory_read", { source: "memory", key: k2, revision: 1 }), 9000)).outcome;
    if (form === "correct") row.read2 = toolBrief(await s2.ask(toolCall(71, "memory_read", { source: "memory", key: k2, revision: 2 }), 9000)).outcome;
  }
  row.find = toolBrief(await s2.ask(toolCall(80, "memory_find", { query: marker, sources: ["memory"], limit: 8 }), 9000)).results;
  row.s2_exit = await s2.close();
  return row;
}

async function stopTrial(worker: number, root: string, n: number): Promise<Row> {
  const how = process.env.H718_STOP ?? "stop";
  const tag = `s-${how}-${form}-${call}-${n}`;
  const marker = `mk${nonce}s${how.slice(0, 2)}${form[0]}${call.slice(0, 3)}n${n}w${worker}e`;
  const row: Row = { arm, how, form, call, n, worker, marker };
  let pid = daemonPid(root);
  if (!pid || !alive(pid)) row.pre_start = (await startDaemon(root)).reason;
  pid = daemonPid(root)!;
  const first = await bound(root, `s-${tag}-a`);
  const g1 = first.g;
  let key = "";
  let body: Record<string, unknown> = { put: { content: content(`${marker} first text`) } };
  if (form !== "put") {
    const seed = String(await g1.ask(writeLine("w-seed", first.handle, `${tag}-w${worker}-${nonce}-seed`,
      { put: { content: content(`${marker} seed text`) } }), 9000));
    row.seed = brief(seed);
    key = JSON.parse(seed).key;
    body = form === "correct" ? { correct: { key, revision: 1, content: content(`${marker} corrected text`) } }
      : { retire: { key, revision: 1 } };
  }
  const writeId = `${tag}-w${worker}-${nonce}`;
  const traceFile = `${traces}/${tag}-${nonce}.trace`;
  const strace = await attach(pid, root, traceFile, `inject=${call}:delay_enter=600000:when=${n}`);
  await sleep(150);
  const t0 = Date.now();
  g1.send(writeLine("w-1", first.handle, writeId, body));
  await sleep(100);
  if (how === "term") {
    try { process.kill(pid, "SIGTERM"); } catch {}
    row.act = "SIGTERM sent";
  } else {
    const args = how === "restart" ? [HOST, "restart", "--payload-dir", `${room}/payload`] : [HOST, "stop"];
    const r = await run(args, envOf(room, root), 60000);
    try {
      const j = JSON.parse(r.out.trim().split("\n").pop() ?? "{}");
      row.act = `${j.command}:${j.ok}:${j.state}/${j.reason}`;
    } catch { row.act = `unparsed:${r.out.slice(0, 120)}|${r.err.slice(0, 160)}`; }
  }
  row.act_ms = Date.now() - t0;
  row.a1 = await g1.next(9000);
  row.a1_ms = Date.now() - t0;
  row.g1_exit = await g1.close();
  if (alive(strace.p.pid)) strace.p.kill(15);
  await strace.p.exited;
  Object.assign(row, traceTail(traceFile));
  row.old_daemon_dead = await waitDead(pid, 8000);
  const starts: string[] = [];
  for (let i = 0; i < 10; i++) {
    const now = daemonPid(root);
    if (now && now !== pid && alive(now)) { starts.push("runs-already"); break; }
    const s = await startDaemon(root);
    starts.push(s.reason);
    if (s.ok) break;
    await sleep(500);
  }
  row.restart = starts;
  const second = await bound(root, `s-${tag}-b`);
  const g2 = second.g;
  const a2 = await settled((i) => g2.ask(writeLine(`w-2-${i}`, second.handle, writeId, body), 9000).then(String), 25);
  row.a2 = a2.at(-1);
  row.a2_sends = a2.length;
  row.a3 = String(await g2.ask(writeLine("w-3", second.handle, writeId, body), 9000));
  let k2 = key;
  try { k2 = JSON.parse(String(row.a2)).key ?? key; } catch {}
  const read = (revision: number) => g2.ask({ read: { request_id: `r-${revision}`, handle: second.handle,
    source: "memory", key: k2, revision, deadline_ms: 5000 } }, 9000);
  if (k2) {
    row.read1 = brief(String(await read(1)));
    if (form === "correct") row.read2 = brief(String(await read(2)));
  }
  row.find = String(await g2.ask({ find: { request_id: "f-1", handle: second.handle, query: marker,
    sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 9000)).slice(0, 700);
  row.g2_exit = await g2.close();
  return row;
}

async function worker(i: number, queue: number[]) {
  const root = `${room}/${arm[0]}${arm === "stop" ? (process.env.H718_STOP ?? "stop")[0] : ""}${i}/d`;
  mkdirSync(root.slice(0, -2), { recursive: true });
  if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
  while (queue.length) {
    const n = queue.shift()!;
    let row: Row;
    try {
      row = arm === "gateway" ? await gatewayTrial(i, root, n) : arm === "stop" ? await stopTrial(i, root, n) : await toolTrial(i, root, n);
    } catch (error) {
      row = { arm, form, call, n, worker: i, harness_error: String(error).slice(0, 400) };
      const pid = daemonPid(root);
      if (pid && alive(pid)) { try { process.kill(pid, 9); } catch {} }
      await sleep(500);
    }
    appendFileSync(outFile, JSON.stringify(row) + "\n");
  }
  const stop = await run([HOST, "stop"], envOf(room, root));
  const db = `${root}/eidnara/context/kernel/kernel.sqlite`;
  const q = await run(["/usr/bin/sqlite3", "-separator", "\t", db,
    "select 'row', object_id, created_commit_seq, ifnull(invalidated_commit_seq,''), cast(decision_payload as text) from decisions;" +
    "select 'integrity', * from pragma_integrity_check;"], {});
  appendFileSync(`${outFile}.final-w${i}.tsv`, `stop\t${stop.out.slice(0, 120)}\n${q.out}${q.err}`);
}

const queue: number[] = [];
for (let n = Number(fromN); n <= Number(toN); n++) queue.push(n);
await Promise.all(Array.from({ length: workers }, (_, i) => worker(i, queue)));
console.log(`done ${arm} ${form} ${call} ${fromN}..${toN}`);
