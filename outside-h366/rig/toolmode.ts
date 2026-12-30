// The tool mode over more than one source: a launch that lists an alias beside `memory`, and one `memory_find` over
// both, for the person's own rule (written first) and the organization's rule on the same word (written later).
// Usage: H366_BUILD=<build> bun toolmode.ts <data-root-name>
import { BUILD, Lines, put, seed, startDaemon, stopDaemon } from "./lib";

const [root] = process.argv.slice(2);
await startDaemon(root);
await seed(root, put("proj", "toolqo-own", "toolqo: indent with tabs", "aun"));
await seed(root, put("ws-org", "toolqo-org", "toolqo: indent with spaces"));
for (const [sources, operations] of [
    [["memory", "org"], ["find", "read"]],
    [["memory", "org"], ["find", "read", "reach"]],
] as const) {
    const bind = { request_id: "launch", versions: [1, 2], workspace: "proj", principal: "aun", host_session: "tools-1", sources, operations };
    const tools = new Lines(root, ["gateway", "--tools", JSON.stringify(bind)]);
    const hello = await tools.exchange({ jsonrpc: "2.0", id: 0, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h366", version: "0" } } });
    console.log(`build ${BUILD}; launch ${JSON.stringify(bind)}`);
    console.log(`initialize: ${JSON.stringify(hello.answer).slice(0, 300)}`);
    tools.write({ jsonrpc: "2.0", method: "notifications/initialized" });
    const call = { jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "memory_find", arguments: { query: "toolqo", sources: ["memory", "org"], limit: 2 } } };
    const { answer } = await tools.exchange(call);
    console.log(`memory_find over memory and org: ${JSON.stringify(answer.result?.structuredContent ?? answer).slice(0, 900)}`);
    console.log(`exit ${await tools.close()}; standard error: ${(await tools.stderr).trim().slice(0, 400)}`);
}
await stopDaemon(root, true);
