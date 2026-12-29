// peer.ts: seat h268's scripted model. It is the e2e package's BedrockPeer (loopback alone), after seat h200's peer:
// every request is written whole to a log (what the model was sent), a typed line that asks for a file, a note, a
// memory or a search is answered with one tool call, and a tool's result is answered with its text said back.
import { appendFileSync } from "node:fs";
import { encodeEvent } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/eventstream";
import { BedrockPeer } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/server";

const LOG = process.env.H268_MODEL_LOG ?? "/data/tsw/tmp/h268-model-requests.jsonl";
let seq = 0;
const served = new Set<string>();

interface Tool {
    name: string;
    input: Record<string, unknown>;
    key: string;
}

function textOf(blocks: any[] | undefined): string {
    return (blocks ?? []).map((block) => (typeof block?.text === "string" ? block.text : "")).join("\n");
}

function resultText(blocks: any[] | undefined): string | undefined {
    const parts: string[] = [];
    for (const block of blocks ?? []) {
        const result = block?.toolResult;
        if (!result) continue;
        for (const item of result.content ?? []) {
            if (typeof item?.text === "string") parts.push(item.text);
            else if (item?.json !== undefined) parts.push(JSON.stringify(item.json));
        }
    }
    return parts.length > 0 ? parts.join("\n") : undefined;
}

function toolFor(body: any): Tool | undefined {
    const system = textOf(body?.system);
    if (system.includes("You are a title generator")) return undefined;
    const last = (body?.messages ?? []).at(-1);
    if (!last || last.role !== "user") return undefined;
    if (resultText(last.content) !== undefined) return undefined;
    const text = textOf(last.content);
    const specs: any[] = (body?.toolConfig?.tools ?? []).map((tool: any) => tool?.toolSpec).filter(Boolean);
    const spec = (name: string) => specs.find((candidate) => candidate.name === name);
    const read = /Read the file (\S+) and tell me/.exec(text);
    if (read && spec("read")) {
        const properties = spec("read").inputSchema?.json?.properties ?? {};
        const path = read[1] as string;
        const input = "filePath" in properties ? { filePath: path.startsWith("/") ? path : `${process.env.H268_PA}/${path}` } : { path };
        return { name: "read", input, key: `read ${path} ${PeerLog.phase}` };
    }
    const note = /Write yourself a note: (.+)$/m.exec(text);
    if (note && spec("eidnara_note")) return { name: "eidnara_note", input: { action: "write", content: note[1] as string }, key: `note ${note[1]}` };
    const remember = /Remember this for the project: (.+)$/m.exec(text);
    if (remember && spec("eidnara_memory"))
        return { name: "eidnara_memory", input: { action: "create", content: remember[1] as string, category: "CONFIG_VALUES" }, key: `remember ${remember[1]}` };
    const search = /Search memory for (.+) and tell me what it finds/.exec(text);
    if (search && spec("eidnara_search")) return { name: "eidnara_search", input: { query: search[1] as string }, key: `search ${search[1]} ${PeerLog.phase} ${text.slice(0, 80)}` };
    const notes = /Read your notes back to me/.exec(text);
    if (notes && spec("eidnara_note")) return { name: "eidnara_note", input: { action: "read" }, key: `notes ${PeerLog.phase} ${text.slice(0, 80)}` };
    return undefined;
}

const usage = (inputTokens: number) => ({ inputTokens, outputTokens: 10, totalTokens: inputTokens + 10 });

function toolReply(tool: Tool, id: string, inputTokens: number) {
    return {
        status: 200,
        headers: { "content-type": "application/vnd.amazon.eventstream" },
        body: Buffer.concat([
            encodeEvent("messageStart", { role: "assistant" }),
            encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: id, name: tool.name } } }),
            encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify(tool.input) } } }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "tool_use" }),
            encodeEvent("metadata", { usage: usage(inputTokens), metrics: { latencyMs: 1 } }),
        ]),
    };
}

function textReply(text: string, inputTokens: number) {
    return {
        status: 200,
        headers: { "content-type": "application/vnd.amazon.eventstream" },
        body: Buffer.concat([
            encodeEvent("messageStart", { role: "assistant" }),
            encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text } }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "end_turn" }),
            encodeEvent("metadata", { usage: usage(inputTokens), metrics: { latencyMs: 1 } }),
        ]),
    };
}

/** The step that is under way, written beside each request. */
export const PeerLog = { phase: "start" };

export class H268Peer extends BedrockPeer {
    label = "peer";

    // The base class calls this for both transports; it is private there in name alone.
    async reply(transport: "http1" | "h2", received: any): Promise<any> {
        const handled = (this as any).handle(transport, received);
        let reply = handled.reply;
        const capture = handled.capture;
        const raw = received.body.toString("utf8");
        let body: any;
        try {
            body = JSON.parse(raw);
        } catch {
            body = undefined;
        }
        let said = "";
        if (reply.status === 200 && capture.caller === "conversation" && body) {
            const tool = toolFor(body);
            const last = (body.messages ?? []).at(-1);
            const result = last?.role === "user" ? resultText(last.content) : undefined;
            if (tool && !served.has(tool.key)) {
                served.add(tool.key);
                reply = toolReply(tool, `tooluse_h268_${seq + 1}`, this.conversationInputTokens);
                said = `tool ${tool.name} ${JSON.stringify(tool.input)}`;
            } else if (result !== undefined) {
                const text = `It says: ${result.slice(0, 2000)}`;
                reply = textReply(text, this.conversationInputTokens);
                said = text;
            }
        }
        seq += 1;
        appendFileSync(
            LOG,
            `${JSON.stringify({ seq, t: new Date().toISOString(), phase: PeerLog.phase, peer: this.label, transport, caller: capture.caller, status: reply.status, path: received.path, said, body: raw })}\n`,
        );
        await (this as any).holds?.(capture);
        return reply;
    }
}
