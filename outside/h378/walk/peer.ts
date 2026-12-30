// Seat h378: the campaign's scripted Bedrock peer with two additions of the seat's own:
// it keeps the whole body of each request, and a script can answer with a tool call.
// It stays in the seat's scratch and on its branch; it is no part of a tree that a ticket lands.
import { encodeEvent } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/eventstream";
import {
    BedrockPeer,
    type CapturedBedrockRequest,
} from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/server";

export interface Said {
    text?: string;
    tool?: { name: string; input: Record<string, unknown> };
}
export interface Raw {
    capture: CapturedBedrockRequest;
    // biome-ignore lint/suspicious/noExplicitAny: the body is read as it came
    body: any;
    at: number;
    said?: Said;
}

const USAGE = { inputTokens: 10, outputTokens: 10, totalTokens: 20 };
let calls = 0;

function stream(said: Said, inputTokens = 10) {
    const events = [encodeEvent("messageStart", { role: "assistant" })];
    if (said.tool) {
        calls += 1;
        events.push(
            encodeEvent("contentBlockStart", {
                contentBlockIndex: 0,
                start: { toolUse: { toolUseId: `tooluse_h378_${calls}`, name: said.tool.name } },
            }),
            encodeEvent("contentBlockDelta", {
                contentBlockIndex: 0,
                delta: { toolUse: { input: JSON.stringify(said.tool.input) } },
            }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "tool_use" }),
        );
    } else {
        events.push(
            encodeEvent("contentBlockDelta", {
                contentBlockIndex: 0,
                delta: { text: said.text ?? "" },
            }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "end_turn" }),
        );
    }
    events.push(encodeEvent("metadata", { usage: { ...USAGE, inputTokens, totalTokens: inputTokens + 10 }, metrics: { latencyMs: 1 } }));
    return {
        status: 200,
        headers: { "content-type": "application/vnd.amazon.eventstream" },
        body: Buffer.concat(events),
    };
}

/** The text of each tool result that a request's messages hold, oldest first. */
// biome-ignore lint/suspicious/noExplicitAny: the body is read as it came
export function toolResults(body: any): string[] {
    const out: string[] = [];
    for (const message of body?.messages ?? [])
        for (const block of message?.content ?? [])
            if (block?.toolResult)
                out.push(
                    (block.toolResult.content ?? [])
                        // biome-ignore lint/suspicious/noExplicitAny: as it came
                        .map((part: any) => (typeof part?.text === "string" ? part.text : ""))
                        .join("\n"),
                );
    return out;
}

export class ToolPeer extends BedrockPeer {
    readonly raw: Raw[] = [];
    /** What the seat's script answers in place of the campaign's script, or `undefined` to leave that one. */
    // biome-ignore lint/suspicious/noExplicitAny: the body is read as it came
    script: ((caller: string | undefined, body: any, raw: Raw) => Said | undefined) | undefined;

    // The base's `handle` is private in its types alone.
    // biome-ignore lint/suspicious/noExplicitAny: see above
    handle(transport: any, received: any): any {
        // biome-ignore lint/suspicious/noExplicitAny: see above
        const out = (BedrockPeer.prototype as any).handle.call(this, transport, received);
        let body: unknown;
        try {
            body = JSON.parse(received.body.toString("utf8"));
        } catch {
            body = undefined;
        }
        const raw: Raw = { capture: out.capture, body, at: Date.now() };
        this.raw.push(raw);
        if (out.reply.status === 200 && body !== undefined) {
            const said = this.script?.(out.capture.caller, body, raw);
            if (said) {
                raw.said = said;
                out.reply = stream(said, out.capture.caller === "conversation" ? this.conversationInputTokens : 10);
            }
        }
        return out;
    }
}
