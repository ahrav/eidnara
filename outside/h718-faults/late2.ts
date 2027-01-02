// Outside seat h718: a `write` whose commit meets one EIO at the log's sync is answered `unavailable` and is not sent
// again; the daemon then ends (SIGKILL, SIGTERM or the product's stop) and starts anew. Does the write stand?
// usage: bun late.ts <room> <name> <form> <end: kill|term|stop|none> <between: none|put|find>
import { mkdirSync, existsSync, readFileSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, name, form, end, between] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const env = envOf(room, root);
const out: Record<string, unknown> = { form, end, between };
const nonce = Date.now().toString(36);
const marker = `lt${nonce}`;
const start = async () => (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.slice(60, 110);
let pid = daemonPid(root);
if (!pid || !alive(pid)) await start();
pid = daemonPid(root)!;
const bind = (session: string) => ({ bind: { request_id: "b-1", versions: [2], workspace: "ws-h718", principal: "p-1",
  host_session: session, sources: ["memory"], operations: ["find", "read", "write"] } });
const g = new Gateway(env);
const handle = JSON.parse(String(await g.ask(bind(`s-${nonce}`)))).handle as string;
const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 late" });
const line = (h: string, rid: string, wid: string, body: Record<string, unknown>) =>
  ({ write: { request_id: rid, handle: h, source: "memory", write_id: wid, deadline_ms: 5000, ...body } });
let body: Record<string, unknown> = { put: { content: content(`${marker} first text`) } };
let key = "";
if (form !== "put") {
  const seed = JSON.parse(String(await g.ask(line(handle, "w-seed", `${marker}-seed`, { put: { content: content(`${marker} seed text`) } }))));
  key = seed.key;
  body = form === "correct" ? { correct: { key, revision: 1, content: content(`${marker} corrected text`) } } : { retire: { key, revision: 1 } };
}
const wal = `${root}/eidnara/context/kernel/kernel.sqlite-wal`;
const trace = `${room}/${name}/late-${nonce}.trace`;
const strace = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", trace, "-P", wal, "-P", `${root}/eidnara/context/kernel/acknowledged-commits`, "-e", `inject=${process.env.H718_INJECT ?? "fsync:error=EIO:when=1"}`],
  { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
await sleep(700);
out.a1 = await g.ask(line(handle, "w-1", `${marker}-w`, body), 9000);
strace.kill(15);
await strace.exited;
out.injected = readFileSync(trace, "utf8").split("\n").filter((l) => l.includes("INJECTED")).length;
if (between === "put") out.between = await g.ask(line(handle, "w-o", `${marker}-other`, { put: { content: content(`${marker} other text`) } }), 9000);
if (between === "find") out.between = String(await g.ask({ find: { request_id: "f-0", handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 9000)).slice(0, 200);
const find = async (gw: Gateway, h: string) => {
  const a = String(await gw.ask({ find: { request_id: "f-1", handle: h, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 9000));
  try { return JSON.parse(a).results.map((r: { key: string; revision: number }) => `${r.key}@${r.revision}`); } catch { return a.slice(0, 120); }
};
out.found_before_the_end = alive(pid) ? await find(g, handle) : "the daemon is dead";
if (key) out.read_before_the_end = String(await g.ask({ read: { request_id: "r-0", handle, source: "memory", key, revision: 1, deadline_ms: 5000 } }, 9000)).slice(0, 110);
await g.close();
if (end === "kill") process.kill(pid, 9);
if (end === "term") process.kill(pid, 15);
if (end === "stop") out.stop = (await run([HOST, "stop"], env)).out.slice(60, 110);
if (end !== "none") {
  for (let i = 0; i < 200 && alive(pid); i++) await sleep(25);
  out.start = await start();
}
if (end === "none" && !alive(pid)) { await sleep(300); out.start = await start(); }
const g2 = new Gateway(env);
const h2 = JSON.parse(String(await g2.ask(bind(`s2-${nonce}`)))).handle as string;
out.found_behind_the_new_start = await find(g2, h2);
if (key) out.read_behind_the_new_start = String(await g2.ask({ read: { request_id: "r-1", handle: h2, source: "memory", key, revision: 1, deadline_ms: 5000 } }, 9000)).slice(0, 110);
await g2.close();
console.log(JSON.stringify(out));
