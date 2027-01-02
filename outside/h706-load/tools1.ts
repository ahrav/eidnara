// Seat h706: the gateway's tool mode with its daemon stopped by a signal and let go: what a tool call is answered and
// after how long, and whether the server serves again. One server, calls one at a time; then a short soak with counts.
// usage: bun run tools1.ts <root> <daemon pid> <soak seconds>
import { spawn } from "bun";
import { HOST, envFor, sleep, mulberry } from "./lib";
const [root, pidText, soakText] = process.argv.slice(2);
const pid = Number(pidText);
const bind = JSON.stringify({ request_id: "launch", versions: [1, 2], workspace: "ws-tools", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read", "write"] });
const proc = spawn([HOST, "gateway", "--tools", bind], { env: envFor(root), stdin: "pipe", stdout: "pipe", stderr: Bun.file(`${root}.tools.err`) });
let exited: number | null = null;
proc.exited.then((c) => { exited = c; });
const pending = new Map<number, { t0: number; resolve: (v: any) => void }>();
let twice = 0, stray = 0, nextId = 0;
const seen = new Set<number>();
(async () => {
  const rd = (proc.stdout as ReadableStream<Uint8Array>).getReader();
  const dec = new TextDecoder();
  let buf = "";
  for (;;) {
    const { value, done } = await rd.read();
    if (done) break;
    buf += dec.decode(value, { stream: true });
    for (;;) {
      const at = buf.indexOf("\n"); if (at < 0) break;
      const raw = buf.slice(0, at); buf = buf.slice(at + 1);
      let o: any; try { o = JSON.parse(raw); } catch { stray++; continue; }
      const p = pending.get(o.id);
      if (!p) { if (seen.has(o.id)) twice++; else stray++; continue; }
      pending.delete(o.id); seen.add(o.id);
      p.resolve({ ms: performance.now() - p.t0, obj: o });
    }
  }
  for (const [, p] of pending) p.resolve({ ms: performance.now() - p.t0, obj: null });
})();
function rpc(method: string, params: unknown): Promise<{ ms: number; obj: any }> {
  const id = ++nextId;
  return new Promise((resolve) => { pending.set(id, { t0: performance.now(), resolve }); const s = proc.stdin as any; s.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n"); s.flush(); });
}
const call = (name: string, args: unknown) => rpc("tools/call", { name, arguments: args });
const word = (a: { ms: number; obj: any }) => a.obj === null ? `the server's output ended (exit ${exited})` : a.obj.error ? `error ${JSON.stringify(a.obj.error).slice(0, 160)}` : (() => { const sc = a.obj.result?.structuredContent; return `${sc?.outcome ?? (sc?.sources ? "find:" + sc.sources.map((x: any) => x.outcome + (x.gap ? "/" + x.gap : "")).join(",") : sc?.refusal ? "refusal:" + sc.refusal : JSON.stringify(a.obj.result).slice(0, 120))}${a.obj.result?.isError ? " (isError)" : ""}`; })();
const init = await rpc("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h706", version: "0" } });
(proc.stdin as any).write(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) + "\n"); (proc.stdin as any).flush();
const list = await rpc("tools/list", {});
console.log(`initialize ${Math.round(init.ms)} ms; tools: ${(list.obj?.result?.tools ?? []).map((t: any) => t.name).join(", ")}`);
const w = await call("memory_write", { source: "memory", write_id: "tools-w-1", put: { content: { category: "note", summary: "toolmode harbor record", rationale: "" } } });
const key = w.obj?.result?.structuredContent?.key, revision = w.obj?.result?.structuredContent?.revision;
console.log(`memory_write: ${Math.round(w.ms)} ms ${word(w)} key=${key}`);
const r0 = await call("memory_read", { source: "memory", key, revision });
console.log(`memory_read: ${Math.round(r0.ms)} ms ${word(r0)}`);
process.kill(pid, "SIGSTOP"); console.log("SIGSTOP daemon");
for (const [name, args] of [["memory_read", { source: "memory", key, revision }], ["memory_find", { query: "harbor", sources: ["memory"], limit: 4 }], ["memory_write", { source: "memory", write_id: "tools-w-2", put: { content: { category: "note", summary: "toolmode second", rationale: "" } } }]] as const) {
  const a = await call(name, args);
  console.log(`${name} with the daemon stopped: ${Math.round(a.ms)} ms ${word(a)}; second block: ${JSON.stringify(a.obj?.result?.content?.[1]?.text ?? "").slice(0, 230)}`);
}
process.kill(pid, "SIGCONT"); console.log("SIGCONT daemon");
await sleep(300);
const r1 = await call("memory_read", { source: "memory", key, revision });
console.log(`memory_read after SIGCONT: ${Math.round(r1.ms)} ms ${word(r1)}; server exit so far: ${exited}`);
const w2 = await call("memory_write", { source: "memory", write_id: "tools-w-2", put: { content: { category: "note", summary: "toolmode second", rationale: "" } } });
console.log(`the same memory_write sent again: ${Math.round(w2.ms)} ms ${word(w2)}`);
// A short soak: calls one at a time while the daemon is stopped and let go at random instants.
const rnd = mulberry(9);
const tEnd = performance.now() + Number(soakText) * 1000;
const stat: Record<string, number> = {};
let calls = 0, answers = 0, maxMs = 0, stops = 0, stopped = false;
const chaos = (async () => { while (performance.now() < tEnd) { await sleep(-Math.log(1 - rnd()) * 1200); if (performance.now() >= tEnd) break; process.kill(pid, "SIGSTOP"); stopped = true; stops++; const x = rnd(); await sleep(x < 0.6 ? 1 + rnd() * 200 : x < 0.9 ? 200 + rnd() * 2800 : 5500 + rnd() * 3500); process.kill(pid, "SIGCONT"); stopped = false; } })();
while (performance.now() < tEnd && exited === null) {
  const a = calls % 3 === 0 ? await call("memory_find", { query: "harbor", sources: ["memory"], limit: 4 }) : await call("memory_read", { source: "memory", key, revision });
  calls++; if (a.obj !== null) answers++;
  maxMs = Math.max(maxMs, a.ms);
  const k = word(a).split(";")[0]; stat[k] = (stat[k] ?? 0) + 1;
}
await chaos; process.kill(pid, "SIGCONT");
console.log(JSON.stringify({ soak_s: Number(soakText), calls, answers, twice, stray, stops, longest_ms: Math.round(maxMs), stat, server_exit: exited }));
try { (proc.stdin as any).end(); } catch {}
await sleep(300);
process.exit(0);
