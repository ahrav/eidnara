// Seat h264's scripted model, one matcher for the mock provider of both harnesses. It answers the newest typed
// user message alone. A message that holds `h264:{...}` on a line is an order:
//   {"verb":"call","tool":T,"input":{...}}    call the tool, then answer "Done." behind its result
//   {"verb":"callq","tool":T,"input":{...}}   call the tool, then repeat the result's line that holds "quoted line:"
//   {"verb":"quote","file":F}                 repeat the "quoted line:" of <file name="F"> as the request shows it
//   {"verb":"say","text":X}                   answer X
// Without an order the matcher gives no answer and the mock's default stands. The model quotes only what the
// request shows it: where the line is not there it says so.
interface Block {
    type?: string;
    text?: string;
    content?: unknown;
    tool_use_id?: string;
}
interface Message {
    role?: string;
    content?: unknown;
}
export interface Usage {
    input_tokens: number;
    output_tokens: number;
    cache_read_input_tokens?: number;
    cache_creation_input_tokens?: number;
}
export const SMALL: Usage = {
    input_tokens: 2_000,
    output_tokens: 20,
    cache_creation_input_tokens: 0,
    cache_read_input_tokens: 2_000,
};

const blocksOf = (message: Message): Block[] =>
    Array.isArray(message.content)
        ? (message.content as Block[])
        : [{ type: "text", text: String(message.content ?? "") }];

function resultText(block: Block): string {
    const content = block.content;
    if (typeof content === "string") return content;
    if (Array.isArray(content)) return (content as Block[]).map((inner) => inner?.text ?? "").join("\n");
    return "";
}

const ORDER = /h264:(\{.*\})/;

/** The order of the newest user message that holds typed text, and whether a tool's result stands behind it. */
function newest(messages: Message[]): { order: Record<string, unknown> | null; results: string[] } {
    const results: string[] = [];
    for (let i = messages.length - 1; i >= 0; i--) {
        const message = messages[i] as Message;
        if (message.role !== "user") continue;
        const blocks = blocksOf(message);
        for (const block of blocks) if (block.type === "tool_result") results.push(resultText(block));
        const typed = blocks.filter((block) => block.type === "text" && typeof block.text === "string");
        // The first message is the daemon's own (m0); a typed message is one that holds no injected block alone.
        const texts = typed.map((block) => block.text as string).filter((text) => !text.includes("<session-history>"));
        if (texts.length === 0) continue;
        for (const text of texts.reverse()) {
            const found = ORDER.exec(text);
            if (found) {
                try {
                    return { order: JSON.parse(found[1] as string) as Record<string, unknown>, results };
                } catch {
                    return { order: null, results };
                }
            }
        }
        return { order: null, results };
    }
    return { order: null, results };
}

function everyText(body: Record<string, unknown>): string {
    const messages = (body.messages ?? []) as Message[];
    const parts: string[] = [];
    for (const message of messages)
        for (const block of blocksOf(message)) if (block.type === "text" && block.text) parts.push(block.text);
    return parts.join("\n");
}

let calls = 0;

export function scriptedModel(usageOf: (body: Record<string, unknown>) => Usage = () => SMALL) {
    return (body: Record<string, unknown>) => {
        // The harness's own small requests (a title, a summary) carry no tools of the session; leave them to the default.
        const messages = (body.messages ?? []) as Message[];
        const { order, results } = newest(messages);
        if (!order) return null;
        const verb = String(order.verb);
        if (results.length > 0 && (verb === "call" || verb === "callq")) {
            if (verb === "call") return { text: "Done.", usage: usageOf(body) };
            const line = results
                .join("\n")
                .split("\n")
                .find((candidate) => candidate.includes("quoted line:"));
            return {
                text: line ? `The tool printed this line: ${line.trim()}` : "The tool printed no quoted line.",
                usage: usageOf(body),
            };
        }
        if (verb === "call" || verb === "callq") {
            const tools = Array.isArray(body.tools) ? (body.tools as Array<{ name?: string }>) : [];
            const name = tools.find((tool) => tool?.name === order.tool)?.name;
            if (!name) return { text: `No tool ${String(order.tool)} is published to me.`, usage: usageOf(body) };
            return {
                content: [{ type: "tool_use", id: `toolu_h264_${++calls}`, name, input: order.input ?? {} }],
                stop_reason: "tool_use" as const,
                usage: usageOf(body),
            };
        }
        if (verb === "quote") {
            const shown = everyText(body);
            const open = `<file name="${String(order.file)}">`;
            const from = shown.indexOf(open);
            const element = from < 0 ? "" : shown.slice(from, shown.indexOf("</file>", from) + 1 || undefined);
            const line = element.split("\n").find((candidate) => candidate.includes("quoted line:"));
            return {
                text: line
                    ? `The document ${String(order.file)} says: ${line.trim()}`
                    : `I am shown no quoted line of ${String(order.file)}.`,
                usage: usageOf(body),
            };
        }
        if (verb === "say") return { text: String(order.text ?? "ok"), usage: usageOf(body) };
        return null;
    };
}

/** A usage that grows with the request, four bytes a token, so that a long session passes its window's threshold. */
export function sized(body: Record<string, unknown>): Usage {
    const bytes = Buffer.byteLength(JSON.stringify({ system: body.system, tools: body.tools, messages: body.messages }));
    return { input_tokens: Math.ceil(bytes / 4), output_tokens: 20 };
}
