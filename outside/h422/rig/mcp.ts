// mcp.ts: seat h383's client of the gateway's tool mode, as a tool-only harness stands: it starts
// `eidnara-host gateway --tools '<bind>'` (the README's launch), speaks revision 2025-11-25 of the Model Context
// Protocol on its standard streams, lists the tools once and makes each call of the list, one at a time.
//
//   bun mcp.ts <eidnara-host> '<bind json>' '<json array of calls>'
//
// A call: {"label": "...", "name": "memory_find", "arguments": {...}} ; {"list": true} prints the tools' names.
// One JSON line an answer on standard output; the server's standard error is printed behind the calls.
import { spawn } from "node:child_process";

const [hostBin, bind, callsJson] = process.argv.slice(2);
const child = spawn(hostBin, ["gateway", "--tools", bind], { stdio: ["pipe", "pipe", "pipe"], env: process.env });
let stderr = "";
child.stderr.on("data", (chunk) => (stderr += String(chunk)));
let buffer = "";
const waiting = new Map<number, (value: any) => void>();
child.stdout.on("data", (chunk) => {
    buffer += String(chunk);
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        const line = buffer.slice(0, at);
        buffer = buffer.slice(at + 1);
        if (!line.trim()) continue;
        const message = JSON.parse(line);
        waiting.get(message.id)?.(message);
        waiting.delete(message.id);
    }
});
let exited: number | null | undefined;
child.on("exit", (code) => {
    exited = code;
    for (const done of waiting.values()) done({ ended: code });
});
let nextId = 1;
const request = (method: string, params: unknown) =>
    new Promise<any>((resolve) => {
        const id = nextId++;
        waiting.set(id, resolve);
        if (exited !== undefined) return resolve({ ended: exited });
        child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
        setTimeout(() => resolve({ timedOut: method }), 15_000);
    });
const hello = await request("initialize", {
    protocolVersion: "2025-11-25",
    capabilities: {},
    clientInfo: { name: "h383-rig", version: "0" },
});
if (hello.ended !== undefined || hello.timedOut) {
    console.log(JSON.stringify({ launch: "no handshake", hello, stderr: stderr.trim() }));
    process.exit(0);
}
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
for (const call of JSON.parse(callsJson) as Record<string, any>[]) {
    if (call.list) {
        const listed = await request("tools/list", {});
        console.log(JSON.stringify({ label: call.label, tools: listed.result?.tools?.map((t: any) => t.name) }));
        continue;
    }
    const answer = await request("tools/call", { name: call.name, arguments: call.arguments });
    const result = answer.result;
    console.log(
        JSON.stringify({
            label: call.label,
            isError: result?.isError,
            structuredContent: result?.structuredContent,
            texts: result?.content?.slice(1).map((c: any) => c.text),
            error: answer.error,
        }),
    );
}
child.stdin.end();
await new Promise((resolve) => setTimeout(resolve, 300));
console.log(JSON.stringify({ stderr: stderr.trim().split("\n") }));
process.exit(0);
