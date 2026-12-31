// Seat h425: one call of one tool at the launch `launch-cwd.sh`, printed block by block with byte counts.
// usage: bun call.ts <tool> '<arguments json>'
import { spawn } from "node:child_process";
const [tool, args] = process.argv.slice(2);
const child = spawn("/data/tsw/tmp/h425.NqDb/rig/launch-cwd.sh", [], { stdio: ["pipe", "pipe", "ignore"] });
let buf = "";
child.stdout.on("data", (d) => (buf += d));
const w = (o: unknown) => child.stdin.write(JSON.stringify(o) + "\n");
w({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h425-call", version: "0" } } });
w({ jsonrpc: "2.0", method: "notifications/initialized" });
w({ jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: tool, arguments: JSON.parse(args) } });
child.stdin.end();
child.on("exit", () => {
  const line = buf.trim().split("\n").pop()!;
  const r = JSON.parse(line).result ?? JSON.parse(line);
  for (const [i, c] of (r.content ?? []).entries()) console.log(`block ${i} (${Buffer.byteLength(c.text)} bytes): ${c.text}`);
  if (r.structuredContent) console.log(`structuredContent (${Buffer.byteLength(JSON.stringify(r.structuredContent))} bytes): ${JSON.stringify(r.structuredContent)}`);
  console.log(`isError: ${r.isError ?? "absent"}`);
});
