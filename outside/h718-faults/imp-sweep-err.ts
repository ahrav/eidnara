// Outside seat h718: `eidnara-host workspace import` of one exported file while the daemon is ended by SIGKILL at the
// N-th call of one kind; the daemon is started anew and the same command is run again until it says `done`.
// usage: bun imp-sweep.ts <room> <name> <out.jsonl> <call> <fromN> <toN> <step> <workers>
import { appendFileSync, mkdirSync, existsSync, readFileSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, name, outFile, call, fromN, toN, stepArg, workersArg] = process.argv.slice(2);
const file = `${room}/${name}/export.jsonl`;
const nonce = Date.now().toString(36);
type Row = Record<string, unknown>;
const storeFiles = (root: string) =>
  ["kernel/kernel.sqlite", "kernel/kernel.sqlite-wal", "kernel/kernel.sqlite-shm", "kernel/acknowledged-commits",
    "store.db", "store.db-wal", "store.db-shm"].map((f) => `${root}/eidnara/context/${f}`);
const startDaemon = async (root: string) => (await run([HOST, "start", "--payload-dir", `${room}/payload`], envOf(room, root))).out.includes('"ok":true');
const brief = (r: { code: number | null; out: string; err: string }) => {
  let state = "";
  try { const j = JSON.parse(r.out.trim().split("\n")[0]); state = `${j.state} records ${j.records} revisions ${j.revisions}`; } catch { state = r.out.trim().slice(0, 80); }
  return `exit ${r.code} | ${state} | ${r.err.trim().replace(/; data root:.*$/, "").slice(0, 170)}`;
};
async function waitDead(pid: number, ms: number) { const end = Date.now() + ms; while (Date.now() < end) { if (!alive(pid)) return true; await sleep(20); } return !alive(pid); }

async function trial(worker: number, root: string, n: number): Promise<Row> {
  const ws = `ws-dst-${call}-${n}-${nonce}`;
  const row: Row = { arm: "import", call, n, worker, ws };
  let pid = daemonPid(root);
  if (!pid || !alive(pid)) await startDaemon(root);
  pid = daemonPid(root)!;
  const env = envOf(room, root);
  const cmd = [HOST, "workspace", "import", "--workspace", ws, "--operator", "op-1", "--from", file, "--principal", "p-1=p-1"];
  const traceFile = `${room}/traces/imp-${call}-${n}-${nonce}.trace`;
  const strace = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", traceFile, ...storeFiles(root).flatMap((f) => ["-P", f]),
    "-e", `inject=${call}:${process.env.H718_IMP_FAULT ?? "signal=SIGKILL"}:when=${n}`], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
  await sleep(450);
  row.first = brief(await run(cmd, env, 30000));
  row.reached = await waitDead(pid, 1500);
  if (alive(strace.pid)) strace.kill(15);
  await Promise.race([strace.exited, sleep(3000)]);
  if (alive(strace.pid)) strace.kill(9);
  if (alive(pid)) { process.kill(pid, 9); await waitDead(pid, 3000); }
  row.start = await startDaemon(root);
  for (let i = 0; i < 30; i++) {
    const between = await run([HOST, "workspace", "show", "--workspace", ws], env);
    row.between = between.out.trim().split("\n")[0]?.slice(0, 40);
    if (row.between) break;
    row.between_err = between.err.trim().slice(0, 120);
    await sleep(150);
  }
  const traced = existsSync(traceFile) ? readFileSync(traceFile, "utf8").split("\n").filter((l) => l.includes("= ?")) : [];
  row.victim = (traced.at(-1) ?? "").replace(/"[^"]*"\.{0,3}/g, '""').replace(root, "").slice(0, 120);
  const again: string[] = [];
  for (let i = 0; i < 4; i++) {
    const a = brief(await run(cmd, env, 30000));
    again.push(a);
    if (a.includes("| done ")) break;
    await sleep(400);
  }
  row.again = again;
  const show = await run([HOST, "workspace", "show", "--workspace", ws], env);
  row.show = show.out.trim().split("\n")[0]?.slice(0, 80);
  // What a host then reads: a corrected record, a retired one, a plain one.
  const g = new Gateway(env);
  try {
    const handle = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: ws, principal: "p-1",
      host_session: `s-${nonce}-${n}`, sources: ["memory"], operations: ["find", "read", "write"] } }, 10000))).handle;
    const found: string[] = [];
    for (const word of ["impmark7e", "impmark4e", "impmark0e", "impmark"]) {
      const f = JSON.parse(String(await g.ask({ find: { request_id: "f", handle, query: word, sources: ["memory"], limit: 32, deadline_ms: 5000 } }, 9000)));
      found.push(`${word}:${f.results.length}`);
      if (word === "impmark7e" && f.results[0]) {
        const r = JSON.parse(String(await g.ask({ read: { request_id: "r", handle, source: "memory", key: f.results[0].key, revision: f.results[0].revision, deadline_ms: 5000 } }, 9000)));
        found.push(`read7:${r.outcome}:rev${r.revision}:${String(r.content?.summary).slice(10, 24)}`);
      }
    }
    row.found = found.join(" ");
  } catch (error) { row.found = `error ${String(error).slice(0, 120)}`; }
  await g.close();
  return row;
}

async function worker(i: number, queue: number[]) {
  const root = `${room}/${name}/i${i}/d`;
  mkdirSync(`${room}/${name}/i${i}`, { recursive: true });
  if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
  while (queue.length) {
    const n = queue.shift()!;
    let row: Row;
    try { row = await trial(i, root, n); } catch (error) { row = { arm: "import", call, n, worker: i, harness_error: String(error).slice(0, 300) }; }
    appendFileSync(outFile, JSON.stringify(row) + "\n");
  }
  await run([HOST, "stop"], envOf(room, root));
  const q = await run(["/usr/bin/sqlite3", "-separator", "\t", `${root}/eidnara/context/kernel/kernel.sqlite`,
    "select 'scope', scope_id, count(*), sum(invalidated_commit_seq is null) from decisions group by scope_id; select 'integrity', * from pragma_integrity_check;"], {});
  appendFileSync(`${outFile}.final-i${i}.tsv`, q.out + q.err);
}
const queue: number[] = [];
for (let n = Number(fromN); n <= Number(toN); n += Number(stepArg)) queue.push(n);
await Promise.all(Array.from({ length: Number(workersArg) }, (_, i) => worker(i, queue)));
console.log(`done import ${call} ${fromN}..${toN} step ${stepArg}`);
