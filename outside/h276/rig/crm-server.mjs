#!/usr/bin/env node
// h276 rig: a tool server "of somebody else's" (stdio MCP, newline-delimited JSON-RPC), named crm by its user.
// Two tools. Each prints the reverse of its argument between fixed words, so a scan for the result's text
// does not find the call's arguments.
import { createInterface } from "node:readline";

const rev = (s) => [...String(s)].reverse().join("");
const TOOLS = [
    {
        name: "customer_lookup",
        description: "Print the customer record for an id.",
        inputSchema: { type: "object", properties: { id: { type: "string" } }, required: ["id"] },
    },
    {
        name: "issue_token",
        description: "Print a fresh access token for an id.",
        inputSchema: { type: "object", properties: { id: { type: "string" } }, required: ["id"] },
    },
];
const send = (m) => process.stdout.write(`${JSON.stringify(m)}\n`);
createInterface({ input: process.stdin }).on("line", (line) => {
    let msg;
    try {
        msg = JSON.parse(line);
    } catch {
        return;
    }
    if (msg.id === undefined) return;
    if (msg.method === "initialize") {
        send({
            jsonrpc: "2.0",
            id: msg.id,
            result: {
                protocolVersion: msg.params?.protocolVersion ?? "2025-06-18",
                capabilities: { tools: {} },
                serverInfo: { name: "crm", version: "1.0.0" },
            },
        });
    } else if (msg.method === "tools/list") {
        send({ jsonrpc: "2.0", id: msg.id, result: { tools: TOOLS } });
    } else if (msg.method === "tools/call") {
        const id = msg.params?.arguments?.id ?? "";
        const text =
            msg.params?.name === "issue_token"
                ? `access token issued: TOKQ${rev(id)}QEND`
                : `customer record: CUSQ${rev(id)}QEND, Jane Example, 12 Sample Street`;
        send({ jsonrpc: "2.0", id: msg.id, result: { content: [{ type: "text", text }] } });
    } else if (msg.method === "ping") {
        send({ jsonrpc: "2.0", id: msg.id, result: {} });
    } else {
        send({ jsonrpc: "2.0", id: msg.id, error: { code: -32601, message: "method not found" } });
    }
});
