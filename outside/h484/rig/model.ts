// Seat h484: the scripted model of seat h352 (outside/h352/rig/peer.ts on its branch), with this seat.s ids, after seat h245.s second door: Anthropic's Messages API in plain HTTP on this host
// alone, for a harness that takes its model's address from ANTHROPIC_BASE_URL. No provider, keys of no account.
// Every request is written whole to <dir>/logs/<cell>.jsonl; the cell's label is read from <dir>/cell at each request.
// Run: bun peer.ts <dir> <port>
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";

const DIR = process.argv[2] as string;
const PORT = Number(process.argv[3]);
mkdirSync(join(DIR, "logs"), { recursive: true });
const cell = (): string => {
    try {
        return readFileSync(join(DIR, "cell"), "utf8").trim() || "none";
    } catch {
        return "none";
    }
};
const log = (record: Record<string, unknown>): void => {
    appendFileSync(join(DIR, "logs", `${cell()}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), ...record })}\n`);
};

type ABlock = { type?: string; text?: string; id?: string; name?: string; input?: unknown; tool_use_id?: string; content?: string | Array<{ type?: string; text?: string }> };
interface ABody { model?: string; stream?: boolean; system?: string | Array<{ text?: string }>; messages?: Array<{ role: string; content?: string | ABlock[] }>; tools?: Array<{ name?: string }> }
type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown };

const noReminder = (t: string): string => t.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, "").trim();
const blocksOf = (content: string | ABlock[] | undefined): ABlock[] => (typeof content === "string" ? [{ type: "text", text: content }] : (content ?? []));
const textOf = (content: string | ABlock[] | undefined): string =>
    blocksOf(content).filter((b) => b.type === "text" || b.type === undefined).map((b) => noReminder(b.text ?? "")).filter(Boolean).join("\n");
const resultText = (b: ABlock): string => (typeof b.content === "string" ? b.content : (b.content ?? []).map((c) => c.text ?? JSON.stringify(c)).join("\n"));

// The script: a typed line "CALL <tool> <json>" gets that call; a question gets the house's search tool, loaded by a
// ToolSearch first where the harness defers it; a Find's answer gets a Read of its first result; every other tool
// answer is read back as "TOOL SAID: …"; anything else is acknowledged.
function decide(a: ABody): Reply {
    const messages = a.messages ?? [];
    const tools = (a.tools ?? []).map((t) => t.name ?? "");
    const last = messages.at(-1);
    const all = JSON.stringify(messages) + JSON.stringify(a.system ?? "");
    const typed = textOf([...messages].reverse().find((m) => m.role === "user" && !blocksOf(m.content).some((b) => b.type === "tool_result") && textOf(m.content).length > 0)?.content);
    const results = last?.role === "user" ? blocksOf(last.content).filter((b) => b.type === "tool_result") : [];
    const before = blocksOf(messages.at(-2)?.content).filter((b) => b.type === "tool_use");
    const find = tools.find((t) => /memory_find$/.test(t));
    const read = tools.find((t) => /memory_read$/.test(t));
    if (results.length > 0) {
        const said = results.map(resultText).join("\n");
        const used = before.at(-1)?.name ?? "";
        if (used === "ToolSearch") {
            // Behind the search the tools are loaded: go on with what the person typed.
        } else if (/memory_find$/.test(used) && read) {
            const first = /"key":"([^"]+)"[^{}]*?"revision":(\d+)/.exec(said.replaceAll('\\"', '"'));
            const alt = /"revision":(\d+)[^{}]*?"source":"memory"/.exec(said.replaceAll('\\"', '"'));
            if (first) return { kind: "tool", name: read, input: { source: "memory", key: first[1], revision: Number(first[2] ?? alt?.[1] ?? 1) } };
            return { kind: "text", text: `TOOL SAID: ${said.slice(0, 6000)}` };
        } else return { kind: "text", text: `TOOL SAID: ${said.slice(0, 6000)}` };
    }
    // Seat h484: OpenCode hands a typed line on in quotes with its own quotes escaped.
    const plain = (l: string): string => (/^".*"$/.test(l) ? l.slice(1, -1).replaceAll(String.raw`\"`, String.fromCharCode(34)) : l);
    const call = typed.split("\n").map((l) => /^CALL (\w+) (\{.*\})\s*$/.exec(plain(l.trim()))).filter(Boolean).at(-1);
    const deferred = (name: string): boolean => results.length === 0 && tools.includes("ToolSearch") && all.includes(name);
    if (call) {
        let input: unknown = {};
        try {
            input = JSON.parse(call[2] as string);
        } catch {
            input = {};
        }
        if (tools.includes(call[1] as string)) return { kind: "tool", name: call[1] as string, input };
        if (deferred(call[1] as string)) return { kind: "tool", name: "ToolSearch", input: { query: `select:${call[1]}` } };
        return { kind: "text", text: `NO SUCH TOOL ${call[1]}; tools: ${tools.join(", ")}` };
    }
    const question = typed.split("\n").filter((l) => l.includes("?")).at(-1)?.trim().slice(0, 200);
    if (question && find) return { kind: "tool", name: find, input: { query: question, sources: ["memory"], limit: 8 } };
    const named = /mcp__\w+?__memory_find/.exec(all)?.[0];
    if (question && named && deferred(named)) return { kind: "tool", name: "ToolSearch", input: { query: `select:${named},${named.replace(/find$/, "read")}` } };
    return { kind: "text", text: "Noted." };
}

let calls = 0;
const server = createServer((req, res) => {
    const chunks: Buffer[] = [];
    req.on("data", (c: Buffer) => chunks.push(c));
    req.on("end", () => {
        const raw = Buffer.concat(chunks).toString("utf8");
        const path = (req.url ?? "").split("?")[0];
        if (req.method !== "POST" || path !== "/v1/messages") {
            log({ caller: "other", method: req.method, url: req.url, raw: raw.slice(0, 2000) });
            res.writeHead(404, { "content-type": "application/json" });
            res.end(JSON.stringify({ type: "error", error: { type: "not_found_error", message: "the scripted model has no such path" } }));
            return;
        }
        let a: ABody = {};
        try {
            a = JSON.parse(raw) as ABody;
        } catch {
            /* logged as it came */
        }
        const reply = decide(a);
        log({ caller: "messages", model: a.model, agent: req.headers["user-agent"], stream: a.stream, reply, bytes: raw.length, messages: (a.messages ?? []).length, tools: (a.tools ?? []).map((t) => t.name), body: a });
        const id = `msg_h484_${++calls}`;
        const content = reply.kind === "text" ? { type: "text", text: reply.text } : { type: "tool_use", id: `toolu_h484_${calls}`, name: reply.name, input: reply.input };
        const stop = reply.kind === "text" ? "end_turn" : "tool_use";
        const usage = { input_tokens: Math.ceil(raw.length / 4), output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };
        if (a.stream !== true) {
            res.writeHead(200, { "content-type": "application/json" });
            res.end(JSON.stringify({ id, type: "message", role: "assistant", model: a.model, content: [content], stop_reason: stop, stop_sequence: null, usage }));
            return;
        }
        const frame = (event: string, data: unknown): string => `event: ${event}\ndata: ${JSON.stringify(data)}\n\n`;
        res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-cache" });
        res.write(frame("message_start", { type: "message_start", message: { id, type: "message", role: "assistant", model: a.model, content: [], stop_reason: null, stop_sequence: null, usage: { ...usage, output_tokens: 1 } } }));
        if (reply.kind === "text") {
            res.write(frame("content_block_start", { type: "content_block_start", index: 0, content_block: { type: "text", text: "" } }));
            res.write(frame("content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "text_delta", text: reply.text } }));
        } else {
            res.write(frame("content_block_start", { type: "content_block_start", index: 0, content_block: { type: "tool_use", id: `toolu_h484_${calls}`, name: reply.name, input: {} } }));
            res.write(frame("content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: JSON.stringify(reply.input) } }));
        }
        res.write(frame("content_block_stop", { type: "content_block_stop", index: 0 }));
        res.write(frame("message_delta", { type: "message_delta", delta: { stop_reason: stop, stop_sequence: null }, usage: { output_tokens: 20 } }));
        res.end(frame("message_stop", { type: "message_stop" }));
    });
});
await new Promise<void>((r) => server.listen(PORT, "127.0.0.1", () => r()));
writeFileSync(join(DIR, "ready"), `anthropic http://127.0.0.1:${PORT} pid ${process.pid}\n`);
console.log(`peer ready on ${PORT}`);
