// tools-list.ts: the tool mode's own listing of its tools, as a harness gets it (host.sh, workspace ws-h699-a, alice).
import { writeFileSync } from "node:fs";
import { Lines } from "./gw";
const bind = { request_id: "launch", versions: [1, 2], workspace: "ws-h699-a", principal: "alice", host_session: "tools-list", sources: ["memory"], operations: ["find", "read", "write"] };
const server = new Lines("tools-list", ["gateway", "--tools", JSON.stringify(bind)]);
await server.ask({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h699", version: "0" } } }, true);
server.tell({ jsonrpc: "2.0", method: "notifications/initialized" });
const listed = await server.ask({ jsonrpc: "2.0", id: 2, method: "tools/list" }, true);
writeFileSync("/data/tsw/tmp/h699.wuYfzp/run/tools-list.json", JSON.stringify(listed, null, 1));
for (const tool of listed.result.tools) console.log(`${tool.name}: description of ${tool.description.length} characters`);
await server.close();
