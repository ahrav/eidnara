// Outside seat h718: the README's launch of the tool mode for a project whose own file turns memory off, the launch's
// directory below the checkout's root, with the lookups of the checkout's `.git` failing in the server and the daemon.
// usage: bun gitlook3.ts <room> <name> <errno>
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
const marker = `g3${nonce}`;
let pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.slice(60, 110));
pid = daemonPid(root)!;
const git = `${project}/.git`;
const launch = (session: string) => JSON.stringify({ request_id: "launch", versions: [1, 2], workspace: "ws-1", principal: "me",
  host_session: session, sources: ["memory"], operations: ["find", "read", "write"], directory: `${project}/pkg/app`, existing_project: true });

async function server(label: string, faulty: boolean) {
  const trace = `${room}/${name}/${label}-${nonce}.trace`;
  const tail = [HOST, "gateway", "--tools", launch(`tools-${label}`)];
  const cmd = faulty ? [STRACE, "-f", "-y", "-o", trace, "-P", git, "-e", `inject=all:error=${errno}`, ...tail] : tail;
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
  const send = (obj: unknown) => { stdin.write(JSON.stringify(obj) + "\n"); stdin.flush(); };
  send({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h718", version: "1" } } });
  const init = await next();
  if (init === "null") { say(`${label}: launch`, "the server ended ahead of its first answer"); }
  else {
    send({ jsonrpc: "2.0", method: "notifications/initialized" });
    send({ jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "memory_write", arguments: { source: "memory", write_id: `${marker}-${label}`,
      put: { content: { category: "DECISION", summary: `${marker} ${label} the release key lives in the vault`, rationale: "h718" } } } } });
    const r = JSON.parse(await next());
    say(`${label}: memory_write`, r.result?.content?.[0]?.text?.replace(/,"next_steps".*$/, "}") ?? r);
    send({ jsonrpc: "2.0", id: 3, method: "tools/call", params: { name: "memory_find", arguments: { query: marker, sources: ["memory"], limit: 8 } } });
    const f = JSON.parse(await next());
    const first = JSON.parse(f.result?.content?.[0]?.text ?? "{}");
    say(`${label}: memory_find`, { results: (first.results ?? []).map((x: { key: string }) => x.key), sources: first.sources });
  }
  stdin.end();
  const code = await p.exited;
  const log = await new Response(p.stderr as ReadableStream<Uint8Array>).text();
  say(`${label}: the launch's line on standard error`, log.split("\n")[0]?.replace(room, "").slice(0, 330));
  if (faulty) say(`${label}: calls on .git that failed in the server`, readFileSync(trace, "utf8").split("\n").filter((l) => l.includes("INJECTED")).length);
  return code;
}

await server("healthy", false);
const dtrace = `${room}/${name}/daemon-${nonce}.trace`;
const onDaemon = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", dtrace, "-P", git, "-e", `inject=all:error=${errno}`], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
await sleep(800);
await server("faulty", true);
onDaemon.kill(15);
await Promise.race([onDaemon.exited, sleep(3000)]);
if (alive(onDaemon.pid)) onDaemon.kill(9);
say("calls on .git that failed in the daemon", readFileSync(dtrace, "utf8").split("\n").filter((l) => l.includes("INJECTED")).length);
await server("healthy-again", false);
for (const dir of [project, `${project}/pkg/app`]) {
  const show = await run([HOST, "workspace", "show", "--workspace", "ws-1", "--directory", dir], env);
  say(`workspace show --directory ${dir.replace(room, "")}`, show.out.trim().replace(room, ""));
}
say("marker", marker);
