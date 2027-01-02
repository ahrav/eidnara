// Outside seat h718: one `correct` (or `retire`, or `put`) whose commit meets one injected error, and then the same
// line sent again through the same gateway and daemon for a long while, with a fresh `put` between.
// usage: bun probe.ts <room> <name> <form> <call> <errno> <when> <resends> <gapMs>
import { mkdirSync, existsSync, readFileSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, name, form, call, errno, when, resendsArg, gapArg] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${new Date().toISOString().slice(11, 23)} ${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);

let pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.slice(0, 110));
pid = daemonPid(root)!;
const g = new Gateway(env);
const bind = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-h718", principal: "p-1",
  host_session: `s-${nonce}`, sources: ["memory"], operations: ["find", "read", "write"] } })));
const handle = bind.handle as string;
const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 probe" });
const line = (rid: string, wid: string, body: Record<string, unknown>) =>
  ({ write: { request_id: rid, handle, source: "memory", write_id: wid, deadline_ms: 5000, ...body } });
const marker = `pb${nonce}`;
let body: Record<string, unknown> = { put: { content: content(`${marker} first text`) } };
let key = "";
if (form !== "put") {
  const seed = JSON.parse(String(await g.ask(line("w-seed", `${marker}-seed`, { put: { content: content(`${marker} seed text`) } }))));
  say("seed", seed);
  key = seed.key;
  body = form === "correct" ? { correct: { key, revision: 1, content: content(`${marker} corrected text`) } } : { retire: { key, revision: 1 } };
}
const trace = `${room}/${name}/probe-${nonce}.trace`;
const strace = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", trace, "-P", `${root}/eidnara/context/kernel/kernel.sqlite-wal`,
  "-P", `${root}/eidnara/context/kernel/kernel.sqlite`, "-P", `${root}/eidnara/context/kernel/acknowledged-commits`,
  "-e", `inject=${call}:error=${errno}:when=${when}`], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
await sleep(700);
say("a1", await g.ask(line("w-1", `${marker}-w`, body), 9000));
strace.kill(15);
await strace.exited;
say("injected", readFileSync(trace, "utf8").split("\n").filter((l) => l.includes("INJECTED")).map((l) => l.replace(/"[^"]*"\.{0,3}/g, '""').slice(0, 160)));
for (let i = 0; i < Number(resendsArg); i++) {
  await sleep(Number(gapArg));
  const a = String(await g.ask(line(`w-r${i}`, `${marker}-w`, body), 9000));
  say(`resend ${i}`, a);
  if (i === 2) say("a fresh put between", await g.ask(line("w-other", `${marker}-other`, { put: { content: content(`${marker} other text`) } }), 9000));
  if (i === 2 && key) say("a read of the pair", await g.ask({ read: { request_id: "r-1", handle, source: "memory", key, revision: 1, deadline_ms: 5000 } }, 9000));
  if (a.includes('"written"')) break;
}
const g2 = new Gateway(env);
const bind2 = JSON.parse(String(await g2.ask({ bind: { request_id: "b-2", versions: [2], workspace: "ws-h718", principal: "p-1",
  host_session: `s2-${nonce}`, sources: ["memory"], operations: ["find", "read", "write"] } })));
say("a new gateway, the same line", await g2.ask({ write: { request_id: "w-g2", handle: bind2.handle, source: "memory", write_id: `${marker}-w`, deadline_ms: 5000, ...body } }, 9000));
say("gateway log", g.errText.split("\n").filter((l) => l.includes("w-")).map((l) => l.slice(0, 150)));
await g.close();
await g2.close();
say("daemon alive", alive(pid));
