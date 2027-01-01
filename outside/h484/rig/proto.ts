// Seat h484: the prototype's prompt, by runs. usage: bun proto.ts <binary> <data-root> <transcript> <marker>
// <marker> is a made-up word that the statement holds, so each run finds its own record.
import { Peer, launch, fresh, answer, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `prototype: ${bin} under ${root}, marker ${marker}`);
const text = `Always run the unit tests before a commit (${marker}).`;
const table: Record<string, unknown> = {};

// 1. A person hands in a statement through the prompt; a tool call cannot.
const c = new Peer("C", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-c" })]);
const hello = await c.hello();
table.capabilities = (hello.result as Line).capabilities;
const listed = await c.rpc("prompts/list");
table.prompts = (((listed.result as Line | undefined)?.prompts as Line[]) ?? []).map((prompt) => prompt.name);
const got = await c.rpc("prompts/get", { name: "remember", arguments: { text } });
const message = ((got.result as Line | undefined)?.messages as Line[] | undefined)?.[0];
table.first = got.error ?? (message?.content as Line | undefined)?.text;
const again = await c.rpc("prompts/get", { name: "remember", arguments: { text: `  ${text}\n` } });
table.again_equal = JSON.stringify(again.result) === JSON.stringify(got.result);
table.tool_named_remember = (await c.tool("remember", { text })).error;
table.unknown_prompt = (await c.rpc("prompts/get", { name: "forget", arguments: { text } })).error;
table.no_text = (await c.rpc("prompts/get", { name: "remember" })).error;
table.empty_text = (await c.rpc("prompts/get", { name: "remember", arguments: { text: "  " } })).error;
table.other_argument = (await c.rpc("prompts/get", { name: "remember", arguments: { text, source_kind: "user" } })).error;
table.text_not_a_string = (await c.rpc("prompts/get", { name: "remember", arguments: { text: 7 } })).error;
await c.end();

// 2. A second server finds and reads it.
const d = new Peer("D", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-d" })]);
await d.hello();
const found = answer(await d.tool("memory_find", { query: marker, sources: ["memory"], limit: 8 }));
const results = (found.results as Line[]) ?? [];
table.found = results.length;
table.found_label = results[0]?.label ?? "(none)";
let read: Line = {};
if (results[0]) read = answer(await d.tool("memory_read", { source: "memory", key: results[0].key, revision: results[0].revision }));
table.read_provenance = read.provenance;
table.read_content = read.content;
await d.end();

// 3. The contract's write, the model's road behind #2080's tool, against the person's record, and beside it.
const g = new Peer("G", out, bin, root, ["gateway"]);
const bound = JSON.parse((await g.line(`{"bind":${launch({ request_id: "b-1", host_session: "plain-g" })}}`))!) as Line;
const handle = bound.handle as string;
const write = async (id: string, write_id: string, form: Line) =>
  JSON.parse((await g.line(JSON.stringify({ write: { request_id: id, handle, source: "memory", write_id, deadline_ms: 5000, ...form } })))!) as Line;
if (results[0]) {
  const pair = { key: results[0].key, revision: results[0].revision };
  const content = { category: "USER_DIRECTIVES", summary: `Never run the unit tests (${marker}).`, rationale: "" };
  const corrected = await write("w-correct", `${marker}-correct`, { correct: { ...pair, content } });
  table.contract_correct = corrected.outcome ?? corrected.refusal;
  const retired = await write("w-retire", `${marker}-retire`, { retire: pair });
  table.contract_retire = retired.outcome ?? retired.refusal;
}
// The model takes the write_id that the prompt's line names and the same content: another record, the agent's.
const stated = (got.result as Line | undefined) ? /key `([^`]+)`/.exec(String(table.first))?.[1] : undefined;
const digest = /"write_id":"(stated-[0-9a-f]+)"/.exec(JSON.stringify(await Bun.file(`${out}.C.err`).text())) ?? null;
table.log_holds_write_id = digest !== null;
const squat = await write("w-squat", `${marker}-squat`, { put: { content: { category: "USER_DIRECTIVES", summary: text, rationale: "" } } });
table.contract_put_same_words = { outcome: squat.outcome ?? squat.refusal, same_key_as_the_statement: squat.key === stated };
await g.end();

// 4. The statement still reads as it was handed in.
const e = new Peer("E", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-e" })]);
await e.hello();
const after = answer(await e.tool("memory_find", { query: marker, sources: ["memory"], limit: 8 }));
table.found_after = ((after.results as Line[]) ?? []).map((result) => `${result.key}@${result.revision}:${result.label ?? "no label"}`);
await e.end();

// 5. Bindings that cannot write list no prompt and answer as the default branch does.
for (const [name, over] of [
  ["version_1", { versions: [1] }],
  ["no_write_word", { operations: ["find", "read"] }],
] as const) {
  const p = new Peer(name, out, bin, root, ["gateway", "--tools", launch({ host_session: `tools-${name}`, ...over })]);
  const said = await p.hello();
  const list = await p.rpc("prompts/list");
  const get = await p.rpc("prompts/get", { name: "remember", arguments: { text } });
  table[name] = { capabilities: (said.result as Line).capabilities, list: list.error, get: get.error };
  await p.end();
}

console.log(JSON.stringify(table, null, 1));
