// claude-peer.ts: seat h507's scripted model behind Anthropic's Messages API, in plain HTTP on this host alone, for a
// Claude Code that takes its model's address from ANTHROPIC_BASE_URL (after the second door of seat h245's peer.ts). No
// provider and no key of any account. The person's prompt holds lines `CALL <tool> <json>`; the script makes each call
// in order (behind a ToolSearch where Claude Code defers the tool), and ends the turn with `TOOL SAID: <result>` for
// each. Every request is written whole to <dir>/<cell>.jsonl, the cell's name read from <dir>/cell at each request.
//
//   bun claude-peer.ts <dir> <port>
import { appendFileSync, mkdirSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";

const [dir, port] = [process.argv[2] as string, Number(process.argv[3])];
mkdirSync(dir, { recursive: true });
const cell = (): string => {
    try {
        return readFileSync(join(dir, "cell"), "utf8").trim() || "none";
    } catch {
        return "none";
    }
};
type Block = { type?: string; text?: string; id?: string; name?: string; input?: unknown; tool_use_id?: string; content?: string | Array<{ type?: string; text?: string }> };
interface Body { model?: string; stream?: boolean; messages?: Array<{ role: string; content?: string | Block[] }>; tools?: Array<{ name?: string }> }
const blocks = (content: string | Block[] | undefined): Block[] => (typeof content === "string" ? [{ type: "text", text: content }] : (content ?? []));
const plain = (text: string): string => text.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, "").trim();
const resultText = (block: Block): string => (typeof block.content === "string" ? block.content : (block.content ?? []).map((c) => c.text ?? JSON.stringify(c)).join("\n"));

type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown };
function decide(body: Body): Reply {
    const messages = body.messages ?? [];
    const tools = (body.tools ?? []).map((tool) => String(tool.name));
    const typed = messages.filter((m) => m.role === "user").flatMap((m) => blocks(m.content)).filter((b) => b.type === "text").map((b) => plain(b.text ?? "")).join("\n");
    const calls = typed.split("\n").map((line) => /^CALL (\S+) (.*)$/.exec(line.trim())).filter((m): m is RegExpExecArray => m !== null).map((m) => ({ name: m[1] as string, input: JSON.parse(m[2] as string) as unknown }));
    if (calls.length === 0) return { kind: "text", text: "ok" };
    const used = messages.filter((m) => m.role === "assistant").flatMap((m) => blocks(m.content)).filter((b) => b.type === "tool_use");
    const made = used.filter((b) => b.name !== "ToolSearch");
    const next = calls[made.length];
    if (next === undefined) {
        const ids = new Set(made.map((b) => b.id));
        const said = messages.flatMap((m) => blocks(m.content)).filter((b) => b.type === "tool_result" && ids.has(b.tool_use_id)).map((b) => `TOOL SAID: ${resultText(b)}`);
        return { kind: "text", text: said.join("\n") };
    }
    const searched = used.at(-1)?.name === "ToolSearch";
    if (!tools.includes(next.name) && tools.includes("ToolSearch") && !searched) return { kind: "tool", name: "ToolSearch", input: { query: `select:${next.name}` } };
    return { kind: "tool", name: next.name, input: next.input };
}

let count = 0;
const server = createServer((req, res) => {
    const chunks: Buffer[] = [];
    req.on("data", (chunk: Buffer) => chunks.push(chunk));
    req.on("end", () => {
        const raw = Buffer.concat(chunks).toString("utf8");
        const path = (req.url ?? "").split("?")[0];
        const note = (record: Record<string, unknown>) => appendFileSync(join(dir, `${cell()}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), ...record })}\n`);
        if (req.method !== "POST" || path !== "/v1/messages") {
            note({ other: `${req.method} ${req.url}`, raw: raw.slice(0, 500) });
            res.writeHead(404, { "content-type": "application/json" });
            res.end(JSON.stringify({ type: "error", error: { type: "not_found_error", message: "the scripted model has no such path" } }));
            return;
        }
        const body = JSON.parse(raw) as Body;
        const reply = decide(body);
        note({ model: body.model, stream: body.stream, agent: req.headers["user-agent"], tools: (body.tools ?? []).map((tool) => tool.name), reply, body });
        const id = `msg_h507_${++count}`;
        const content = reply.kind === "text" ? { type: "text", text: reply.text } : { type: "tool_use", id: `toolu_h507_${count}`, name: reply.name, input: reply.input };
        const stop = reply.kind === "text" ? "end_turn" : "tool_use";
        const usage = { input_tokens: Math.ceil(raw.length / 4), output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };
        if (body.stream !== true) {
            res.writeHead(200, { "content-type": "application/json" });
            res.end(JSON.stringify({ id, type: "message", role: "assistant", model: body.model, content: [content], stop_reason: stop, stop_sequence: null, usage }));
            return;
        }
        const frame = (event: string, data: unknown): string => `event: ${event}\ndata: ${JSON.stringify(data)}\n\n`;
        res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-cache" });
        res.write(frame("message_start", { type: "message_start", message: { id, type: "message", role: "assistant", model: body.model, content: [], stop_reason: null, stop_sequence: null, usage: { ...usage, output_tokens: 1 } } }));
        if (reply.kind === "text") {
            res.write(frame("content_block_start", { type: "content_block_start", index: 0, content_block: { type: "text", text: "" } }));
            res.write(frame("content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "text_delta", text: reply.text } }));
        } else {
            res.write(frame("content_block_start", { type: "content_block_start", index: 0, content_block: { type: "tool_use", id: `toolu_h507_${count}`, name: reply.name, input: {} } }));
            res.write(frame("content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: JSON.stringify(reply.input) } }));
        }
        res.write(frame("content_block_stop", { type: "content_block_stop", index: 0 }));
        res.write(frame("message_delta", { type: "message_delta", delta: { stop_reason: stop, stop_sequence: null }, usage: { output_tokens: 20 } }));
        res.end(frame("message_stop", { type: "message_stop" }));
    });
});
server.listen(port, "127.0.0.1", () => console.log(`claude-peer ready on ${port}`));
