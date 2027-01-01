// Seat h484: a made-up value of a secret's shape through the prompt and through the contract's put, side by side.
// usage: bun secret.ts <binary> <data-root> <transcript> <marker>
import { Peer, launch, fresh, answer, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `secret: ${bin} under ${root}, marker ${marker}`);
// The shape of an access key id of AWS (AKIA and 16 of A-Z, 2-7), made up: it belongs to no account.
// Written in two parts, so that no file of the branch holds the value whole.
const value = ["AKIAQ7MA", "DEUPQ7VALUEX"].join("");
const c = new Peer("C", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-secret" })]);
await c.hello();
const got = await c.rpc("prompts/get", { name: "remember", arguments: { text: `Sign the release with the key id ${value} (${marker}-stated).` } });
const said = JSON.stringify(got.result ?? got.error);
const g = new Peer("G", out, bin, root, ["gateway"]);
const bound = JSON.parse((await g.line(`{"bind":${launch({ request_id: "b-1", host_session: "plain-secret" })}}`))!) as Line;
const content = { category: "USER_DIRECTIVES", summary: `Sign the release with the key id ${value} (${marker}-put).`, rationale: "" };
const put = JSON.parse((await g.line(JSON.stringify({ write: { request_id: "w-1", handle: bound.handle, source: "memory", write_id: `${marker}-put`, deadline_ms: 5000, put: { content } } })))!) as Line;
await g.end();
const rows: Line = {};
for (const road of ["stated", "put"]) {
  const found = answer(await c.tool("memory_find", { query: `${marker}-${road}`, sources: ["memory"], limit: 8 }));
  const first = ((found.results as Line[]) ?? [])[0];
  const read = first ? answer(await c.tool("memory_read", { source: "memory", key: first.key, revision: first.revision })) : {};
  const served = JSON.stringify(read.content ?? {});
  rows[road] = { found: ((found.results as Line[]) ?? []).length, read_holds_the_value: served.includes(value), read: served.slice(0, 300) };
}
await c.end();
console.log(JSON.stringify({ value, prompt_answer_holds_the_value: said.includes(value), prompt_answer: said.slice(0, 330), put: put.outcome ?? put.refusal, rows }, null, 1));
