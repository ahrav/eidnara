// Seat h484: the person's mark through the second prompt. usage: bun mark.ts <binary> <data-root> <transcript> <marker>
import { Peer, launch, fresh, answer, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `mark: ${bin} under ${root}, marker ${marker}`);
const table: Record<string, unknown> = {};
const c = new Peer("C", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-mark" })]);
const hello = await c.hello();
table.capabilities = (hello.result as Line).capabilities;
table.prompts = ((((await c.rpc("prompts/list")).result as Line).prompts as Line[]) ?? []).map((prompt) => `${prompt.name}(${(prompt.arguments as Line[]).map((a) => a.name).join(",")})`);
const text = (reply: Line) => reply.error ?? ((((reply.result as Line).messages as Line[])[0].content as Line).text as string);
const find = async (query: string) => (((answer(await c.tool("memory_find", { query, sources: ["memory"], limit: 8 })).results as Line[]) ?? []).map((r) => `${r.key}@${r.revision}:${r.label ?? "no label"}`));
const read = async (key: string, revision: number) => {
  const got = answer(await c.tool("memory_read", { source: "memory", key, revision }));
  return { outcome: got.outcome, provenance: got.provenance };
};

// The person states a rule and takes it back.
const said = String(text(await c.rpc("prompts/get", { name: "remember", arguments: { text: `Squash before merging (${marker}).` } })));
const key = /key `([^`]+)`/.exec(said)?.[1] as string;
table.before = { find: await find(marker), read: await read(key, 1) };
table.mark = text(await c.rpc("prompts/get", { name: "mark_stale", arguments: { key, revision: "1" } }));
table.after = { find: await find(marker), read: await read(key, 1) };
table.mark_again = text(await c.rpc("prompts/get", { name: "mark_stale", arguments: { key, revision: 1 } }));

// What a mark does not take.
table.no_such_key = text(await c.rpc("prompts/get", { name: "mark_stale", arguments: { key: "mem_00000000000000000000000000000000", revision: "1" } }));
table.another_revision = text(await c.rpc("prompts/get", { name: "mark_stale", arguments: { key, revision: "2" } }));
table.no_revision = text(await c.rpc("prompts/get", { name: "mark_stale", arguments: { key } }));
table.revision_in_words = text(await c.rpc("prompts/get", { name: "mark_stale", arguments: { key, revision: "one" } }));
table.tool_named_mark_stale = (await c.tool("mark_stale", { key, revision: 1 })).error;

// The person marks a memory that the agent wrote by the contract's put.
const g = new Peer("G", out, bin, root, ["gateway"]);
const bound = JSON.parse((await g.line(`{"bind":${launch({ request_id: "b-1", host_session: "plain-mark" })}}`))!) as Line;
const put = JSON.parse((await g.line(JSON.stringify({ write: { request_id: "w-1", handle: bound.handle, source: "memory", write_id: `${marker}-agent`, deadline_ms: 5000, put: { content: { category: "USER_DIRECTIVES", summary: `The agent noted: rebase, never merge (${marker}-agent).`, rationale: "" } } } })))!) as Line;
await g.end();
table.agents_before = await find(`${marker}-agent`);
table.mark_the_agents = text(await c.rpc("prompts/get", { name: "mark_stale", arguments: { key: put.key, revision: "1" } }));
table.agents_after = await find(`${marker}-agent`);
await c.end();
console.log(JSON.stringify(table, null, 1));
