// A scripted model of seat h374, after seat h352's peer.ts (which came after seat h245's): Anthropic's Messages API in
// plain HTTP on this host alone, for a harness that takes its model's address from ANTHROPIC_BASE_URL. No provider,
// keys of no account. Every request is written whole to <dir>/logs/<cell>.jsonl; the cell's label is read from
// <dir>/cell at each request. Run: bun peer.ts <dir> <port>
//
// What this seat adds: a request whose last typed text is the leased work of a capture (a JSON document with a list
// `messages` of `id`, `role` and `text`) is answered as an extractor would answer it, by a fixed rule: each sentence of
// a source message that holds a word `h374…` is one memory, quoted whole, with the source's role as its speaker. The
// rule reads nothing but the leased prompt. Such a request is logged with caller "capture-work".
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
interface ABody { model?: string; stream?: boolean; max_tokens?: number; system?: string | Array<{ text?: string }>; messages?: Array<{ role: string; content?: string | ABlock[] }>; tools?: Array<{ name?: string }> }
type Reply = { kind: "text"; text: string; caller?: string } | { kind: "tool"; name: string; input: unknown };
// A typed line that opens with "SLOW <ms>" makes the scripted model wait that long before it answers, so that a
// key can be pressed while a turn is under way.
let delayMs = 0;

const noReminder = (t: string): string => t.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, "").trim();
const blocksOf = (content: string | ABlock[] | undefined): ABlock[] => (typeof content === "string" ? [{ type: "text", text: content }] : (content ?? []));
const textOf = (content: string | ABlock[] | undefined): string =>
    blocksOf(content).filter((b) => b.type === "text" || b.type === undefined).map((b) => noReminder(b.text ?? "")).filter(Boolean).join("\n");
const resultText = (b: ABlock): string => (typeof b.content === "string" ? b.content : (b.content ?? []).map((c) => c.text ?? JSON.stringify(c)).join("\n"));

interface Source { id: string; role: string; text: string }
// The leased work of a capture, where the typed text is one: the list of its source messages.
function leased(typed: string): Source[] | null {
    const at = typed.indexOf("{");
    if (at < 0) return null;
    try {
        const doc = JSON.parse(typed.slice(at)) as { messages?: unknown };
        if (!Array.isArray(doc.messages)) return null;
        const sources = doc.messages.filter((m): m is Source => typeof (m as Source)?.id === "string" && typeof (m as Source)?.text === "string");
        return sources.length === doc.messages.length && sources.length > 0 ? sources : null;
    } catch {
        return null;
    }
}
// The fixed rule of the scripted extractor.
function extraction(sources: Source[]): string {
    const decisions = sources.map((source) => {
        // H374_INNER_QUOTE=1: a marked line that stands between a tag and its closing tag is quoted without the two tags,
        // as a model would quote the sentence and not its markup.
        const bare = (s: string): string => (process.env.H374_INNER_QUOTE === "1" ? s.replace(/^<(\w+)>(.*)<\/\1>$/, "$2") : s);
        const sentences = source.text.split(/(?<=[.!?])\s+|\n+/).map((s) => bare(s.trim())).filter((s) => /\bh374\w+/.test(s));
        const memories = sentences.map((quote) => ({
            category: "PROJECT_RULES",
            content: quote,
            quote,
            ...(source.role === "user" ? { speaker: "user", lifetime: "lasting" } : {}),
        }));
        return { message_id: source.id, memories };
    });
    return JSON.stringify({ version: 1, decisions });
}

// The script: leased work gets its extraction; a typed line "CALL <tool> <json>" gets that call; a question gets the
// house's search tool, loaded by a ToolSearch first where the harness defers it; a Find's answer gets a Read of its
// first result; every other tool answer is read back as "TOOL SAID: …"; a typed line "SAY <text>" is answered with that
// text, each "@@" in it written as "h374", so the model says a marked word that the user did not type; anything else is
// acknowledged.
function decide(a: ABody): Reply {
    delayMs = 0;
    const messages = a.messages ?? [];
    const tools = (a.tools ?? []).map((t) => t.name ?? "");
    const last = messages.at(-1);
    const all = JSON.stringify(messages) + JSON.stringify(a.system ?? "");
    const typed = textOf([...messages].reverse().find((m) => m.role === "user" && !blocksOf(m.content).some((b) => b.type === "tool_result") && textOf(m.content).length > 0)?.content);
    // A notice that the harness itself wrote into the conversation is no line of the script.
    if (last?.role === "user" && blocksOf(last.content).some((b) => (b.text ?? "").includes("[SYSTEM NOTIFICATION - NOT USER INPUT]"))) return { kind: "text", text: "Noted." };
    const sources = leased(typed);
    if (sources) return { kind: "text", text: extraction(sources), caller: "capture-work" };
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
            if (first) return { kind: "tool", name: read, input: { source: "memory", key: first[1], revision: Number(first[2] ?? 1) } };
            return { kind: "text", text: `TOOL SAID: ${said.slice(0, 6000)}` };
        } else return { kind: "text", text: `TOOL SAID: ${said.slice(0, 6000)}` };
    }
    delayMs = Number(/^SLOW (\d+)\b/m.exec(typed)?.[1] ?? 0);
    const say = typed.split("\n").map((l) => /^SAY (.+)$/.exec(l.trim())).filter(Boolean).at(-1);
    if (say && results.length === 0) return { kind: "text", text: (say[1] as string).replaceAll("@@", "h374") };
    const call = typed.split("\n").map((l) => /^CALL (\w+) (\{.*\})\s*$/.exec(l.trim())).filter(Boolean).at(-1);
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
    req.on("end", async () => {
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
        if (delayMs > 0 && !(reply.kind === "text" && reply.caller)) await new Promise((r) => setTimeout(r, delayMs));
        const caller = reply.kind === "text" && reply.caller ? reply.caller : "messages";
        const out = reply.kind === "text" ? Math.ceil(reply.text.length / 4) : 20;
        log({ caller, model: a.model, agent: req.headers["user-agent"], stream: a.stream, max_tokens: a.max_tokens, reply, bytes: raw.length, messages: (a.messages ?? []).length, tools: (a.tools ?? []).map((t) => t.name), body: a });
        const id = `msg_h374_${++calls}`;
        const content = reply.kind === "text" ? { type: "text", text: reply.text } : { type: "tool_use", id: `toolu_h374_${calls}`, name: reply.name, input: reply.input };
        const stop = reply.kind === "text" ? "end_turn" : "tool_use";
        const usage = { input_tokens: Math.ceil(raw.length / 4), output_tokens: out, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };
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
            res.write(frame("content_block_start", { type: "content_block_start", index: 0, content_block: { type: "tool_use", id: `toolu_h374_${calls}`, name: reply.name, input: {} } }));
            res.write(frame("content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: JSON.stringify(reply.input) } }));
        }
        res.write(frame("content_block_stop", { type: "content_block_stop", index: 0 }));
        res.write(frame("message_delta", { type: "message_delta", delta: { stop_reason: stop, stop_sequence: null }, usage: { output_tokens: out } }));
        res.end(frame("message_stop", { type: "message_stop" }));
    });
});
await new Promise<void>((r) => server.listen(PORT, "127.0.0.1", () => r()));
writeFileSync(join(DIR, "ready"), `anthropic http://127.0.0.1:${PORT} pid ${process.pid}\n`);
console.log(`peer ready on ${PORT}`);
