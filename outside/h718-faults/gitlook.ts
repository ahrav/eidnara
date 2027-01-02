// Outside seat h718: a mapped Bind whose lookup of the project's `.git` fails (EIO on that one path, in the gateway
// alone), and the write that a first gateway sent, sent again through it under the same `write_id`.
// usage: bun gitlook.ts <room> <errno>
import { mkdirSync, existsSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, errno = "EIO"] = process.argv.slice(2);
const root = `${room}/m/d`;
mkdirSync(`${room}/m`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const project = `${room}/proj`;
mkdirSync(`${project}/.git`, { recursive: true });
mkdirSync(`${project}/pkg/app`, { recursive: true });
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const marker = `gl${nonce}`;
let pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.slice(60, 110));
const bind = { bind: { request_id: "b-1", versions: [2], workspace: "ws-map", principal: "p-1", host_session: `s-${nonce}`,
  sources: ["memory"], operations: ["find", "read", "write"], directory: `${project}/pkg/app`, existing_project: true } };
const line = (handle: string, rid: string) => ({ write: { request_id: rid, handle, source: "memory", write_id: `${marker}-w`,
  deadline_ms: 5000, put: { content: { category: "DECISION", summary: `${marker} the deploy runs on fridays`, rationale: "h718" } } } });
const find = (handle: string) => ({ find: { request_id: "f-1", handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } });
const keys = (answer: string | null) => { try { return JSON.parse(String(answer)).results.map((r: { key: string }) => r.key); } catch { return String(answer).slice(0, 160); } };

// 1. the first gateway, the directory below the checkout's root, nothing fails
const g1 = new Gateway(env);
const b1 = JSON.parse(String(await g1.ask(bind)));
say("gateway 1 bind", { handle: String(b1.handle).slice(0, 8), scope: b1.scope, refusal: b1.refusal });
say("gateway 1 write", await g1.ask(line(b1.handle, "w-1")));
say("gateway 1 find", keys(await g1.ask(find(b1.handle))));
say("gateway 1 log", g1.errText.split("\n")[0]?.slice(0, 300));
await g1.close();

// 2. a second gateway whose every call on <project>/.git fails
class Traced extends Gateway {}
const trace = `${room}/m/gitlook-${nonce}.trace`;
const traced = Bun.spawn([STRACE, "-f", "-y", "-o", trace, "-P", `${project}/.git`, "-e", `inject=all:error=${errno}${process.env.H718_WHEN ?? ""}`, HOST, "gateway"],
  { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const reader = (traced.stdout as ReadableStream<Uint8Array>).getReader();
const dec = new TextDecoder();
let buf = "";
const nextLine = async () => {
  for (;;) {
    const i = buf.indexOf("\n");
    if (i >= 0) { const l = buf.slice(0, i); buf = buf.slice(i + 1); return l; }
    const { value, done } = await reader.read();
    if (done) return null;
    buf += dec.decode(value, { stream: true });
  }
};
const ask2 = async (obj: unknown) => { (traced.stdin as { write(s: string): void; flush(): void }).write(JSON.stringify(obj) + "\n"); (traced.stdin as { flush(): void }).flush(); return nextLine(); };
const b2 = JSON.parse(String(await ask2({ bind: { ...bind.bind, host_session: `s2-${nonce}` } })));
say("gateway 2 (lookup fails) bind", { handle: String(b2.handle).slice(0, 8), scope: b2.scope, refusal: b2.refusal });
if (b2.handle) {
  say("gateway 2 write, the same write_id", await ask2(line(b2.handle, "w-2")));
  say("gateway 2 find", keys(await ask2(find(b2.handle))));
}
(traced.stdin as { end(): void }).end();
await traced.exited;
say("gateway 2 log", (await new Response(traced.stderr as ReadableStream<Uint8Array>).text()).split("\n")[0]?.slice(0, 300));
const lines = (await Bun.file(trace).text()).split("\n").filter((l) => l.includes("INJECTED"));
say("calls on .git that failed", lines.length);
say("first of them", (lines[0] ?? "").slice(0, 200));

// 3. a third gateway, nothing fails
const g3 = new Gateway(env);
const b3 = JSON.parse(String(await g3.ask({ bind: { ...bind.bind, host_session: `s3-${nonce}` } })));
say("gateway 3 find", keys(await g3.ask(find(b3.handle))));
say("gateway 3 write, the same write_id", await g3.ask(line(b3.handle, "w-3")));
await g3.close();
say("marker", marker);
