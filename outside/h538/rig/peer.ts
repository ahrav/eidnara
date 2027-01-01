// A scripted peer in a model's place for Claude Code: it records each request whole and answers by a fixed script.
// It asks nobody anything. usage: bun peer.ts <port> <record file>
// The script of the main conversation: first a Find for the marker word, then a Read of the first result, then one line of text.
import { appendFileSync } from "node:fs";

const port = Number(process.argv[2]);
const record = process.argv[3];
let count = 0;

type Block = { type: string; [member: string]: unknown };

function toolResults(messages: { role: string; content: unknown }[]): Block[] {
    const found: Block[] = [];
    for (const message of messages) {
        if (!Array.isArray(message.content)) continue;
        for (const block of message.content as Block[]) if (block.type === "tool_result") found.push(block);
    }
    return found;
}

function textOf(block: Block): string {
    const content = block.content;
    if (typeof content === "string") return content;
    if (Array.isArray(content)) return (content as Block[]).map((part) => String(part.text ?? "")).join("\n");
    return "";
}

function used(messages: { role: string; content: unknown }[], suffix: string): boolean {
    for (const message of messages) {
        if (!Array.isArray(message.content)) continue;
        for (const block of message.content as Block[])
            if (block.type === "tool_use" && String(block.name).endsWith(suffix)) return true;
    }
    return false;
}

function next(body: { tools?: { name: string }[]; messages: { role: string; content: unknown }[] }): Block {
    const names = (body.tools ?? []).map((tool) => tool.name);
    const listed = names.some((name) => name.endsWith("memory_find"));
    const deferred = names.includes("ToolSearch") && JSON.stringify(body.messages).includes("mcp__eidnara__memory_find");
    if (!listed && !deferred) return { type: "text", text: "ok" };
    const find = names.find((name) => name.endsWith("memory_find")) ?? "mcp__eidnara__memory_find";
    const read = names.find((name) => name.endsWith("memory_read")) ?? "mcp__eidnara__memory_read";
    // Claude Code 2.1.358 lists the server's tools by name alone until a ToolSearch loads their schemas.
    if (!listed && !used(body.messages, "ToolSearch"))
        return {
            type: "tool_use", name: "ToolSearch",
            input: { query: "select:mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write" },
        };
    if (!used(body.messages, "memory_find"))
        return { type: "tool_use", name: find, input: { query: "vexamel", sources: ["memory"], limit: 32 } };
    if (!used(body.messages, "memory_read")) {
        const text = toolResults(body.messages).map(textOf).filter((it) => it.includes('"key":"mem_')).pop() ?? "";
        const key = /"key":"(mem_[0-9a-f]+)"/.exec(text)?.[1];
        const revision = /"revision":(\d+)/.exec(text)?.[1];
        if (key !== undefined && revision !== undefined)
            return { type: "tool_use", name: read, input: { source: "memory", key, revision: Number(revision) } };
    }
    return { type: "text", text: "done" };
}

function sse(model: string, block: Block): string {
    const events: [string, unknown][] = [];
    const message = {
        id: `msg_${count}`, type: "message", role: "assistant", model, content: [],
        stop_reason: null, stop_sequence: null, usage: { input_tokens: 10, output_tokens: 1 },
    };
    events.push(["message_start", { type: "message_start", message }]);
    if (block.type === "tool_use") {
        const start = { type: "tool_use", id: `toolu_${count}`, name: block.name, input: {} };
        events.push(["content_block_start", { type: "content_block_start", index: 0, content_block: start }]);
        const delta = { type: "input_json_delta", partial_json: JSON.stringify(block.input) };
        events.push(["content_block_delta", { type: "content_block_delta", index: 0, delta }]);
    } else {
        events.push(["content_block_start", { type: "content_block_start", index: 0, content_block: { type: "text", text: "" } }]);
        events.push(["content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "text_delta", text: block.text } }]);
    }
    events.push(["content_block_stop", { type: "content_block_stop", index: 0 }]);
    const stop = block.type === "tool_use" ? "tool_use" : "end_turn";
    events.push(["message_delta", { type: "message_delta", delta: { stop_reason: stop, stop_sequence: null }, usage: { output_tokens: 5 } }]);
    events.push(["message_stop", { type: "message_stop" }]);
    return events.map(([name, data]) => `event: ${name}\ndata: ${JSON.stringify(data)}\n\n`).join("");
}

Bun.serve({
    port,
    hostname: "127.0.0.1",
    async fetch(request) {
        const url = new URL(request.url);
        const text = request.method === "POST" ? await request.text() : "";
        count += 1;
        let body: any;
        try { body = JSON.parse(text); } catch { body = undefined; }
        appendFileSync(record, `${JSON.stringify({ n: count, method: request.method, path: url.pathname, body })}\n`);
        if (request.method !== "POST" || !url.pathname.endsWith("/messages") || body === undefined) {
            if (url.pathname.endsWith("/count_tokens")) return Response.json({ input_tokens: 10 });
            return Response.json({ type: "error", error: { type: "not_found_error", message: "scripted peer" } }, { status: 404 });
        }
        const block = next(body);
        if (body.stream === true)
            return new Response(sse(body.model, block), { headers: { "content-type": "text/event-stream" } });
        const content = block.type === "tool_use" ? [{ ...block, id: `toolu_${count}` }] : [block];
        return Response.json({
            id: `msg_${count}`, type: "message", role: "assistant", model: body.model, content,
            stop_reason: block.type === "tool_use" ? "tool_use" : "end_turn", stop_sequence: null,
            usage: { input_tokens: 10, output_tokens: 5 },
        });
    },
});
console.log(`scripted peer on 127.0.0.1:${port}`);
