// Outside seat h718: a checkout inside a checkout. The inner one's launch names its own root; the lookup of the inner
// `.git` fails in the gateway, and the Bind then takes the outer checkout's root.
// usage: bun gitlook4.ts <room> <name> <errno>
import { mkdirSync, existsSync, readFileSync } from "node:fs";
import { HOST, STRACE, alive, daemonPid, envOf, run } from "./lib.ts";

const [room, name, errno = "EIO"] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const outer = `${room}/${name}/outer`;
const inner = `${outer}/inner`;
mkdirSync(`${outer}/.git`, { recursive: true });
mkdirSync(`${inner}/.git`, { recursive: true });
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const marker = `g4${nonce}`;
const pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.slice(60, 110));
const bind = (directory: string, session: string) => ({ bind: { request_id: "b-1", versions: [2], workspace: "ws-nest", principal: "p-1", host_session: session,
  sources: ["memory"], operations: ["find", "read", "write"], directory, existing_project: true } });

async function gateway(label: string, directory: string, faultyPath: string | null, act: "put" | "find") {
  const trace = `${room}/${name}/${label}-${nonce}.trace`;
  const cmd = faultyPath ? [STRACE, "-f", "-y", "-o", trace, "-P", faultyPath, "-e", `inject=all:error=${errno}`, HOST, "gateway"] : [HOST, "gateway"];
  const p = Bun.spawn(cmd, { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
  const reader = (p.stdout as ReadableStream<Uint8Array>).getReader();
  const dec = new TextDecoder();
  let buf = "";
  const next = async () => {
    for (;;) {
      const i = buf.indexOf("\n");
      if (i >= 0) { const l = buf.slice(0, i); buf = buf.slice(i + 1); return l; }
      const { value, done } = await reader.read();
      if (done) return "null";
      buf += dec.decode(value, { stream: true });
    }
  };
  const stdin = p.stdin as { write(s: string): void; flush(): void; end(): void };
  const ask = async (obj: unknown) => { stdin.write(JSON.stringify(obj) + "\n"); stdin.flush(); return next(); };
  const b = JSON.parse(await ask(bind(directory, `s-${label}-${nonce}`)));
  say(`${label}: bind of ${directory.replace(room, "")}`, b.handle ? "bound" : b.refusal ?? b);
  if (b.handle && act === "put") {
    say(`${label}: write`, await ask({ write: { request_id: "w-1", handle: b.handle, source: "memory", write_id: `${marker}-${label}`, deadline_ms: 5000,
      put: { content: { category: "DECISION", summary: `${marker} the outer project ships from the harbor branch`, rationale: "h718" } } } }));
  }
  if (b.handle && act === "find") {
    const f = JSON.parse(await ask({ find: { request_id: "f-1", handle: b.handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } }));
    say(`${label}: find`, { results: f.results.map((r: { key: string }) => r.key), sources: f.sources });
    for (const r of f.results as { key: string; revision: number }[]) {
      const read = JSON.parse(await ask({ read: { request_id: "r-1", handle: b.handle, source: "memory", key: r.key, revision: r.revision, deadline_ms: 5000 } }));
      say(`${label}: read of ${r.key}`, { outcome: read.outcome, summary: read.content?.summary });
    }
  }
  stdin.end();
  await p.exited;
  if (faultyPath) say(`${label}: calls on the inner .git that failed`, readFileSync(trace, "utf8").split("\n").filter((l) => l.includes("INJECTED")).length);
}

await gateway("outer-healthy", outer, null, "put");
await gateway("inner-healthy", inner, null, "find");
await gateway("inner-faulty", inner, `${inner}/.git`, "find");
await gateway("inner-healthy-again", inner, null, "find");
