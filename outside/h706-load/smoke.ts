// seat h706: one gateway by hand, to see the answers' shapes.
import { spawn } from "bun";
const ROOM = "/data/tsw/tmp/h706.1jT5yo";
const HOST = "/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host";
const root = process.argv[2];
const p = spawn([HOST, "gateway"], { env: { HOME: `${ROOM}/home`, XDG_CONFIG_HOME: `${ROOM}/cfg`, XDG_DATA_HOME: root, PATH: process.env.PATH ?? "" }, stdin: "pipe", stdout: "pipe", stderr: Bun.file(`${ROOM}/smoke.err`) });
const rd = (p.stdout as ReadableStream<Uint8Array>).getReader();
const dec = new TextDecoder(); let buf = "";
async function line() { for (;;) { const at = buf.indexOf("\n"); if (at >= 0) { const o = buf.slice(0, at); buf = buf.slice(at + 1); return o; } const { value, done } = await rd.read(); if (done) throw new Error("ended"); buf += dec.decode(value, { stream: true }); } }
async function ask(o: any) { const t0 = performance.now(); (p.stdin as any).write(JSON.stringify(o) + "\n"); await (p.stdin as any).flush(); const a = await line(); console.log((performance.now() - t0).toFixed(1), "ms", a.slice(0, 600)); return JSON.parse(a); }
const b = await ask({ bind: { request_id: "b-1", versions: [1, 2], workspace: "ws-smoke", principal: "p-1", host_session: "s-1", sources: ["memory"], operations: ["find", "read", "write"] } });
const h = b.handle;
const w = await ask({ write: { request_id: "w-1", handle: h, source: "memory", write_id: "wid-smoke-1", deadline_ms: 5000, put: { content: { category: "note", summary: "zebrafinch tokenalpha one", rationale: "" } } } });
await ask({ write: { request_id: "w-2", handle: h, source: "memory", write_id: "wid-smoke-1", deadline_ms: 5000, put: { content: { category: "note", summary: "zebrafinch tokenalpha one", rationale: "" } } } });
await ask({ read: { request_id: "r-1", handle: h, source: "memory", key: w.key, revision: w.revision, deadline_ms: 5000 } });
await ask({ find: { request_id: "f-1", handle: h, query: "tokenalpha", sources: ["memory"], limit: 8, deadline_ms: 5000 } });
await ask({ write: { request_id: "w-3", handle: h, source: "memory", write_id: "wid-smoke-2", deadline_ms: 5000, retire: { key: w.key, revision: w.revision } } });
await ask({ read: { request_id: "r-2", handle: h, source: "memory", key: w.key, revision: w.revision, deadline_ms: 5000 } });
await ask({ find: { request_id: "f-2", handle: h, query: "tokenalpha", sources: ["memory"], limit: 8, deadline_ms: 5000 } });
(p.stdin as any).end(); console.log("exit", await p.exited);
