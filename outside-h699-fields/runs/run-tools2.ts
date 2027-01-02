// run-tools2.ts: the tool mode's `memory_write` on a note that Pi's memory tool keeps for the launch's principal alone,
// and on a note of the workspace: the answer's text blocks, as a model gets them (host2.sh, the mapped project).
import { writeFileSync } from "node:fs";
import { Lines } from "./gw";

const OUT = "/data/tsw/tmp/h699.wuYfzp/run";
const bind = {
    request_id: "launch",
    versions: [1, 2],
    workspace: "ws-roads",
    principal: "mirel",
    host_session: "tools-mirel-2",
    sources: ["memory"],
    operations: ["find", "read", "write"],
    directory: "/data/tsw/tmp/h699.wuYfzp/proj2",
    existing_project: true,
};
const server = new Lines("tools-mirel", ["gateway", "--tools", JSON.stringify(bind)]);
let id = 0;
const call = (method: string, params?: unknown) => server.ask({ jsonrpc: "2.0", id: ++id, method, ...(params === undefined ? {} : { params }) });
await call("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h699", version: "0" } });
server.tell({ jsonrpc: "2.0", method: "notifications/initialized" });
const tool = async (name: string, args: unknown) => (await call("tools/call", { name, arguments: args })).result;
const seen: Record<string, unknown> = {};

const own = (await tool("memory_find", { query: "cq02", sources: ["memory"], limit: 8 })).structuredContent.results[0];
seen.own_found = own;
seen.own_correct = await tool("memory_write", {
    source: "memory",
    write_id: "h699-tools-own-correct-1",
    correct: { key: own.key, revision: own.revision, content: { category: "PROJECT_RULES", summary: "Open every report for me in the terminal cq02.", rationale: "" } },
});
seen.put = await tool("memory_write", {
    source: "memory",
    write_id: "h699-tools-put-1",
    put: { content: { category: "PROJECT_RULES", summary: "The release notes are written in British English cq07.", rationale: "" } },
});
const shared = (await tool("memory_find", { query: "cq07", sources: ["memory"], limit: 8 })).structuredContent.results[0];
seen.shared_correct = await tool("memory_write", {
    source: "memory",
    write_id: "h699-tools-shared-correct-1",
    correct: { key: shared.key, revision: shared.revision, content: { category: "PROJECT_RULES", summary: "The release notes are written in American English cq07.", rationale: "" } },
});
seen.own_after = (await tool("memory_find", { query: "cq02", sources: ["memory"], limit: 8 })).structuredContent.results;
await server.close();
writeFileSync(`${OUT}/run-tools2-seen.json`, JSON.stringify(seen, null, 1));
for (const key of ["own_correct", "put", "shared_correct"]) {
    const result = seen[key] as { content: { text: string }[] };
    console.log(`## ${key}`);
    result.content.forEach((block, at) => console.log(`block ${at + 1}: ${block.text}`));
}
