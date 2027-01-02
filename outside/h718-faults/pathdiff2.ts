// Outside seat h718: every path that the gateway and the daemon look up during one mapped Bind and one `write`, each
// made to fail by itself (EIO on every call that names it, in both processes), and the outcome laid beside the healthy one.
// usage: bun pathdiff.ts <room> <name> <variant: on|checkout-off|own-off|user-off> [errno]
import { mkdirSync, existsSync, writeFileSync, readFileSync, rmSync } from "node:fs";
import { HOST, STRACE, alive, daemonPid, run, sleep } from "./lib.ts";

const [room, name, variant, errno = "EIO"] = process.argv.slice(2);
const base = `${room}/${name}`;
const root = `${base}/d`;
const project = `${base}/proj`;
const config = `${base}/config`;
mkdirSync(base, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
mkdirSync(`${project}/.git`, { recursive: true });
mkdirSync(`${project}/pkg/app`, { recursive: true });
mkdirSync(`${config}/eidnara`, { recursive: true });
const off = '{ "memory": { "enabled": false } }\n';
if (variant === "checkout-off") { mkdirSync(`${project}/.eidnara`, { recursive: true }); writeFileSync(`${project}/.eidnara/eidnara.jsonc`, off); }
if (variant === "own-off") { mkdirSync(`${project}/pkg/app/.eidnara`, { recursive: true }); writeFileSync(`${project}/pkg/app/.eidnara/eidnara.jsonc`, off); }
if (variant === "user-off") writeFileSync(`${config}/eidnara/eidnara.jsonc`, off);
const env = { XDG_DATA_HOME: root, XDG_CONFIG_HOME: config, EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000", EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1" };
const directory = variant === "own-off" ? `${project}/pkg/app` : `${project}/pkg/app`;
const nonce = Date.now().toString(36);
let serial = 0;

async function freshDaemon() {
  await run([HOST, "stop"], env);
  const s = await run([HOST, "start", "--payload-dir", `${room}/payload`], env);
  if (!s.out.includes('"ok":true')) throw new Error(`no start: ${s.out.slice(0, 200)} ${s.err.slice(0, 200)}`);
  return daemonPid(root)!;
}

/** One gateway over one fresh daemon; `path` fails in both where it is given. Returns the answers and both traces. */
async function once(path: string | null, traceAll: boolean) {
  const pid = await freshDaemon();
  const id = `${nonce}-${serial++}`;
  const gTrace = `${base}/g-${id}.trace`;
  const dTrace = `${base}/d-${id}.trace`;
  const inject = path ? ["-P", path, "-e", `inject=all:error=${errno}`] : ["-e", "trace=%file"];
  const onDaemon = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", dTrace, ...inject], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
  await sleep(500);
  const p = Bun.spawn([STRACE, "-f", "-y", "-o", gTrace, ...inject, HOST, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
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
  const ask = async (obj: unknown) => { try { stdin.write(JSON.stringify(obj) + "\n"); stdin.flush(); } catch { return "null"; } return Promise.race([next(), sleep(12000).then(() => "TIMEOUT")]); };
  const marker = `pd${id.replace("-", "x")}e`;
  const out: Record<string, unknown> = { path: path ? path.replace(base, "") : "(none)", marker };
  let b: { handle?: string; refusal?: string } = {};
  try { b = JSON.parse(await ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-pd", principal: "p-1", host_session: `s-${id}`,
    sources: ["memory"], operations: ["find", "read", "write"], directory, existing_project: true } })); } catch {}
  out.bind = b.handle ? "bound" : b.refusal ?? "no answer";
  if (b.handle) {
    const w = await ask({ write: { request_id: "w-1", handle: b.handle, source: "memory", write_id: `${marker}-w`, deadline_ms: 5000,
      put: { content: { category: "DECISION", summary: `${marker} a rule of the project`, rationale: "h718" } } } });
    try { const j = JSON.parse(w); out.write = j.outcome ?? j.refusal; } catch { out.write = w.slice(0, 40); }
    const f = await ask({ find: { request_id: "f-1", handle: b.handle, query: "seedword", sources: ["memory"], limit: 8, deadline_ms: 5000 } });
    try { const j = JSON.parse(f); out.find_seed = `${j.results.length}:${j.sources?.[0]?.outcome}`; } catch { out.find_seed = f.slice(0, 40); }
  }
  stdin.end();
  await Promise.race([p.exited, sleep(5000)]);
  if (alive(p.pid)) p.kill(9);
  onDaemon.kill(15);
  await Promise.race([onDaemon.exited, sleep(3000)]);
  if (alive(onDaemon.pid)) onDaemon.kill(9);
  const failed = (file: string) => existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((l) => l.includes("INJECTED")).length : 0;
  out.failed = `${failed(gTrace)}+${failed(dTrace)}`;
  const paths = new Set<string>();
  if (traceAll) {
    for (const file of [gTrace, dTrace]) {
      if (!existsSync(file)) continue;
      for (const m of readFileSync(file, "utf8").matchAll(/"(\/[^"]*)"/g)) {
        if (m[1].startsWith(project) || m[1].startsWith(config) || (process.env.H718_DATA_ROOT_TOO && m[1].startsWith(root) && !/\.(sqlite|db)(-wal|-shm)?$/.test(m[1]) && !m[1].includes("/.inspect-") && !m[1].includes("/artifacts/"))) paths.add(m[1]);
      }
    }
  }
  for (const file of [gTrace, dTrace]) { try { rmSync(file); } catch {} }
  return { out, paths };
}

const sha = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");
const scopes: Record<string, string> = { [`project:${sha(project)}`]: "the checkout's project", [`project:${sha(`${project}/pkg/app`)}`]: "the folder's project" };

if (variant === "on") {
  // One record of the checkout's project, written by a healthy gateway, for the Finds to look for.
  await freshDaemon();
  const p = Bun.spawn([HOST, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "ignore" });
  const stdin = p.stdin as { write(s: string): void; flush(): void; end(): void };
  const reader = (p.stdout as ReadableStream<Uint8Array>).getReader();
  const dec = new TextDecoder();
  let buf = "";
  const next = async () => { for (;;) { const i = buf.indexOf("\n"); if (i >= 0) { const l = buf.slice(0, i); buf = buf.slice(i + 1); return l; } const { value, done } = await reader.read(); if (done) return "null"; buf += dec.decode(value, { stream: true }); } };
  stdin.write(JSON.stringify({ bind: { request_id: "b-1", versions: [2], workspace: "ws-pd", principal: "p-1", host_session: `seed-${nonce}`,
    sources: ["memory"], operations: ["find", "read", "write"], directory, existing_project: true } }) + "\n"); stdin.flush();
  const handle = JSON.parse(await next()).handle;
  stdin.write(JSON.stringify({ write: { request_id: "w-1", handle, source: "memory", write_id: `seed-${nonce}`, deadline_ms: 5000,
    put: { content: { category: "DECISION", summary: "seedword baseline rule of the checkout", rationale: "h718" } } } }) + "\n"); stdin.flush();
  console.log(`seed: ${(await next()).slice(0, 120)}`);
  stdin.end();
  await p.exited;
}

const healthy = await once(null, true);
const rows = [healthy.out];
const paths = [...healthy.paths].sort();
console.log(`paths looked up under the project and the configuration home: ${paths.length}`);
for (const path of paths) rows.push((await once(path, false)).out);
await run([HOST, "stop"], env);
const db = `${root}/eidnara/context/kernel/kernel.sqlite`;
const q = await run(["/usr/bin/sqlite3", "-separator", "\t", db, "select scope_id, cast(decision_payload as text) from decisions"], {});
const where: Record<string, string> = {};
for (const line of q.out.split("\n")) {
  const [scope, payload] = line.split("\t");
  const m = /pd[a-z0-9]+e/.exec(payload ?? "");
  if (m) where[m[0]] = scopes[scope] ?? scope;
}
const key = (r: Record<string, unknown>) => `${r.bind}|${r.write ?? "-"}|${r.find_seed ?? "-"}|${where[String(r.marker)] ?? "no record"}`;
const base0 = key(rows[0]);
console.log(`healthy: bind|write|find of the seeded word|where the record stands = ${base0}`);
let same = 0;
for (const r of rows.slice(1)) {
  if (key(r) === base0) { same++; continue; }
  console.log(`DIFFERS ${String(r.path).padEnd(46)} failed calls (gateway+daemon) ${String(r.failed).padEnd(6)} ${key(r)}`);
}
console.log(`${same} of ${rows.length - 1} paths: as healthy`);
console.log(`all paths: ${paths.map((p) => p.replace(base, "")).join(" ")}`);
