#!/usr/bin/env bun
// Lines of a pointer source that do not parse or that hold a value of the wrong type, and what a gateway leaves of them:
// outside seat h444, 31 December 2026.
// usage: ill-walk.ts <data directory> <logs directory> <gateway command> [arguments...]
// The gateway's standard error goes to <logs directory>/gateway-ill.err. Each line carries markers of its own in the
// places where a host's key, field or text would stand. The walk prints each answer's word, then searches every regular
// file of both directories for each marker, and ends with status 1 where one stands. The one marker that may stand is
// that of a request id, which the contract lets a provider write to its diagnostics as the request sent it.
import { readdirSync, readFileSync, lstatSync, mkdirSync } from "node:fs";
import * as path from "node:path";

const [data, logs, ...command] = process.argv.slice(2);
if (!data || !logs || command.length === 0) { console.error("usage: ill-walk.ts <data directory> <logs directory> <gateway command> [arguments...]"); process.exit(2); }
mkdirSync(logs, { recursive: true });
const M = (n: number) => "zqRAW" + String(n).padStart(2, "0") + "x7f3a9c";
// With the one word `--scan` in the gateway command's place nothing is sent: the files are searched as they stand.
if (command[0] !== "--scan") {
const child = Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: Bun.file(path.join(logs, "gateway-ill.err")) });
const reader = child.stdout.getReader();
let pending = Buffer.alloc(0);
async function answer(): Promise<any> {
  for (;;) {
    const nl = pending.indexOf(10);
    if (nl >= 0) { const line = pending.subarray(0, nl).toString("utf8"); pending = pending.subarray(nl + 1); return JSON.parse(line); }
    const { value, done } = await reader.read();
    if (done) throw new Error("the gateway's output ended");
    pending = Buffer.concat([pending, Buffer.from(value)]);
  }
}
async function raw(name: string, line: string | Uint8Array) {
  child.stdin.write(line); child.stdin.write("\n"); await child.stdin.flush();
  const got = await answer();
  console.log(`answer\t${name}\t${got.outcome ?? got.refusal ?? (got.handle ? "bound" : got.results ? "found" : "?")}${got.request_id === undefined ? " (no request id)" : ""}`);
  return got;
}
const bound = await raw("bind", JSON.stringify({ bind: { request_id: "ill-1", versions: [1, 2], workspace: "walk", principal: "alice", host_session: "s", sources: ["memory", "host_references", "host_records"], operations: ["find", "read", "write"] } }));
const h = bound.handle;
const head = `"request_id":"ill-N","handle":"${h}","source":"host_references","write_id":"w","deadline_ms":5000`;
await raw("a line that is no JSON", `refer ${M(1)} to the record ${M(2)}`);
await raw("a refer whose revision and fields are strings", `{"write":{${head.replace("ill-N", "ill-2")},"refer":{"key":"doc-${M(3)}","revision":"${M(4)}","order":1,"fields":"${M(5)}"}}}`);
await raw("a refer with its key twice", `{"write":{${head.replace("ill-N", "ill-3")},"refer":{"key":"doc-${M(6)}","key":"doc-${M(7)}","revision":1,"order":1,"fields":["${M(8)}"]}}}`);
await raw("a refer cut short", `{"write":{${head.replace("ill-N", "ill-4")},"refer":{"key":"doc-${M(9)}","revision":1,"order":1,"fields":["${M(10)}"`);
await raw("an operation that the contract does not define", `{"refer":{"request_id":"ill-5","handle":"${h}","key":"doc-${M(11)}","fields":["${M(12)}"]}}`);
await raw("a line that is not UTF-8", Buffer.concat([Buffer.from(`{"write":{${head.replace("ill-N", "ill-6")},"refer":{"key":"doc-${M(13)}`), Buffer.from([0xff, 0xfe]), Buffer.from(`","revision":1,"order":1,"fields":["${M(14)}"]}}}`)]));
await raw("a Find whose candidate holds a string for its fields", `{"find":{"request_id":"ill-7","handle":"${h}","query":"${M(15)}","sources":["host_records"],"limit":5,"deadline_ms":1000,"candidates":[{"source":"host_records","key":"doc-${M(16)}","revision":1,"fields":"${M(17)}"}]}}`);
await raw("a refer whose request id holds a marker", `{"write":{${head.replace("ill-N", M(18))},"refer":{"key":"doc-${M(19)}","revision":1,"order":1,"fields":["${M(20)}"]}}}`);
child.stdin.end();
await child.exited;
}

const files: string[] = [];
const walk = (at: string) => { for (const e of readdirSync(at)) { const p = path.join(at, e); const s = lstatSync(p); if (s.isDirectory()) walk(p); else if (s.isFile()) files.push(p); } };
walk(data); walk(logs);
const all = files.map((f) => [f, readFileSync(f)] as const);
let bad = 0;
console.log(["marker", "found", "in"].join("\t"));
for (let n = 1; n <= 20; n++) {
  const where = all.filter(([, b]) => b.indexOf(M(n)) >= 0).map(([f]) => path.basename(f));
  if (where.length > 0 && n !== 18) bad++;
  console.log([`RAW${String(n).padStart(2, "0")}${n === 18 ? " (a request id)" : ""}`, where.length, where.join(",")].join("\t"));
}
console.log(`files ${files.length}, bytes ${all.reduce((s, [, b]) => s + b.length, 0)}, markers that stand against the documents: ${bad}`);
process.exit(bad > 0 ? 1 : 0);
