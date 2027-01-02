// Outside seat h718: the failed lookup with no tracer. The checkout's `.git` is a link into a directory; while that
// directory may be searched the lookup works, and while its search permission is taken away the lookup answers EACCES,
// in the gateway and in the daemon alike. The checkout's own file turns memory off.
// usage: bun gitlook5.ts <room> <name>
import { mkdirSync, existsSync, writeFileSync, symlinkSync, chmodSync } from "node:fs";
import { HOST, alive, daemonPid, envOf, run } from "./lib.ts";

const [room, name] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const project = `${room}/${name}/proj`;
const closed = `${room}/${name}/volume`;
mkdirSync(`${closed}/gitdir`, { recursive: true });
mkdirSync(`${project}/pkg/app`, { recursive: true });
mkdirSync(`${project}/.eidnara`, { recursive: true });
if (!existsSync(`${project}/.git`)) symlinkSync(`${closed}/gitdir`, `${project}/.git`);
writeFileSync(`${project}/.eidnara/eidnara.jsonc`, '{ "memory": { "enabled": false } }\n');
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const marker = `g5${nonce}`;
const pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50));

async function gateway(label: string) {
  const p = Bun.spawn([HOST, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
  const reader = (p.stdout as ReadableStream<Uint8Array>).getReader();
  const dec = new TextDecoder();
  let buf = "";
  const next = async () => { for (;;) { const i = buf.indexOf("\n"); if (i >= 0) { const l = buf.slice(0, i); buf = buf.slice(i + 1); return l; } const { value, done } = await reader.read(); if (done) return "null"; buf += dec.decode(value, { stream: true }); } };
  const stdin = p.stdin as { write(s: string): void; flush(): void; end(): void };
  const ask = async (obj: unknown) => { stdin.write(JSON.stringify(obj) + "\n"); stdin.flush(); return next(); };
  const b = JSON.parse(await ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-off", principal: "p-1", host_session: `s-${label}-${nonce}`,
    sources: ["memory"], operations: ["find", "read", "write"], directory: `${project}/pkg/app`, existing_project: true } }));
  say(`${label}: bind`, b.handle ? "bound" : b.refusal ?? b);
  if (b.handle) {
    say(`${label}: write`, await ask({ write: { request_id: "w-1", handle: b.handle, source: "memory", write_id: `${marker}-${label}`, deadline_ms: 5000,
      put: { content: { category: "DECISION", summary: `${marker} ${label} the release key lives in the vault`, rationale: "h718" } } } }));
  }
  stdin.end();
  await p.exited;
}
const stat = async () => (await run(["/usr/bin/stat", "-c", "%F", `${project}/.git/`], {})).err.trim().replace(room, "") || "a directory";
say("the lookup, the volume open", await stat());
await gateway("volume-open");
chmodSync(closed, 0o000);
say("the lookup, the volume closed", await stat());
await gateway("volume-closed");
chmodSync(closed, 0o755);
say("the lookup, the volume open again", await stat());
await gateway("volume-open-again");
