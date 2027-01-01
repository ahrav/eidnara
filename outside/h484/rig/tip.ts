// Seat h484: what the default branch's build answers a client that asks for the protocol's other request classes,
// and what the contract's own explicit write stores. usage: bun tip.ts <binary> <data-root> <transcript>
import { Peer, launch, fresh, answer, type Line } from "./peer.ts";

const [bin, root, out] = process.argv.slice(2);
fresh(out, `tip: ${bin} under ${root}`);

// 1. The tool mode: the handshake and each request class.
const a = new Peer("A", out, bin, root, ["gateway", "--tools", launch()]);
const hello = await a.hello();
const listed = await a.rpc("tools/list");
const tools = ((listed.result as Line).tools as Line[]).map((tool) => tool.name);
await a.rpc("prompts/list");
await a.rpc("prompts/get", { name: "remember", arguments: { text: "Always run the unit tests before a commit." } });
await a.rpc("resources/list");
await a.rpc("resources/read", { uri: "eidnara://memory" });
await a.tool("remember", { text: "Always run the unit tests before a commit." });
await a.tool("memory_write", { source: "memory", write_id: "w-1", put: { content: { category: "USER_DIRECTIVES", summary: "x", rationale: "" } } });
await a.end();

// 2. The contract's write, as a gateway without --tools serves it under version 2: the explicit memory of a host.
const g = new Peer("G", out, bin, root, ["gateway"]);
const bound = JSON.parse((await g.line(`{"bind":${launch({ request_id: "b-1", host_session: "plain-1" })}}`))!) as Line;
const handle = bound.handle as string;
const put = JSON.parse(
  (await g.line(
    JSON.stringify({
      write: {
        request_id: "w-1",
        handle,
        source: "memory",
        write_id: "h484-put-1",
        deadline_ms: 5000,
        put: { content: { category: "USER_DIRECTIVES", summary: "Always run the unit tests before a commit (quillfeather).", rationale: "" } },
      },
    }),
  ))!,
) as Line;
await g.end();

// 3. A second server of the tool mode finds and reads it.
const b = new Peer("B", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-2" })]);
await b.hello();
const found = answer(await b.tool("memory_find", { query: "quillfeather", sources: ["memory"], limit: 8 }));
const first = ((found.results as Line[]) ?? [])[0];
let read: Line = {};
if (first) read = answer(await b.tool("memory_read", { source: first.source, key: first.key, revision: first.revision }));
await b.end();

console.log(
  JSON.stringify({
    capabilities: (hello.result as Line).capabilities,
    tools,
    put: put.outcome ?? put.refusal,
    found: ((found.results as Line[]) ?? []).length,
    provenance: read.provenance,
    category: (read.content as Line | undefined)?.category,
  }),
);
