// run-tools.ts: the tool mode (`eidnara-host gateway --tools '<bind>'`) as a model's harness gets it, bound as alice and as bob.
import { writeFileSync } from "node:fs";
import { Lines } from "./gw";

const WS = process.argv[2] ?? "ws-h699-a";
const OUT = "/data/tsw/tmp/h699.wuYfzp/run";
const all: Record<string, unknown> = {};

async function asPerson(principal: string): Promise<void> {
    const bind = { request_id: "launch", versions: [1, 2], workspace: WS, principal, host_session: `tools-${principal}`, sources: ["memory"], operations: ["find", "read", "write"] };
    const server = new Lines(`tools-${principal}`, ["gateway", "--tools", JSON.stringify(bind)]);
    let id = 0;
    const call = (method: string, params?: unknown) => server.ask({ jsonrpc: "2.0", id: ++id, method, ...(params === undefined ? {} : { params }) });
    await call("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h699", version: "0" } });
    server.tell({ jsonrpc: "2.0", method: "notifications/initialized" });
    const seen: Record<string, unknown> = {};
    for (const token of ["zq01", "zq02", "zq03"]) {
        const found = await call("tools/call", { name: "memory_find", arguments: { query: token, sources: ["memory"], limit: 8 } });
        const results = found.result?.structuredContent?.results ?? [];
        const reads = [];
        for (const { key, revision } of results) reads.push(await call("tools/call", { name: "memory_read", arguments: { source: "memory", key, revision } }));
        seen[token] = { found: found.result, reads: reads.map((read) => read.result) };
    }
    all[principal] = seen;
    await server.close();
}

await asPerson("alice");
await asPerson("bob");
writeFileSync(`${OUT}/run-tools-seen.json`, JSON.stringify(all, null, 1));
