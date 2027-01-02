// Outside seat h718: one `write` whose commit is held at the log's sync for longer than its deadline (a disk that
// stops answering for a while), answered `unavailable` at the deadline; the same gateway is then sent a Read, another
// `write` and a Find while the first commit still holds, and the first line again once it has let go.
// usage: bun late-reply.ts <room> <name> <holdMs> <deadlineMs>
import { mkdirSync, existsSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";
const [room, name, holdArg, deadlineArg] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const env = envOf(room, root);
const t0 = Date.now();
const say = (what: string, v: unknown) => console.log(`${String(Date.now() - t0).padStart(5)} ms  ${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const marker = `lr${nonce}`;
let pid = daemonPid(root);
if (!pid || !alive(pid)) await run([HOST, "start", "--payload-dir", `${room}/payload`], env);
pid = daemonPid(root)!;
const g = new Gateway(env);
const handle = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-h718", principal: "p-1",
  host_session: `s-${nonce}`, sources: ["memory"], operations: ["find", "read", "write"] } }))).handle;
const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 late reply" });
const line = (rid: string, wid: string, deadline: number, body: Record<string, unknown>) =>
  ({ write: { request_id: rid, handle, source: "memory", write_id: wid, deadline_ms: deadline, ...body } });
const seed = JSON.parse(String(await g.ask(line("w-seed", `${marker}-seed`, 5000, { put: { content: content(`${marker} seed text`) } }))));
say("seed", seed);
const wal = `${root}/eidnara/context/kernel/kernel.sqlite-wal`;
const strace = Bun.spawn([STRACE, "-f", "-p", String(pid), "-o", "/dev/null", "-P", wal, "-e", `inject=fsync:delay_enter=${Number(holdArg) * 1000}:when=1`],
  { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
await sleep(700);
const first = line("w-1", `${marker}-w1`, Number(deadlineArg), { put: { content: content(`${marker} first write`) } });
say("w-1, held at the sync", await g.ask(first, 15000));
say("a Read of the seeded pair, while w-1 holds", String(await g.ask({ read: { request_id: "r-1", handle, source: "memory", key: seed.key, revision: 1, deadline_ms: 5000 } }, 15000)).slice(0, 150));
say("w-2, another write, while w-1 holds", await g.ask(line("w-2", `${marker}-w2`, 5000, { put: { content: content(`${marker} second write`) } }), 15000));
say("a Find of the mark", String(await g.ask({ find: { request_id: "f-1", handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 15000)).replace(/"label":"inferred",|"provenance":\{[^}]*\},?/g, "").slice(0, 330));
await sleep(Number(holdArg));
strace.kill(15);
await Promise.race([strace.exited, sleep(3000)]);
if (alive(strace.pid)) strace.kill(9);
say("w-1 again, the hold over", await g.ask({ write: { ...first.write, request_id: "w-1-again" } }, 15000));
say("w-2 again", await g.ask(line("w-2-again", `${marker}-w2`, 5000, { put: { content: content(`${marker} second write`) } }), 15000));
const f = JSON.parse(String(await g.ask({ find: { request_id: "f-2", handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } }, 15000)));
say("a Find of the mark at the end", `${f.results.length} results`);
say("the gateway's log", g.errText.split("\n").filter((l) => l.includes('"w-') || l.includes('"r-') || l.includes('"f-')).map((l) => l.replace(/"event":"answered",/, "").slice(0, 110)));
await g.close();
const q = await run(["/usr/bin/sqlite3", `${root}/eidnara/context/kernel/kernel.sqlite`, `select cast(decision_payload as text) from decisions where cast(decision_payload as text) like '%${marker}%'`], {});
say("rows with the mark", q.out.trim().split("\n").map((l) => { try { return JSON.parse(l).summary.slice(marker.length + 1); } catch { return l.slice(0, 40); } }));
