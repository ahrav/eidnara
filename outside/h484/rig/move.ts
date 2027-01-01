// Seat h484: a workspace with a person's statement, a marked one and an agent's record, handed to a second data root
// by the operator's archive, export and import; what the second root serves.
// usage: bun move.ts <binary> <from-root> <to-root> <transcript> <marker>
import { Peer, launch, fresh, answer, S, type Line } from "./peer.ts";

const [bin, from, to, out, marker] = process.argv.slice(2);
fresh(out, `move: ${bin} from ${from} to ${to}, marker ${marker}`);
const ws = "ws-h484-move";
const host = (root: string, args: string[]) => {
  const run = Bun.spawnSync([`${S}/host.sh`, bin, root, ...args], { stdin: "ignore" });
  return `${run.exitCode}: ${(run.stdout.toString().trim() || run.stderr.toString().trim()).slice(0, 200)}`;
};
const rows = async (root: string, name: string) => {
  const peer = new Peer(name, out, bin, root, ["gateway", "--tools", launch({ workspace: ws, host_session: `tools-${name}` })]);
  await peer.hello();
  const found = (answer(await peer.tool("memory_find", { query: marker, sources: ["memory"], limit: 8 })).results as Line[]) ?? [];
  const read: unknown[] = [];
  for (const result of found) {
    const got = answer(await peer.tool("memory_read", { source: "memory", key: result.key, revision: result.revision }));
    read.push({ key: String(result.key).slice(0, 12), summary: String((got.content as Line).summary).slice(0, 60), provenance: got.provenance });
  }
  await peer.end();
  return read;
};
const c = new Peer("C", out, bin, from, ["gateway", "--tools", launch({ workspace: ws, host_session: "tools-move" })]);
await c.hello();
const key = (reply: Line) => /key `([^`]+)`/.exec(JSON.stringify(reply.result))?.[1] as string;
await c.rpc("prompts/get", { name: "remember", arguments: { text: `Keep the wire names stable (${marker}).` } });
const stale = key(await c.rpc("prompts/get", { name: "remember", arguments: { text: `Ship on Fridays (${marker}).` } }));
await c.rpc("prompts/get", { name: "mark_stale", arguments: { key: stale, revision: "1" } });
await c.end();
const g = new Peer("G", out, bin, from, ["gateway"]);
const bound = JSON.parse((await g.line(`{"bind":${launch({ request_id: "b-1", workspace: ws, host_session: "plain-move" })}}`))!) as Line;
await g.line(JSON.stringify({ write: { request_id: "w-1", handle: bound.handle, source: "memory", write_id: `${marker}-agent`, deadline_ms: 5000, put: { content: { category: "USER_DIRECTIVES", summary: `The agent noted the deploy host (${marker}).`, rationale: "" } } } }));
await g.end();
const before = await rows(from, "before");
const file = `${S}/out/moved-${marker}.jsonl`;
const acts = {
  archive: host(from, ["workspace", "archive", "--workspace", ws, "--operator", "h484"]),
  export: host(from, ["workspace", "export", "--workspace", ws, "--operator", "h484", "--to", file]),
  import_without_the_person: host(to, ["workspace", "import", "--workspace", ws, "--operator", "h484", "--from", file]),
};
const without = await rows(to, "without");
const acts2 = { import_with_the_person: host(to, ["workspace", "import", "--workspace", ws, "--operator", "h484", "--from", file, "--principal", "me=me"]) };
const after = await rows(to, "after");
console.log(JSON.stringify({ before, acts, in_the_second_root_without_the_person: without, acts2, in_the_second_root: after }, null, 1));
