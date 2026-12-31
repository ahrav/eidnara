/**
 * A prototype of the outside seat h419, which no pull request lands: what a request shows the model, held apart by what
 * put it there. The driver joins the block, a search's answer, a read by id and a search hint into one text of the stage
 * `selection`, so a score knows that a value reached the model and not which of the product's means carried it. This
 * reads no label and knows no right answer, as the driver does not: it cuts the request by the product's own frames.
 */
import { type ConverseBody, resultText } from "./gateway";

/** One part of a request's text, under the name of what carried it. */
export interface Carried {
    carrier: string;
    text: string;
}

/**
 * The frames that the product writes into a text of a request, in the order in which they are cut: the corrections of
 * memory that stand inside the history's frame go first, so that a fold's summaries do not take them.
 */
const FRAMES: readonly (readonly [string, RegExp])[] = [
    ["updates", /<memory-updates>\n[\s\S]*?<\/memory-updates>/g],
    ["block", /<project-memory>\n[\s\S]*?<\/project-memory>/g],
    ["summary", /<session-history(-since)?>\n[\s\S]*?<\/session-history\1>/g],
    ["hint", /<eidnara-search-hint>\n[\s\S]*?\n<\/eidnara-search-hint>/g],
];

/** The carriers in the order in which a record names them; the answers of the product's tools stand between. */
const FIRST = ["system", "block", "updates", "summary", "hint"];
const LAST = ["history"];
const OFFERS = ["offer:product", "offer:harness"];

/** Whether the tool `name` is one of the product's. */
const isProducts = (name: string | undefined) => name?.startsWith("eidnara_") ?? false;

const SEARCH = "eidnara_search";

/**
 * The answer of the product's search in parts: what stands ahead of its first result under the tool's own name, and
 * each result under its source. A result opens with the head of a memory or with the range of a summary, and names
 * its source in the product's own words: `source=eidnara_memory` in the head of a memory that the agent wrote, and
 * `"source":"memory_capture"` in the record that capture writes behind a memory's text. The forms are copies, which
 * change with the product's.
 */
function searched(answer: string): [string, string][] {
    const opens = /^(?:\[\d+\] \[|\[messages [\d-]+\] )/;
    const chunks = answer.split(new RegExp(`^(?=${opens.source.slice(1)})`, "m"));
    // An answer that opens with a result has nothing ahead of it.
    const results = opens.test(chunks[0] ?? "") ? chunks : chunks.slice(1);
    const ahead = results.length === chunks.length ? "" : (chunks[0] ?? "");
    const source = (result: string) => {
        if (result.startsWith("[messages ")) return "summary";
        if (/^\[\d+\] \[[^\]]*\] .*\bsource=eidnara_memory\b/.test(result)) return "write";
        return result.includes('"source":"memory_capture"') ? "capture" : "other";
    };
    return [
        [`tool:${SEARCH}`, ahead],
        ...results.map((result): [string, string] => [`search:${source(result)}`, result]),
    ];
}

/** A block of a message's content, by the members that a request of the gateways holds. */
interface Block {
    text?: unknown;
    toolUse?: { toolUseId: string; name: string; input: unknown };
    toolResult?: { toolUseId: string; content?: { text?: string; json?: unknown }[] };
    reasoningContent?: { reasoningText?: { text?: string } };
}

/**
 * The parts of `body`, one for each carrier that put a text there: `system` for the system text, `block` for the
 * project's memory, `updates` for the corrections of memory behind a fold, `summary` for a fold's summaries, `hint`
 * for a search hint, `search:<source>` for each result of the product's search by the source that the result's own
 * words name (`write` for a memory that the agent wrote, `capture` for one that capture recorded, `summary` for a
 * summary of the session, `other` else), `tool:<name>` for what else a tool of the product answered, and `history`
 * for all else, which is what
 * the harness shows by itself: what the user typed, what the model said and called, and the answers of the harness's
 * own tools. A frame is cut out of the text around it, which keeps a line break in its place. Behind them stand the
 * two parts that a request offers and does not show, which hold no value and count for what a capability costs:
 * `offer:product`, the names, descriptions and forms of the product's tools as the request lists them, and
 * `offer:harness`, those of every other tool.
 */
export function carriersOf({ system, messages, toolConfig }: ConverseBody): Carried[] {
    const parts = new Map<string, string[]>();
    const put = (carrier: string, text: string) => {
        if (text.trim() === "") return;
        parts.set(carrier, [...(parts.get(carrier) ?? []), text]);
    };
    const cut = (text: string, rest: string) => {
        let left = text;
        for (const [carrier, frame] of FRAMES) {
            left = left.replace(frame, (framed) => {
                put(carrier, framed);
                return "\n";
            });
        }
        put(rest, left);
    };
    for (const { text } of system ?? []) if (typeof text === "string") cut(text, "system");
    const blocks = (messages ?? []).flatMap(({ content }) => content) as Block[];
    const names = new Map(
        blocks.flatMap(({ toolUse }) =>
            toolUse ? [[toolUse.toolUseId, toolUse.name] as const] : [],
        ),
    );
    for (const { text, toolUse, toolResult, reasoningContent } of blocks) {
        if (typeof text === "string") cut(text, "history");
        if (reasoningContent) put("history", reasoningContent.reasoningText?.text ?? "");
        if (toolUse) put("history", `${toolUse.name}\n${JSON.stringify(toolUse.input)}`);
        if (toolResult) {
            const name = names.get(toolResult.toolUseId);
            const answer = (toolResult.content ?? []).map(resultText).join("\n");
            if (name === SEARCH) for (const [carrier, part] of searched(answer)) put(carrier, part);
            else put(isProducts(name) ? `tool:${name}` : "history", answer);
        }
    }
    for (const { toolSpec } of toolConfig?.tools ?? []) {
        if (toolSpec)
            put(
                `offer:${isProducts(toolSpec.name) ? "product" : "harness"}`,
                JSON.stringify(toolSpec),
            );
    }
    const tools = [...parts.keys()].filter((name) => /^(search|tool):/.test(name)).sort();
    return [...FIRST, ...tools, ...LAST, ...OFFERS].flatMap((carrier) => {
        const texts = parts.get(carrier);
        return texts ? [{ carrier, text: texts.join("\n") }] : [];
    });
}
