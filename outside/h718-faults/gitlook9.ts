// Outside seat h718: a correction and a retire of a memory that stands, sent under a Bind that was made while the
// lookup of the checkout's `.git` fails, with no tracer (the checkout's `.git` is a link into a directory whose search
// permission is taken away). Memory is on; no file turns it off. Then the same correction sent again, under its
// `write_id`, once the lookup works.
// usage: bun gitlook9.ts <room> <name>
import { mkdirSync, existsSync, symlinkSync, chmodSync } from "node:fs";
import { HOST, alive, daemonPid, envOf, run } from "./lib.ts";

const [room, name] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const project = `${room}/${name}/proj`;
const closed = `${room}/${name}/volume`;
mkdirSync(`${closed}/gitdir`, { recursive: true });
mkdirSync(`${project}/pkg/app`, { recursive: true });
if (!existsSync(`${project}/.git`)) symlinkSync(`${closed}/gitdir`, `${project}/.git`);
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const marker = `g9${nonce}`;
const pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50));
const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718" });

async function gateway(label: string) {
  const p = Bun.spawn([HOST, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
  const reader = (p.stdout as ReadableStream<Uint8Array>).getReader();
  const dec = new TextDecoder();
  let buf = "";
  const next = async () => { for (;;) { const i = buf.indexOf("\n"); if (i >= 0) { const l = buf.slice(0, i); buf = buf.slice(i + 1); return l; } const { value, done } = await reader.read(); if (done) return "null"; buf += dec.decode(value, { stream: true }); } };
  const stdin = p.stdin as { write(s: string): void; flush(): void; end(): void };
  const ask = async (obj: unknown) => { stdin.write(JSON.stringify(obj) + "\n"); stdin.flush(); return next(); };
  const b = JSON.parse(await ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-on", principal: "p-1", host_session: `s-${label}-${nonce}`,
    sources: ["memory"], operations: ["find", "read", "write"], directory: `${project}/pkg/app`, existing_project: true } }));
  say(`${label}: bind`, b.handle ? "bound" : b.refusal ?? b);
  const write = (rid: string, writeId: string, body: Record<string, unknown>) =>
    ask({ write: { request_id: rid, handle: b.handle, source: "memory", write_id: writeId, deadline_ms: 5000, ...body } });
  const read = async (key: string, revision: number) => {
    const answer = await ask({ read: { request_id: `r-${revision}`, handle: b.handle, source: "memory", key, revision, deadline_ms: 5000 } });
    try { const a = JSON.parse(answer); return { outcome: a.outcome, summary: a.content?.summary ?? a.record?.content?.summary, revision: a.revision ?? a.record?.revision }; } catch { return answer.slice(0, 200); }
  };
  const find = async () => {
    const answer = await ask({ find: { request_id: "f-1", handle: b.handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } });
    try { const a = JSON.parse(answer); return { results: a.results.map((r: { key: string; revision?: number }) => `${r.key}@${r.revision ?? "?"}`), sources: a.sources }; } catch { return answer.slice(0, 200); }
  };
  const close = async () => { stdin.end(); await p.exited; };
  return { write, read, find, close };
}
const stat = async () => (await run(["/usr/bin/stat", "-c", "%F", `${project}/.git/`], {})).err.trim().replace(room, "") || "a directory";

// 1. the lookup works: one memory of the checkout's project
say("the lookup, the volume open", await stat());
const a = await gateway("volume-open");
const put = await a.write("w-1", `${marker}-put`, { put: { content: content(`${marker} the deploy runs on fridays`) } });
say("volume-open: put", put);
const key = JSON.parse(put).key as string;
say("volume-open: find", await a.find());
await a.close();

// 2. the lookup fails: the person corrects that memory, then retires it
chmodSync(closed, 0o000);
try {
  say("the lookup, the volume closed", await stat());
  const b = await gateway("volume-closed");
  say("volume-closed: read of the memory, revision 1", await b.read(key, 1));
  say("volume-closed: correct of the memory", await b.write("w-2", `${marker}-correct`, { correct: { key, revision: 1, content: content(`${marker} the deploy runs on mondays`) } }));
  say("volume-closed: retire of the memory", await b.write("w-3", `${marker}-retire`, { retire: { key, revision: 1 } }));
  say("volume-closed: find", await b.find());
  await b.close();
} finally {
  chmodSync(closed, 0o755);
}

// 3. the lookup works again: what stands, and the same correction sent again under its write_id
say("the lookup, the volume open again", await stat());
const c = await gateway("volume-open-again");
say("volume-open-again: read of the memory, revision 1", await c.read(key, 1));
say("volume-open-again: find", await c.find());
say("volume-open-again: the same correct, the same write_id", await c.write("w-4", `${marker}-correct`, { correct: { key, revision: 1, content: content(`${marker} the deploy runs on mondays`) } }));
say("volume-open-again: read of the memory, revision 2", await c.read(key, 2));
say("volume-open-again: find", await c.find());
await c.close();
