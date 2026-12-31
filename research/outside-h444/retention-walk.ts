#!/usr/bin/env bun
// A walk of what a provider's store keeps of a pointer source: outside seat h444, 31 December 2026.
// usage: retention-walk.ts <store directory to scan> <gateway command> [arguments...]
// The gateway command is any program that speaks the portable contract's lines on its standard input and output and
// keeps its store under the directory. The walk hands in, hands in again, retires, and sends four lines that a provider
// is to refuse or deny, each with a marker of its own in the part that is not to be kept; then it searches every file
// under the directory for each marker and for its SHA-256 in hexadecimal. It prints one line a marker and ends with
// status 1 where a marker that is not to be kept stands, or where an answer is not the one the contract gives.
import { readdirSync, readFileSync, lstatSync } from "node:fs";
import { createHash } from "node:crypto";
import * as path from "node:path";

// With `--unserved` ahead of the directory the walk is that of a build which serves no pointer source: it binds with
// version 1 beside version 2, prints each answer's word and judges none, sends a Find of `memory`, a Find of
// `host_records` with one candidate and a Read as well, and holds every marker to be absent.
const unserved = process.argv[2] === "--unserved";
const [dir, ...command] = process.argv.slice(unserved ? 3 : 2);
if (!dir || command.length === 0) { console.error("usage: retention-walk.ts <store directory> <gateway command> [arguments...]"); process.exit(2); }
// With the one word `--scan` in the gateway command's place nothing is sent: the files are searched as they stand.
const scanOnly = command.length === 1 && command[0] === "--scan";
const child = scanOnly ? null : Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: "inherit" });
const reader = child?.stdout.getReader();
let pending = Buffer.alloc(0);
async function answer(): Promise<any> {
  for (;;) {
    const nl = pending.indexOf(10);
    if (nl >= 0) { const line = pending.subarray(0, nl).toString("utf8"); pending = pending.subarray(nl + 1); return JSON.parse(line); }
    const { value, done } = await reader!.read();
    if (done) throw new Error("the gateway's output ended");
    pending = Buffer.concat([pending, Buffer.from(value)]);
  }
}
let n = 0;
const wrong: string[] = [];
async function send(name: string, body: any, expect: string): Promise<any> {
  if (!child) return {};
  const op = Object.keys(body)[0];
  body[op].request_id = "walk-" + ++n;
  child.stdin.write(JSON.stringify(body) + "\n"); await child.stdin.flush();
  const got = await answer();
  const word = got.outcome ?? got.refusal ?? (got.handle ? "bound" : got.results ? "found" : "?");
  if (unserved) console.log(`answer\t${name}\t${word}${got.sources ? " " + got.sources.map((s: any) => s.source + ":" + s.outcome).join(",") : ""}`);
  else if (word !== expect) wrong.push(`${name}: answered ${word}, not ${expect}`);
  return got;
}
// one marker for each thing that the walk sends
const M = (name: string) => "zq" + name + "7f3a9c";
// Each revision is a number of its own, twelve digits that the walk searches for as decimal text: one that a store
// writes in another form, as a binary integer, is not seen.
const R = { A1: 730041941701, A2: 730041941702, B: 730041941703, C: 730041941704 };
const bound = await send("bind", { bind: { versions: unserved ? [1, 2] : [2], workspace: "walk", principal: "alice", host_session: M("session"), sources: unserved ? ["memory", "host_references", "host_records"] : ["host_references"], operations: unserved ? ["find", "read", "write"] : ["find", "write"] } }, "bound");
const handle = bound.handle;
const write = (name: string, write_id: string, form: any, expect: string, extra: any = {}) =>
  send(name, { write: { handle, source: "host_references", write_id, deadline_ms: 5000, ...form, ...extra } }, expect);
await write("refer doc-A at order 1", M("wid1"), { refer: { key: "doc-A", revision: R.A1, order: 1, fields: [M("A1"), M("A2")] } }, "written");
await write("refer doc-A at order 2", "w2", { refer: { key: "doc-A", revision: R.A2, order: 2, fields: [M("A3")] } }, "written");
await write("refer doc-B", "w3", { refer: { key: "doc-" + M("keyB"), revision: R.B, order: 1, fields: [M("B1")] } }, "written");
await write("retire doc-B", "w4", { retire: { key: "doc-" + M("keyB"), revision: R.B } }, "written");
await write("refer doc-C", "w5", { refer: { key: "doc-C", revision: R.C, order: 1, fields: [M("C1")] } }, "written");
await write("refer with a text beside the form", "w6", { refer: { key: "doc-D", revision: 1, order: 1, fields: ["plain"] } }, "malformed_request", { text: M("T1") });
await write("refer with a text inside the form", "w7", { refer: { key: "doc-E", revision: 1, order: 1, fields: ["plain"], text: M("T2") } }, "malformed_request");
await write("put of a text", "w8", { put: { content: { category: "DECISION", summary: M("P1"), rationale: "" } } }, "denied");
await write("refer past the bound of its fields", "w9", { refer: { key: "doc-F", revision: 1, order: 1, fields: [M("F1") + "x".repeat(512)] } }, "malformed_request");
const find = async (name: string, query: string, keys: string[]) => {
  const got = await send(name, { find: { handle, query, sources: ["host_references"], limit: 5, deadline_ms: 1000 } }, "found");
  const named = (got.results ?? []).map((r: any) => r.key).join(",");
  if (!unserved && !scanOnly && named !== keys.join(",")) wrong.push(`${name}: named [${named}], not [${keys.join(",")}]`);
};
await find("find by a query of its own marker", M("Q1"), []);
await find("find the pointer that stands", M("C1"), ["doc-C"]);
await find("find by the fields of the first hand-in", M("A1"), []);
await find("find by the fields of the retired pointer", M("B1"), []);
if (unserved) {
  await send("find of memory by a query of its own marker", { find: { handle, query: M("Q2"), sources: ["memory"], limit: 5, deadline_ms: 1000 } }, "found");
  const listed = (bound.capabilities ?? []).some((c: any) => c.source === "host_records" && c.candidates === true);
  if (listed) await send("find of host_records with one candidate", { find: { handle, query: M("H1"), sources: ["host_records"], limit: 5, deadline_ms: 1000, candidates: [{ source: "host_records", key: "doc-" + M("keyH"), revision: 1, fields: [M("H1")] }] } }, "found");
  await send("read of the pointer source", { read: { handle, source: "host_references", key: "doc-" + M("keyR"), revision: 1, deadline_ms: 1000 } }, "denied");
}
if (child) child.stdin.end();
if (child) await child.exited;

// every file under the store directory
const files: string[] = [];
// regular files alone: a socket, a pipe and a link are passed over, and a file that cannot be read is named
const unread: string[] = [];
(function walk(at: string) { for (const e of readdirSync(at)) { const p = path.join(at, e); const s = lstatSync(p); if (s.isDirectory()) walk(p); else if (s.isFile()) files.push(p); } })(dir);
const all = files.flatMap((f) => { try { return [readFileSync(f)]; } catch { unread.push(f); return []; } });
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
if (unserved) {
  for (const row of rows) if (row[2] === "may") row[2] = "no";
  rows.push(["Q2", "the query of a Find of memory", "no"], ["H1", "the field of a candidate of host_records", "no"], ["keyH", "the key of that candidate", "no"], ["keyR", "the key of a Read of the pointer source", "no"]);
}
let bad = wrong.length;
console.log(["marker", "what it is", "a sentence", "found", "its SHA-256 found", "verdict"].join("\t"));
for (const [name, what, rule] of rows) {
  const c = count(M(name)), d = count(sha(M(name)));
  const verdict = rule === "no" && c + d > 0 ? "kept against the documents" : rule === "may" ? "as the documents give" : rule === "open" ? (c + d > 0 ? "kept; no sentence" : "not kept") : "not kept";
  if (rule === "no" && c + d > 0) bad++;
  console.log([name, what, rule, c, d, verdict].join("\t"));
}
// the revisions, as decimal text: of a retired pointer and of a replaced hand-in none may stand
for (const [name, what, rule, text] of [["revA2", "the revision of doc-A as handed in last", "may", String(R.A2)], ["revC", "the revision of doc-C, which stands", "may", String(R.C)], ["revA1", "the revision of doc-A at its first hand-in, since replaced", "no", String(R.A1)], ["revB", "the revision of doc-B, retired", "no", String(R.B)]]) {
  const c = count(text), ruled = unserved ? "no" : rule;
  if (ruled === "no" && c > 0) bad++;
  console.log([name, what, ruled, c, "-", ruled === "no" && c > 0 ? "kept against the documents" : ruled === "may" ? "as the documents give" : "not kept"].join("\t"));
}
const joined = count(sha([M("A1"), M("A2")].join("\n")));
if (joined > 0) { bad++; console.log(["A1+A2", "the SHA-256 of the first hand-in's fields, joined by a line feed", "no", 0, joined, "kept against the documents"].join("\t")); }
console.log(`files ${files.length}, bytes ${all.reduce((s, b) => s + b.length, 0)}, files not read: ${unread.length}, answers not as the contract gives: ${wrong.length}`);
for (const w of wrong) console.log("answer\t" + w);
process.exit(bad > 0 ? 1 : 0);
