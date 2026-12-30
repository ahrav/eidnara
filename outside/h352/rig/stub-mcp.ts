// A server of seat h352 that is no product code: it speaks the tool protocol's handshake on standard input and output
// and answers `initialize` with `instructions` of a set length, so that a run tells what a harness hands its model of
// that member, whatever the product does. Run: STUB_INSTR=<chars> STUB_DESC=<chars> bun stub-mcp.ts
// STUB_TEXT=<text> gives the instructions word for word, a backslash and an n in it as a line feed.
// STUB_DELAY_MS=<ms> holds the answer to `initialize` back that long.
// The text is numbered lines, `H352I-0001 …` for the instructions and `H352D-0001 …` for the tool's description, so
// the last number in a model request tells where the harness cut.
import { createInterface } from "node:readline";

const numbered = (tag: string, chars: number): string => {
    let text = "";
    for (let n = 1; text.length < chars; n++) text += `${tag}-${String(n).padStart(4, "0")} the reed warbler nests low.\n`;
    return text.slice(0, chars);
};
const instr = Number(process.env.STUB_INSTR ?? 0);
const desc = Number(process.env.STUB_DESC ?? 60);
const reply = (id: unknown, result: unknown): void => {
    process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id, result })}\n`);
};
for await (const line of createInterface({ input: process.stdin })) {
    let message: { id?: unknown; method?: string } = {};
    try {
        message = JSON.parse(line);
    } catch {
        continue;
    }
    if (message.id === undefined) continue;
    if (message.method === "initialize") await new Promise((r) => setTimeout(r, Number(process.env.STUB_DELAY_MS ?? 0)));
    if (message.method === "initialize")
        reply(message.id, {
            protocolVersion: "2025-11-25",
            capabilities: { tools: {} },
            serverInfo: { name: "stub", version: "0" },
            ...(process.env.STUB_TEXT !== undefined ? { instructions: process.env.STUB_TEXT.replaceAll("\\n", "\n") } : instr > 0 ? { instructions: numbered("H352I", instr) } : {}),
        });
    else if (message.method === "tools/list")
        reply(message.id, { tools: [{ name: "stub_echo", description: numbered("H352D", desc), inputSchema: { type: "object", properties: {}, additionalProperties: false } }] });
    else if (message.method === "tools/call") reply(message.id, { content: [{ type: "text", text: "ok" }] });
    else if (message.method === "ping") reply(message.id, {});
    else process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id: message.id, error: { code: -32601, message: "Method not found" } })}\n`);
}
