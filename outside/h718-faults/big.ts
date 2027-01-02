// Outside seat h718: one `put` of a text near the bound (131,072 bytes of content), traced: which files does it touch?
// usage: bun big.ts <room> <name> <bytes>
import { mkdirSync, existsSync, readFileSync } from "node:fs";
import { Gateway, HOST, STRACE, alive, daemonPid, envOf, run, sleep } from "./lib.ts";
const [room, name, bytesArg] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const env = envOf(room, root);
let pid = daemonPid(root);
if (!pid || !alive(pid)) await run([HOST, "start", "--payload-dir", `${room}/payload`], env);
pid = daemonPid(root)!;
const g = new Gateway(env);
const nonce = Date.now().toString(36);
const handle = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-h718", principal: "p-1",
  host_session: `s-${nonce}`, sources: ["memory"], operations: ["find", "read", "write"] } }))).handle;
const trace = `${room}/${name}/big-${nonce}.trace`;
const strace = Bun.spawn([STRACE, "-f", "-y", "-p", String(pid), "-o", trace, "-e", "trace=%file,pwrite64,write,fsync,fdatasync,renameat2,unlinkat,ftruncate"], { stdin: "ignore", stdout: "ignore", stderr: "pipe" });
await sleep(700);
const words = Array.from({ length: Math.floor(Number(bytesArg) / 8) }, (_, i) => `w${(i * 7919 % 99991).toString(36).padStart(6, "0")}`).join(" ");
const summary = `bg${nonce} ${words}`.slice(0, Number(bytesArg));
const a = String(await g.ask({ write: { request_id: "w-1", handle, source: "memory", write_id: `bg${nonce}`, deadline_ms: 5000,
  put: { content: { category: "DECISION", summary, rationale: "" } } } }, 9000));
console.log(`put of ${summary.length} bytes: ${a.slice(0, 140)}`);
await sleep(300);
strace.kill(15);
await Promise.race([strace.exited, sleep(3000)]);
if (alive(strace.pid)) strace.kill(9);
const counts: Record<string, number> = {};
for (const l of readFileSync(trace, "utf8").split("\n")) {
  const call = /^\d+\s+([a-z0-9_]+)\(/.exec(l)?.[1];
  const file = /<([^>]+)>/.exec(l)?.[1]?.replace(root, "").replace(/[0-9a-f]{20,}/g, "<hex>").replace(/\d{10,}/g, "<n>");
  if (call && file && file.includes("eidnara")) counts[`${call} ${file}`] = (counts[`${call} ${file}`] ?? 0) + 1;
}
for (const [k, v] of Object.entries(counts).sort()) console.log(`${String(v).padStart(5)}  ${k}`);
await g.close();
