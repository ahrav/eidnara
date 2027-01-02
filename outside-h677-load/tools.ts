// Seat h677: the gateway's tool mode, asked as a harness with tool access alone asks it (MCP over standard input and output).
// usage: bun run tools.ts <root> <projects dir> <project number> <principal> <query> [limit] [extra gateway args...]
import { spawn } from "bun";
import { HOST, envFor } from "./lib";
const [root, projDir, pText, principal, query, limitText, ...extra] = process.argv.slice(2);
const p = Number(pText);
const dir = `${projDir}/proj-${String(p).padStart(2, "0")}`;
const bind = { request_id: "launch", versions: [1, 2], workspace: `proj-${String(p).padStart(2, "0")}`, principal, host_session: "tools-h677", sources: ["memory"], operations: ["find", "read", "write"], directory: dir, existing_project: true };
const proc = spawn([HOST, "gateway", "--tools", JSON.stringify(bind), ...extra], { env: envFor(root), stdin: "pipe", stdout: "pipe", stderr: "ignore" });
const reader = (proc.stdout as ReadableStream<Uint8Array>).getReader();
const dec = new TextDecoder();
let buf = "";
async function line(): Promise<string> {
  for (;;) {
    const at = buf.indexOf("\n");
    if (at >= 0) { const out = buf.slice(0, at); buf = buf.slice(at + 1); return out; }
    const { value, done } = await reader.read();
    if (done) throw new Error("ended: " + buf);
    buf += dec.decode(value, { stream: true });
  }
}
async function rpc(id: number | null, method: string, params: unknown): Promise<any> {
  const stdin = proc.stdin as any;
  stdin.write(JSON.stringify({ jsonrpc: "2.0", ...(id === null ? {} : { id }), method, params }) + "\n");
  await stdin.flush();
  if (id === null) return undefined;
  return JSON.parse(await line());
}
await rpc(1, "initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h677", version: "0" } });
await rpc(null, "notifications/initialized", {});
const t0 = performance.now();
const answer = await rpc(2, "tools/call", { name: "memory_find", arguments: { query, sources: ["memory"], limit: Number(limitText ?? 32) } });
const ms = performance.now() - t0;
const content = answer.result?.content ?? [];
console.log(`ms ${ms.toFixed(1)} isError ${answer.result?.isError} blocks ${content.length}`);
const structured = answer.result?.structuredContent;
console.log(`results ${(structured?.results ?? []).length} sources ${JSON.stringify(structured?.sources)}`);
for (const [i, block] of content.entries()) if (i > 0) console.log(`block ${i + 1}: ${block.text}`);
(proc.stdin as any).end();
await proc.exited;
