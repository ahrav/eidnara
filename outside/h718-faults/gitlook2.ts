// Outside seat h718: a checkout whose own file turns memory off, a mapped Bind of a directory below its root, and a
// lookup of the checkout's `.git` that fails (EIO) in the gateway alone, then in the gateway and in the daemon.
// usage: bun gitlook2.ts <room> <name> <errno>
import { mkdirSync, existsSync, writeFileSync, readFileSync } from "node:fs";
import { HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, name, errno = "EIO"] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const project = `${room}/${name}/proj`;
mkdirSync(`${project}/.git`, { recursive: true });
mkdirSync(`${project}/pkg/app`, { recursive: true });
mkdirSync(`${project}/.eidnara`, { recursive: true });
writeFileSync(`${project}/.eidnara/eidnara.jsonc`, '{ "memory": { "enabled": false } }\n');
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const marker = `g2${nonce}`;
let pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.slice(60, 110));
pid = daemonPid(root)!;
const git = `${project}/.git`;
const bind = (session: string) => ({ bind: { request_id: "b-1", versions: [2], workspace: "ws-off", principal: "p-1", host_session: session,
  sources: ["memory"], operations: ["find", "read", "write"], directory: `${project}/pkg/app`, existing_project: true } });
const line = (handle: string, wid: string) => ({ write: { request_id: "w-1", handle, source: "memory", write_id: wid,
  deadline_ms: 5000, put: { content: { category: "DECISION", summary: `${marker} ${wid} the release key lives in the vault`, rationale: "h718" } } } });
const find = (handle: string) => ({ find: { request_id: "f-1", handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } });

/** One gateway, its calls on `.git` failing where `faulty`; it binds, writes once and finds, and its lines are returned. */
async function gateway(label: string, faulty: boolean) {
  const trace = `${room}/${name}/${label}-${nonce}.trace`;
  const cmd = faulty ? [STRACE, "-f", "-y", "-o", trace, "-P", git, "-e", `inject=all:error=${errno}`, HOST, "gateway"] : [HOST, "gateway"];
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
  const b = JSON.parse(await ask(bind(`s-${label}-${nonce}`)));
  say(`${label}: bind`, b.handle ? "bound" : b.refusal ?? b);
  if (b.handle) {
    say(`${label}: write`, await ask(line(b.handle, `${marker}-${label}`)));
    const f = await ask(find(b.handle));
    try { const j = JSON.parse(f); say(`${label}: find`, { results: j.results.map((r: { key: string }) => r.key), sources: j.sources }); } catch { say(`${label}: find`, f.slice(0, 200)); }
  }
  stdin.end();
  await p.exited;
  if (faulty) say(`${label}: calls on .git that failed in the gateway`, readFileSync(trace, "utf8").split("\n").filter((l) => l.includes("INJECTED")).length);
}

await gateway("healthy", false);
await gateway("gateway-faulty", true);
// the daemon's own lookups of the same entry fail as well
const dtrace = `${room}/${name}/daemon-${nonce}.trace`;
const onDaemon = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", dtrace, "-P", git, "-e", `inject=all:error=${errno}`], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
await sleep(800);
await gateway("both-faulty", true);
onDaemon.kill(15);
await onDaemon.exited;
say("calls on .git that failed in the daemon", readFileSync(dtrace, "utf8").split("\n").filter((l) => l.includes("INJECTED")).map((l) => l.replace(/^\d+\s+/, "").replace(room, "").slice(0, 110)));
await gateway("healthy-again", false);
say("daemon log tail", readFileSync(`${root}/.eidnara-coordination/eidnara.log`, "utf8").split("\n").filter((l) => /memory|config|project/i.test(l)).slice(-6).map((l) => l.replace(room, "").slice(0, 260)));
say("marker", marker);
