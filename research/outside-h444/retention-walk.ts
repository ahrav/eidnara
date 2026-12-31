#!/usr/bin/env bun
// A walk of what a provider's store keeps of a pointer source: outside seat h444, 31 December 2026.
// usage: retention-walk.ts <store directory to scan> <gateway command> [arguments...]
// The gateway command is any program that speaks the portable contract's lines on its standard input and output and
// keeps its store under the directory. The walk hands in, hands in again, retires, and sends four lines that a provider
// is to refuse or deny, each with a marker of its own in the part that is not to be kept; then it searches every file
// under the directory for each marker and for its SHA-256 in hexadecimal. It prints one line a marker and ends with
// status 1 where a marker that is not to be kept stands, or where an answer is not the one the contract gives.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { createHash } from "node:crypto";
import * as path from "node:path";

const [dir, ...command] = process.argv.slice(2);
if (!dir || command.length === 0) { console.error("usage: retention-walk.ts <store directory> <gateway command> [arguments...]"); process.exit(2); }
const child = Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: "inherit" });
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
let n = 0;
const wrong: string[] = [];
async function send(name: string, body: any, expect: string): Promise<any> {
  const op = Object.keys(body)[0];
  body[op].request_id = "walk-" + ++n;
  child.stdin.write(JSON.stringify(body) + "\n"); await child.stdin.flush();
  const got = await answer();
  const word = got.outcome ?? got.refusal ?? (got.handle ? "bound" : got.results ? "found" : "?");
  if (word !== expect) wrong.push(`${name}: answered ${word}, not ${expect}`);
  return got;
}
// one marker for each thing that the walk sends
const M = (name: string) => "zq" + name + "7f3a9c";
const bound = await send("bind", { bind: { versions: [2], workspace: "walk", principal: "alice", host_session: M("session"), sources: ["host_references"], operations: ["find", "write"] } }, "bound");
const handle = bound.handle;
const write = (name: string, write_id: string, form: any, expect: string, extra: any = {}) =>
  send(name, { write: { handle, source: "host_references", write_id, deadline_ms: 5000, ...form, ...extra } }, expect);
await write("refer doc-A at order 1", M("wid1"), { refer: { key: "doc-A", revision: 1, order: 1, fields: [M("A1"), M("A2")] } }, "written");
await write("refer doc-A at order 2", "w2", { refer: { key: "doc-A", revision: 2, order: 2, fields: [M("A3")] } }, "written");
await write("refer doc-B", "w3", { refer: { key: "doc-" + M("keyB"), revision: 1, order: 1, fields: [M("B1")] } }, "written");
await write("retire doc-B", "w4", { retire: { key: "doc-" + M("keyB"), revision: 1 } }, "written");
await write("refer doc-C", "w5", { refer: { key: "doc-C", revision: 5, order: 1, fields: [M("C1")] } }, "written");
await write("refer with a text beside the form", "w6", { refer: { key: "doc-D", revision: 1, order: 1, fields: ["plain"] } }, "malformed_request", { text: M("T1") });
await write("refer with a text inside the form", "w7", { refer: { key: "doc-E", revision: 1, order: 1, fields: ["plain"], text: M("T2") } }, "malformed_request");
await write("put of a text", "w8", { put: { content: { category: "DECISION", summary: M("P1"), rationale: "" } } }, "denied");
await write("refer past the bound of its fields", "w9", { refer: { key: "doc-F", revision: 1, order: 1, fields: [M("F1") + "x".repeat(512)] } }, "malformed_request");
const find = async (name: string, query: string, keys: string[]) => {
  const got = await send(name, { find: { handle, query, sources: ["host_references"], limit: 5, deadline_ms: 1000 } }, "found");
  const named = (got.results ?? []).map((r: any) => r.key).join(",");
  if (named !== keys.join(",")) wrong.push(`${name}: named [${named}], not [${keys.join(",")}]`);
};
await find("find by a query of its own marker", M("Q1"), []);
await find("find the pointer that stands", M("C1"), ["doc-C"]);
await find("find by the fields of the first hand-in", M("A1"), []);
await find("find by the fields of the retired pointer", M("B1"), []);
child.stdin.end();
await child.exited;

// every file under the store directory
const files: string[] = [];
(function walk(at: string) { for (const e of readdirSync(at)) { const p = path.join(at, e); if (statSync(p).isDirectory()) walk(p); else files.push(p); } })(dir);
const all = files.map((f) => readFileSync(f));
const count = (needle: string) => all.reduce((sum, b) => { let c = 0; for (let at = b.indexOf(needle); at >= 0; at = b.indexOf(needle, at + 1)) c++; return sum + c; }, 0);
const sha = (s: string) => createHash("sha256").update(s).digest("hex");
// name, what it is, whether a sentence lets it stand ("may"), rules it out ("no") or says nothing ("open")
const rows: [string, string, string][] = [
  ["A3", "the fields of doc-A as handed in last", "may"], ["C1", "the fields of doc-C, which stands", "may"],
  ["A1", "a field of doc-A's first hand-in, since replaced", "no"], ["A2", "the other field of that hand-in", "no"],
  ["B1", "the field of doc-B, retired", "no"], ["keyB", "the key of doc-B, retired (the key or a digest of it may stand)", "may"],
  ["T1", "a text beside the form of a refused refer", "no"], ["T2", "a text inside the form of a refused refer", "no"],
  ["P1", "the summary of a put that the source denied", "no"], ["F1", "a field of a refer past the bound", "no"],
  ["Q1", "the query of a Find", "no"], ["session", "the host session of the Bind", "open"], ["wid1", "the write_id of the first refer", "open"],
];
let bad = wrong.length;
console.log(["marker", "what it is", "a sentence", "found", "its SHA-256 found", "verdict"].join("\t"));
for (const [name, what, rule] of rows) {
  const c = count(M(name)), d = count(sha(M(name)));
  const verdict = rule === "no" && c + d > 0 ? "kept against the documents" : rule === "may" ? "as the documents give" : rule === "open" ? (c + d > 0 ? "kept; no sentence" : "not kept") : "not kept";
  if (rule === "no" && c + d > 0) bad++;
  console.log([name, what, rule, c, d, verdict].join("\t"));
}
const joined = count(sha([M("A1"), M("A2")].join("\n")));
if (joined > 0) { bad++; console.log(["A1+A2", "the SHA-256 of the first hand-in's fields, joined by a line feed", "no", 0, joined, "kept against the documents"].join("\t")); }
console.log(`files ${files.length}, bytes ${all.reduce((s, b) => s + b.length, 0)}, answers not as the contract gives: ${wrong.length}`);
for (const w of wrong) console.log("answer\t" + w);
process.exit(bad > 0 ? 1 : 0);
