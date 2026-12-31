// A scripted model of the seat's own for the run by hand: it answers Bedrock's ConverseStream at
// `/model/<id>/converse-stream` from what a request shows it, and writes each request's body as a line of H400_PEER_LOG.
// Where the request offers `mcp__eidnara__memory_find` it searches once for H400_PEER_QUERY, reads the first result with
// `mcp__eidnara__memory_read`, and answers with the record's summary; with no result, or without the tools, it answers
// UNSETTLED. H400_PEER_CALL names one more tool that it calls first, once, with H400_PEER_CALL_INPUT as its input.
import { appendFileSync, writeFileSync } from "node:fs";
import { encodeEvent } from "../packages/e2e-tests/src/bedrock-peer/eventstream";

const { H400_PEER_LOG = "", H400_PEER_QUERY = "", H400_PEER_PORT_FILE = "", H400_PEER_CALL = "", H400_PEER_CALL_INPUT = "{}" } = process.env;
const FIND = "mcp__eidnara__memory_find";
const READ = "mcp__eidnara__memory_read";

type Block = { text?: string; toolUse?: { toolUseId: string; name: string; input: unknown }; toolResult?: { toolUseId: string; content: { text?: string }[] } };
type Message = { role: string; content: Block[] };

const text = (said: string) => [
    encodeEvent("messageStart", { role: "assistant" }),
    encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: said } }),
    encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
    encodeEvent("messageStop", { stopReason: "end_turn" }),
];
const call = (id: string, name: string, input: unknown) => [
    encodeEvent("messageStart", { role: "assistant" }),
    encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: id, name } } }),
    encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify(input) } } }),
    encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
    encodeEvent("messageStop", { stopReason: "tool_use" }),
];

function answer(messages: Message[], offered: string[]): Buffer[] {
    // The turn: all behind the user's last typed text.
    let start = messages.length - 1;
    while (start > 0 && !messages[start]?.content.some((block) => typeof block.text === "string" && messages[start]?.role === "user")) start--;
    const turn = messages.slice(start);
    const used = turn.flatMap(({ content }) => content.flatMap((block) => (block.toolUse ? [block.toolUse] : [])));
    const resultOf = (name: string) => {
        const use = used.findLast((one) => one.name === name);
        const blocks = turn.flatMap(({ content }) => content.flatMap((block) => (use && block.toolResult && block.toolResult.toolUseId === use.toolUseId ? block.toolResult.content : [])));
        return use ? (blocks[0]?.text ?? "") : undefined;
    };
    const id = `tooluse_h400_${messages.length}`;
    if (H400_PEER_CALL && offered.includes(H400_PEER_CALL) && !used.some(({ name }) => name === H400_PEER_CALL))
        return call(id, H400_PEER_CALL, JSON.parse(H400_PEER_CALL_INPUT));
    if (H400_PEER_CALL && !offered.includes(H400_PEER_CALL) && !used.some(({ name }) => name === H400_PEER_CALL))
        return call(id, H400_PEER_CALL, JSON.parse(H400_PEER_CALL_INPUT));
    if (!offered.includes(FIND)) return text("UNSETTLED");
    const found = resultOf(FIND);
    if (found === undefined) return call(id, FIND, { query: H400_PEER_QUERY, sources: ["memory"], limit: 5 });
    const read = resultOf(READ);
    if (read === undefined) {
        try {
            const [first] = JSON.parse(found).results ?? [];
            if (first) return call(id, READ, { source: first.source, key: first.key, revision: first.revision });
        } catch {}
        return text("UNSETTLED");
    }
    try {
        return text(`The record says: ${JSON.parse(read).content.summary}`);
    } catch {
        return text("UNSETTLED");
    }
}

const server = Bun.serve({
    port: 0,
    hostname: "127.0.0.1",
    async fetch(request) {
        const body = await request.text();
        if (H400_PEER_LOG) appendFileSync(H400_PEER_LOG, `${JSON.stringify({ path: new URL(request.url).pathname, bytes: Buffer.byteLength(body), body: JSON.parse(body) })}\n`);
        const { messages = [], toolConfig } = JSON.parse(body);
        const offered = (toolConfig?.tools ?? []).map((tool: { toolSpec?: { name: string } }) => tool.toolSpec?.name ?? "");
        const events = [...answer(messages, offered), encodeEvent("metadata", { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 }, metrics: { latencyMs: 1 } })];
        return new Response(Buffer.concat(events), { headers: { "content-type": "application/vnd.amazon.eventstream" } });
    },
});
if (H400_PEER_PORT_FILE) writeFileSync(H400_PEER_PORT_FILE, String(server.port));
console.log(`h400 scripted peer on http://127.0.0.1:${server.port}`);
