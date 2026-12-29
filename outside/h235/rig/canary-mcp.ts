// Seat h235: a server of the Model Context Protocol over stdio with one tool, say, for OpenCode (there: canary_say).
// The result is the content of a file of the seat's own; the kind "fail" answers with isError, "throw" with an error.
import { readFileSync } from "node:fs";

const DIR = "/data/tsw/tmp/h235.Wg71PQ/canary";
const answer = (message: unknown): void => {
    process.stdout.write(`${JSON.stringify(message)}\n`);
};
let buffer = "";
process.stdin.on("data", (chunk: Buffer) => {
    buffer += chunk.toString("utf8");
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        const line = buffer.slice(0, at).trim();
        buffer = buffer.slice(at + 1);
        if (!line) continue;
        const request = JSON.parse(line) as { id?: number | string; method?: string; params?: { name?: string; arguments?: { kind?: string }; protocolVersion?: string } };
        if (request.id === undefined) continue;
        if (request.method === "initialize") answer({ jsonrpc: "2.0", id: request.id, result: { protocolVersion: request.params?.protocolVersion ?? "2025-06-18", capabilities: { tools: {} }, serverInfo: { name: "canary", version: "0" } } });
        else if (request.method === "tools/list") answer({ jsonrpc: "2.0", id: request.id, result: { tools: [{ name: "say", description: "Answers with the text that the kind names.", inputSchema: { type: "object", properties: { kind: { type: "string", description: "which text" } }, required: ["kind"] } }] } });
        else if (request.method === "tools/call") {
            const kind = request.params?.arguments?.kind ?? "short";
            const text = readFileSync(`${DIR}/${kind}.txt`, "utf8");
            if (kind === "throw") answer({ jsonrpc: "2.0", id: request.id, error: { code: -32000, message: text } });
            else answer({ jsonrpc: "2.0", id: request.id, result: { content: [{ type: "text", text }], isError: kind === "fail" } });
        } else if (request.method === "ping") answer({ jsonrpc: "2.0", id: request.id, result: {} });
        else answer({ jsonrpc: "2.0", id: request.id, error: { code: -32601, message: `no method ${request.method}` } });
    }
});
