/**
 * The interface `anthropic-messages` at a gateway's door. Behind it the gateway counts, scripts and records in the form of
 * Bedrock's Converse alone: a request is put into that form ahead of all else, and each event of the answer goes back in the
 * harness's own. A block, a tool or a choice of tools that this takes no part of, as an image, is refused by its name.
 * `thinking` and the beta members of a request are left out, so the model answers without thinking, as in an arm of Pi.
 * So are `top_k` and a word against tool calls side by side, which this form has in no member of its own.
 */
import { decodeMessages } from "../bedrock-peer/eventstream";
import { type ConverseBody, type Received, type Sink, STREAM_EXCEPTION_STATUS } from "./gateway";

/** A block of a request, or an event of an answer, by whatever members its kind has. */
type Block = Record<string, any>;
type Content = string | Block[] | undefined;

const blocksOf = (content: Content): Block[] =>
    typeof content === "string" ? [{ type: "text", text: content }] : (content ?? []);

/** `made`, and behind it the end of what the provider may keep, where the harness marks one. */
const marked = ({ cache_control }: Block, made: Block): Block[] =>
    cache_control ? [made, { cachePoint: { type: "default" } }] : [made];

function converseBlock(block: Block): Block[] {
    const { type, text, id, name, input, tool_use_id, is_error } = block;
    if (type === "text") return text ? marked(block, { text }) : [];
    if (type === "tool_use") return marked(block, { toolUse: { toolUseId: id, name, input } });
    if (type !== "tool_result") throw new Error(`no place for a block ${type}`);
    const content = blocksOf(block.content).flatMap(converseBlock);
    const status = is_error ? "error" : "success";
    return marked(block, { toolResult: { toolUseId: tool_use_id, content, status } });
}

function converseTool(tool: Block): Block[] {
    const { type, name, description, input_schema: json } = tool;
    if (!json) throw new Error(`no place for a tool ${type ?? name}`);
    return marked(tool, { toolSpec: { name, description, inputSchema: { json } } });
}

function converseChoice({ type, name }: Block): Block {
    if (!["auto", "any", "tool"].includes(type)) throw new Error(`no place for a choice ${type}`);
    return { [type]: type === "tool" ? { name } : {} };
}

/** The harness's name for a failure, by which it knows whether to ask again. */
const failureOf = (status: number) =>
    status === 429 ? "rate_limit_error" : status < 500 ? "invalid_request_error" : "api_error";

/** A request in the form of Converse, by its route there. It throws for one that asks for no stream. */
function converseOf({ body: asked }: Received): Received {
    const given = JSON.parse(`${asked}`);
    const { model, system, messages, tools = [], tool_choice, stream } = given;
    if (stream !== true) throw new Error("the gateway answers in a stream alone");
    const turns: { role: string; content: Block[] }[] = [];
    for (const { role, content } of messages) {
        // Words of the harness's own can stand between the messages, and a role can come twice in a row.
        const said = role === "assistant" ? role : "user";
        if (turns.at(-1)?.role !== said) turns.push({ role: said, content: [] });
        turns.at(-1)?.content.push(...blocksOf(content).flatMap(converseBlock));
    }
    const specs = tools.flatMap(converseTool);
    const toolChoice = tool_choice && converseChoice(tool_choice);
    const body: ConverseBody = {
        system: blocksOf(system).flatMap(converseBlock),
        messages: turns,
        inferenceConfig: {
            maxTokens: given.max_tokens,
            temperature: given.temperature,
            topP: given.top_p,
            stopSequences: given.stop_sequences,
        },
        ...(specs.length > 0 && { toolConfig: { tools: specs, toolChoice } }),
    };
    const path = `/model/${encodeURIComponent(model)}/converse-stream`;
    return { path, body: Buffer.from(JSON.stringify(body)) };
}

/** A sink that takes what the gateway answers and hands it to the harness behind `sink`. */
function anthropicSink(sink: Sink): Sink {
    let code = 200;
    let stop_reason: string | null = null;
    const open = new Set<number>();
    const send = (type: string, more: object) =>
        sink.write(Buffer.from(`event: ${type}\ndata: ${JSON.stringify({ type, ...more })}\n\n`));
    const start = (index: number, content_block: Block) => {
        if (!open.has(index)) send("content_block_start", { index, content_block });
        open.add(index);
    };
    const pass = (type = "", event: Block) => {
        const { contentBlockIndex: index, start: { toolUse } = {}, delta } = event;
        if (type === "messageStart") {
            const usage = { input_tokens: 0, output_tokens: 0 };
            const id = `msg_${crypto.randomUUID()}`;
            const message = {
                id,
                type: "message",
                role: "assistant",
                content: [],
                stop_reason,
                usage,
            };
            send("message_start", { message });
        } else if (toolUse)
            start(index, {
                type: "tool_use",
                id: toolUse.toolUseId,
                name: toolUse.name,
                input: {},
            });
        else if (delta?.toolUse) {
            const partial = { type: "input_json_delta", partial_json: delta.toolUse.input };
            send("content_block_delta", { index, delta: partial });
        } else if (delta?.text !== undefined) {
            // The provider announces no block of text, and the harness waits for one.
            start(index, { type: "text", text: "" });
            send("content_block_delta", { index, delta: { type: "text_delta", text: delta.text } });
        } else if (type === "contentBlockStop" && open.has(index))
            send("content_block_stop", { index });
        else if (type === "messageStop") stop_reason = event.stopReason;
        else if (type === "metadata") {
            const { inputTokens: input_tokens, outputTokens: output_tokens, ...kept } = event.usage;
            const cache_read_input_tokens = kept.cacheReadInputTokens ?? 0;
            const cache_creation_input_tokens = kept.cacheWriteInputTokens ?? 0;
            const read = { input_tokens, cache_read_input_tokens, cache_creation_input_tokens };
            send("message_delta", { delta: { stop_reason }, usage: { ...read, output_tokens } });
            send("message_stop", {});
        } else if (type.endsWith("Exception")) {
            const failure = failureOf(STREAM_EXCEPTION_STATUS[type] ?? 500);
            send("error", { error: { type: failure, message: event.message } });
        }
    };
    return {
        ...sink,
        status(status) {
            code = status;
            const type = status === 200 ? "text/event-stream" : "application/json";
            sink.status(status, { "content-type": type });
        },
        write(chunk) {
            if (code === 200)
                for (const { headers, payload } of decodeMessages(chunk))
                    pass(headers[":event-type"], JSON.parse(`${payload}`));
            else {
                const error = { type: failureOf(code), ...JSON.parse(`${chunk}`) };
                sink.write(Buffer.from(JSON.stringify({ type: "error", error })));
            }
        },
    };
}

/**
 * What came in and where its answer goes, as the gateway takes the two. Those of Bedrock's own interface pass as they are. A
 * harness that asks for a count of tokens is refused here and estimates it then: no model is asked, so it is no call.
 */
export function atDoor(received: Received, sink: Sink): [Received, Sink] | null {
    const [path = ""] = received.path.split("?", 1);
    if (!path.startsWith("/v1/messages")) return [received, sink];
    const back = anthropicSink(sink);
    if (path === "/v1/messages/count_tokens") {
        back.status(404, {});
        back.write(Buffer.from(JSON.stringify({ message: "the gateway counts no tokens" })));
        back.end();
        return null;
    }
    try {
        return [converseOf(received), back];
    } catch (error) {
        // No route of the gateway has this name, so the call is refused and recorded with the reason.
        return [{ ...received, path: `/v1/messages: ${(error as Error).message}` }, back];
    }
}
