// Seat h425: a client of the seat's own for the tool mode's lines, as a harness that cannot be installed here would
// speak them. It starts the launch, sends `initialize` under the revision given, `notifications/initialized`,
// `tools/list`, one `memory_find` and one `memory_read` of the first pointer, and prints each answer as it came.
// usage: bun probe.ts <revision> <query> <eidnara-host> <bind json> [extra launch args...]
import { spawn } from "node:child_process";

const [revision, query, host, bind, ...extra] = process.argv.slice(2);
// With PROBE_CMD set, that program is started as it stands (a wrapper around the launch), in the current directory.
const child = process.env.PROBE_CMD
  ? spawn(process.env.PROBE_CMD, [], { stdio: ["pipe", "pipe", "pipe"] })
  : spawn(host, ["gateway", "--tools", bind, ...extra], { stdio: ["pipe", "pipe", "pipe"] });
let err = "";
child.stderr.on("data", (d) => (err += d));
let buf = "";
const waiters: ((line: string) => void)[] = [];
const lines: string[] = [];
child.stdout.on("data", (d) => {
  buf += d;
  let i;
  while ((i = buf.indexOf("\n")) >= 0) {
    const line = buf.slice(0, i);
    buf = buf.slice(i + 1);
    const w = waiters.shift();
    if (w) w(line);
    else lines.push(line);
  }
});
let exited: number | null = null;
child.on("exit", (c) => {
  exited = c;
  for (const w of waiters.splice(0)) w("<<server ended with status " + c + ">>");
});
function next(ms = 8000): Promise<string> {
  if (lines.length) return Promise.resolve(lines.shift()!);
  if (exited !== null) return Promise.resolve("<<server ended with status " + exited + ">>");
  return new Promise((res) => {
    const t = setTimeout(() => res("<<no line in " + ms + " ms>>"), ms);
    waiters.push((l) => {
      clearTimeout(t);
      res(l);
    });
  });
}
function send(o: unknown) {
  child.stdin.write(JSON.stringify(o) + "\n");
}
function show(label: string, line: string, cut = 600) {
  console.log(`--- ${label} (${line.length} bytes)`);
  console.log(line.length > cut ? line.slice(0, cut) + " …[cut]" : line);
}

send({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: revision, capabilities: {}, clientInfo: { name: "h425-probe", version: "0" } } });
const init = await next();
show("initialize under " + revision, init, 2000);
send({ jsonrpc: "2.0", method: "notifications/initialized" });
send({ jsonrpc: "2.0", id: 2, method: "tools/list" });
const list = await next();
let names = "";
try {
  const tools = JSON.parse(list).result.tools;
  names = tools.map((t: any) => `${t.name}[description ${t.description.length} bytes; keys ${Object.keys(t).join(",")}]`).join(" ");
} catch {}
show("tools/list", names || list, 2000);
send({ jsonrpc: "2.0", id: 3, method: "tools/call", params: { name: "memory_find", arguments: { query, sources: ["memory"], limit: 5 } } });
const find = await next();
show("memory_find " + query, find, 6000);
let key = "", rev = 0;
try {
  const r = JSON.parse(find).result;
  const blocks = (r.content ?? []).map((c: any, i: number) => `block ${i}: ${c.type}, ${String(c.text ?? "").length} bytes`).join("; ");
  console.log(`    result keys: ${Object.keys(r).join(",")}; ${blocks}; structuredContent ${JSON.stringify(r.structuredContent ?? null).length} bytes`);
  const first = r.structuredContent?.results?.[0];
  if (first) { key = first.key; rev = first.revision; }
} catch {}
if (key) {
  send({ jsonrpc: "2.0", id: 4, method: "tools/call", params: { name: "memory_read", arguments: { source: "memory", key, revision: rev } } });
  const read = await next();
  show("memory_read " + key, read, 6000);
  try {
    const r = JSON.parse(read).result;
    const blocks = (r.content ?? []).map((c: any, i: number) => `block ${i}: ${c.type}, ${String(c.text ?? "").length} bytes`).join("; ");
    console.log(`    result keys: ${Object.keys(r).join(",")}; ${blocks}; structuredContent ${JSON.stringify(r.structuredContent ?? null).length} bytes`);
  } catch {}
}
child.stdin.end();
await new Promise((r) => setTimeout(r, 500));
console.log("--- standard error of the launch");
console.log(err.trim());
console.log("--- status " + (exited ?? "still running"));
child.kill();
