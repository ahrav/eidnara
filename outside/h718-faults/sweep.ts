// Outside seat h718: sweep of one `write` (put, correct, retire) under a daemon that is killed, or that gets an
// error, at the N-th storage call of one of its threads. Usage:
//   bun sweep.ts <room> <out.jsonl> <form> <fault> <fromN> <toN> <workers>
// fault: kill | eio | enospc | none. Each worker has a data root of its own, <room>/w<i>/d.
import { appendFileSync, mkdirSync, readFileSync, existsSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, outFile, form, faultSpec, fromN, toN, workersArg] = process.argv.slice(2);
const [fault, call = "all"] = faultSpec.split(":");
const workers = Number(workersArg ?? 8);
const nonce = Date.now().toString(36);
const WS = "ws-h718";
const traces = `${room}/traces`;
mkdirSync(traces, { recursive: true });

const storeFiles = (root: string) =>
  ["kernel/kernel.sqlite", "kernel/kernel.sqlite-wal", "kernel/kernel.sqlite-shm", "kernel/acknowledged-commits",
    "store.db", "store.db-wal", "store.db-shm"].map((f) => `${root}/eidnara/context/${f}`);

async function startDaemon(room: string, root: string) {
  const r = await run([HOST, "start", "--payload-dir", `${room}/payload`], envOf(room, root));
  let ok = false, reason = "";
  try {
    const j = JSON.parse(r.out.trim().split("\n").pop() ?? "{}");
    ok = j.ok === true;
    reason = `${j.state}/${j.reason}`;
  } catch {
    reason = `unparsed:${r.out.slice(0, 200)}|${r.err.slice(0, 200)}`;
  }
  return { ok, reason, code: r.code };
}

async function bound(room: string, root: string, session: string, tries = 40) {
  let last = "";
  for (let i = 0; i < tries; i++) {
    const g = new Gateway(envOf(room, root));
    const a = await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: WS, principal: "p-1",
      host_session: session, sources: ["memory"], operations: ["find", "read", "write"] } }, 10000);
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

const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 sweep" });

function writeLine(rid: string, handle: string, wid: string, body: Record<string, unknown>) {
  return { write: { request_id: rid, handle, source: "memory", write_id: wid, deadline_ms: 5000, ...body } };
}

/** Sends `line` until its answer is neither `unavailable` nor absent; at most `tries` sends, 300 ms apart. */
async function settled(g: Gateway, line: unknown, tries: number) {
  const seen: string[] = [];
  for (let i = 0; i < tries; i++) {
    const a = String(await g.ask(line, 9000));
    seen.push(a);
    let outcome = "";
    try { outcome = JSON.parse(a).outcome ?? ""; } catch {}
    if (outcome !== "unavailable" && a !== "TIMEOUT" && a !== "null" && a !== "NOT-SENT") break;
    if (a === "null" || a === "NOT-SENT") break;
    await sleep(300);
  }
  return seen;
}

type Row = Record<string, unknown>;

async function attach(args: string[]) {
  const p = Bun.spawn(args, { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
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
  return { p, ok, said: text.slice(0, 300) };
}

function traceTail(file: string) {
  if (!existsSync(file)) return { calls: 0, victim: "" };
  const lines = readFileSync(file, "utf8").split("\n").filter((l) => l.length > 0);
  const calls = lines.filter((l) => !l.includes("+++") && !l.includes("resumed>")).length;
  const injected = lines.filter((l) => l.includes("INJECTED"));
  const lastCall = [...lines].reverse().find((l) => !l.includes("+++") && !l.includes("resumed>")) ?? "";
  const short = (l: string) => l.replace(/^(\d+)\s+/, "t$1 ").replace(/"[^"]*"\.{0,3}/g, '""').slice(0, 230);
  return { calls, victim: short(injected[0] ?? lastCall), killed: lines.some((l) => l.includes("killed by SIGKILL")) };
}

async function waitDead(pid: number, ms: number) {
  const end = Date.now() + ms;
  while (Date.now() < end) { if (!alive(pid)) return true; await sleep(20); }
  return !alive(pid);
}

async function trial(worker: number, root: string, n: number): Promise<Row> {
  const tag = `${form}-${fault}-${call}-${n}`;
  const marker = `mk${nonce}${form[0]}${fault.slice(0, 3)}${call.slice(0, 3)}n${n}w${worker}e`;
  const row: Row = { form, fault, call, n, worker, marker };
  let pid = daemonPid(root);
  if (!pid || !alive(pid)) { row.pre_start = (await startDaemon(room, root)).reason; }
  const first = await bound(room, root, `s-${tag}-a`);
  const g1 = first.g;
  let key = "";
  let body: Record<string, unknown>;
  if (form === "put") body = { put: { content: content(`${marker} first text`) } };
  else {
    const seeds = await settled(g1, writeLine("w-seed", first.handle, `${tag}-w${worker}-${nonce}-seed`,
      { put: { content: content(`${marker} seed text`) } }), 20);
    row.seed = seeds.at(-1);
    key = JSON.parse(seeds.at(-1)!).key;
    body = form === "correct"
      ? { correct: { key, revision: 1, content: content(`${marker} corrected text`) } }
      : { retire: { key, revision: 1 } };
  }
  const writeId = `${tag}-w${worker}-${nonce}`;
  pid = daemonPid(root)!;
  const traceFile = `${traces}/${tag}.trace`;
  let strace: Awaited<ReturnType<typeof attach>> | null = null;
  if (fault !== "none") {
    const inject = fault === "kill" ? `inject=${call}:signal=SIGKILL:when=${n}`
      : fault === "eio" ? `inject=${call}:error=EIO:when=${n}`
      : `inject=${call}:error=ENOSPC:when=${n}`;
    strace = await attach([STRACE, "-f", "-y", "-p", String(pid), "-o", traceFile,
      ...storeFiles(root).flatMap((f) => ["-P", f]), "-e", inject]);
    row.attached = strace.ok;
    await sleep(150);
  }
  const t0 = Date.now();
  row.a1 = await g1.ask(writeLine("w-1", first.handle, writeId, body), 9000);
  row.a1_ms = Date.now() - t0;
  if (fault === "kill") row.reached = await waitDead(pid, 1500);
  if (strace && fault !== "kill") {
    // The tracer lets go ahead of the resends, so that one call alone met the error.
    strace.p.kill(15);
    await strace.p.exited;
    Object.assign(row, traceTail(traceFile));
    strace = null;
  }
  if (fault === "eio" || fault === "enospc") {
    // The same line once more through the same gateway and daemon, behind the failed call.
    const t1 = Date.now();
    row.a1b = await settled(g1, writeLine("w-1b", first.handle, writeId, body), 12);
    row.a1b_ms = Date.now() - t1;
  }
  if (strace) {
    if (alive(strace.p.pid)) strace.p.kill(15);
    await strace.p.exited;
    Object.assign(row, traceTail(traceFile));
  }
  row.g1_exit = await g1.close();
  row.g1_log = g1.errText.split("\n").filter((l) => l.includes('"w-1')).map((l) => l.slice(0, 160));
  row.daemon_alive = alive(pid);
  if (row.daemon_alive) { process.kill(pid, 9); await waitDead(pid, 3000); }
  const starts: string[] = [];
  for (let i = 0; i < 10; i++) {
    const s = await startDaemon(room, root);
    starts.push(s.reason);
    if (s.ok) break;
    await sleep(500);
  }
  row.restart = starts;
  const second = await bound(room, root, `s-${tag}-b`);
  row.binds2 = second.binds;
  const g2 = second.g;
  const a2 = await settled(g2, writeLine("w-2", second.handle, writeId, body), 25);
  row.a2 = a2.at(-1);
  row.a2_sends = a2.length;
  row.a3 = await g2.ask(writeLine("w-3", second.handle, writeId, body), 9000);
  let k2 = key;
  try { k2 = JSON.parse(String(row.a2)).key ?? key; } catch {}
  const read = (revision: number) => g2.ask({ read: { request_id: `r-${revision}`, handle: second.handle,
    source: "memory", key: k2, revision, deadline_ms: 5000 } }, 9000);
  if (k2) {
    row.read1 = brief(String(await read(1)));
    if (form === "correct") row.read2 = brief(String(await read(2)));
  }
  row.find = String(await g2.ask({ find: { request_id: "f-1", handle: second.handle, query: marker,
    sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 9000)).slice(0, 400);
  row.g2_exit = await g2.close();
  return row;
}

async function worker(i: number, queue: number[]) {
  const root = `${room}/w${i}/d`;
  mkdirSync(`${room}/w${i}`, { recursive: true });
  if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
  while (queue.length) {
    const n = queue.shift()!;
    let row: Row;
    try {
      row = await trial(i, root, n);
    } catch (error) {
      row = { form, fault, n, worker: i, harness_error: String(error).slice(0, 400) };
      const pid = daemonPid(root);
      if (pid && alive(pid)) { try { process.kill(pid, 9); } catch {} }
      await sleep(500);
    }
    appendFileSync(outFile, JSON.stringify(row) + "\n");
  }
  // The end: a stop, and the store's rows as SQLite reads them.
  const stop = await run([HOST, "stop"], envOf(room, root));
  const db = `${root}/eidnara/context/kernel/kernel.sqlite`;
  const q = await run(["/usr/bin/sqlite3", "-separator", "\t", db,
    "select 'row', object_id, created_commit_seq, ifnull(invalidated_commit_seq,''), cast(decision_payload as text) from decisions;" +
    "select 'integrity', * from pragma_integrity_check;" +
    "select 'commits', count(*) from commit_log; select 'receipts', count(*) from operation_receipts where producer='plugin';"], {});
  appendFileSync(`${outFile}.final-w${i}.tsv`, `stop\t${stop.out.slice(0, 120)}\n${q.out}${q.err}`);
}

const queue: number[] = [];
for (let n = Number(fromN); n <= Number(toN); n++) queue.push(n);
await Promise.all(Array.from({ length: workers }, (_, i) => worker(i, queue)));
console.log(`done ${form} ${faultSpec} ${fromN}..${toN}`);

/** A Read's answer as its outcome, its pair where it names one, and its summary. */
function brief(answer: string): string {
  try {
    const j = JSON.parse(answer);
    return JSON.stringify({ outcome: j.outcome ?? j.refusal, key: j.key, revision: j.revision, summary: j.content?.summary });
  } catch {
    return answer.slice(0, 80);
  }
}
