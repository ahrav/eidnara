// Seat h301 (outside, explore, system): the meter of "the small window".
// Counts one model request (Anthropic Messages shape) by whose text each part is:
//   the harness's (its system text, its own tools), Eidnara's by kind (its tools, its guidance, each tagged
//   block, the calls and results of its own tools), and the person's (typed messages, the model's answers and
//   calls of the harness's tools, the results of those tools).
// Tokens: ai-tokenizer 1.0.6, encoding `claude`, the count the repository's own tests use.
import Tokenizer from "../../../node_modules/ai-tokenizer/dist/index.js";
import * as claudeEncoding from "../../../node_modules/ai-tokenizer/dist/encoding/claude.js";

export type Json = Record<string, unknown>;
const tokenizer = new Tokenizer({
    ...claudeEncoding,
    stringEncoder: Object.assign(Object.create(null) as Record<string, number>, claudeEncoding.stringEncoder),
});
const cache = new Map<string, number>();
export const tok = (text: string): number => {
    if (text.length === 0) return 0;
    const known = cache.get(text);
    if (known !== undefined) return known;
    const n = tokenizer.encode(text, "all").length;
    if (text.length > 24) cache.set(text, n);
    return n;
};
export const bytes = (text: string): number => Buffer.byteLength(text, "utf8");

// A block that the product writes stands between a pair of tags of one name.
const TAG = /<([a-z][a-z0-9_-]*)(?: [^>]*)?>[\s\S]*?<\/\1>/g;
// The tags of the product; a tag of another name inside a message is counted as `other-tag`.
export const EIDNARA_TAGS = new Set([
    "project-memory", "session-history", "project-docs", "memory-updates", "notes", "session-notes",
    "eidnara-search-hint", "eidnara-search-auto", "system-reminder", "instruction",
]);
export const marker = (turn: number) => `[turn-${String(turn).padStart(4, "0")}]`;
export const fileBegin = (turn: number) => `[file-${String(turn).padStart(4, "0")}-begin]`;
export const fileEnd = (turn: number) => `[file-${String(turn).padStart(4, "0")}-end]`;

export interface Split {
    /** Tokens of each tagged block by tag name. */
    tags: Record<string, number>;
    /** The text with every tagged block taken out. */
    rest: string;
}
export function splitTags(text: string): Split {
    const tags: Record<string, number> = {};
    if (!text.includes("</")) return { tags, rest: text };
    const rest = text.replace(TAG, (whole, name: string) => {
        tags[name] = (tags[name] ?? 0) + tok(whole);
        return "";
    });
    return { tags, rest };
}
const add = (into: Record<string, number>, from: Record<string, number>) => {
    for (const [name, n] of Object.entries(from)) into[name] = (into[name] ?? 0) + n;
};
const blockText = (block: Json): string => {
    if (typeof block.text === "string") return block.text;
    if (typeof block.thinking === "string") return block.thinking;
    if (block.type === "tool_result")
        return typeof block.content === "string" ? block.content : ((block.content as Json[] | undefined) ?? []).map(blockText).join("\n");
    return "";
};
const asBlocks = (content: unknown): Json[] =>
    typeof content === "string" ? [{ type: "text", text: content }] : Array.isArray(content) ? (content as Json[]) : [];

export interface Measure {
    tokens: number;
    systemTokens: number; systemPlain: number; systemTags: Record<string, number>;
    harnessTools: number; eidnaraTools: number; toolNames: string[];
    /** Every listed tool with the tokens of its definition; a tool that the harness alone does not list is the product's. */
    toolRows: { name: string; tokens: number }[];
    messageTags: Record<string, number>;
    typed: number; answers: number; calls: number; results: number;
    /** Text in user messages that holds no typed message of the day: a placeholder, a notice, a harness's own summary. */
    untyped: number;
    /** The marks `§N§` that the product sets ahead of a message, and their tokens. */
    tagMarks: number; tagMarkTokens: number;
    eidnaraCalls: number; eidnaraResults: number;
    messageCount: number;
    /** Typed messages of earlier turns that stand word for word, and file results that stand whole. */
    typedKept: number[]; filesKept: number[]; filesHalf: number[];
    rulesInBlock: number; notesShown: number; historySegments: number;
    /** The newest tag number `§N§` and the tag numbers that stand on results of the harness's tools. */
    resultTags: number[];
    lastUserText: string;
}

interface Found { name: string; text: string }
/** Takes the product's tagged blocks out of `text`; a tag of another name stays where it is. */
function cutBlocks(text: string, found: Found[]): string {
    if (!text.includes("</")) return text;
    return text.replace(TAG, (whole, name: string) => {
        if (!EIDNARA_TAGS.has(name)) return whole;
        found.push({ name, text: whole });
        return "";
    });
}
const MARK_TOKENS = tok("§12§ a") - tok("a");
const TURN = /\[turn-(\d{4})\]/g;
const FILE_BEGIN = /\[file-(\d{4})-begin\]/g;
const FILE_END = /\[file-(\d{4})-end\]/g;
const numbers = (text: string, pattern: RegExp): number[] => Array.from(text.matchAll(pattern), (m) => Number(m[1]));

export function measure(body: Json): Measure {
    const systemText = asBlocks(body.system).map(blockText).join("\n");
    const systemFound: Found[] = [];
    const systemRest = cutBlocks(systemText, systemFound);
    const systemTags: Record<string, number> = {};
    for (const block of systemFound) systemTags[block.name] = (systemTags[block.name] ?? 0) + tok(block.text);
    const systemPlain = tok(systemRest);
    const systemTokens = systemPlain + Object.values(systemTags).reduce((s, n) => s + n, 0);

    const tools = Array.isArray(body.tools) ? (body.tools as Json[]) : [];
    const toolRows = tools.map((t) => ({ name: String(t.name), tokens: tok(JSON.stringify(t)) }));
    const eidnaraToolRows = toolRows.filter((t) => t.name.startsWith("eidnara_"));
    const eidnaraTools = eidnaraToolRows.reduce((s, t) => s + t.tokens, 0);
    const harnessTools = toolRows.reduce((s, t) => s + t.tokens, 0) - eidnaraTools;

    const messages = Array.isArray(body.messages) ? (body.messages as Json[]) : [];
    const useNames = new Map<string, string>();
    for (const message of messages)
        for (const block of asBlocks(message.content)) if (block.type === "tool_use") useNames.set(String(block.id), String(block.name));
    const messageFound: Found[] = [];
    const m: Measure = {
        tokens: 0, systemTokens, systemPlain, systemTags,
        harnessTools, eidnaraTools, toolNames: toolRows.map((t) => t.name), toolRows, messageTags: {},
        typed: 0, answers: 0, calls: 0, results: 0, untyped: 0, tagMarks: 0, tagMarkTokens: 0, eidnaraCalls: 0, eidnaraResults: 0,
        messageCount: messages.length, typedKept: [], filesKept: [], filesHalf: [],
        rulesInBlock: 0, notesShown: 0, historySegments: 0, resultTags: [], lastUserText: "",
    };
    for (const message of messages) {
        for (const block of asBlocks(message.content)) {
            if (block.type === "tool_use") {
                const n = tok(String(block.name)) + tok(JSON.stringify(block.input ?? {}));
                if (String(block.name).startsWith("eidnara_")) m.eidnaraCalls += n;
                else m.calls += n;
            } else if (block.type === "tool_result") {
                const text = blockText(block);
                const name = useNames.get(String(block.tool_use_id)) ?? "";
                if (name.startsWith("eidnara_")) {
                    m.eidnaraResults += tok(text);
                    continue;
                }
                const rest = cutBlocks(text, messageFound);
                m.results += tok(rest);
                const begins = numbers(rest, FILE_BEGIN);
                const ends = new Set(numbers(rest, FILE_END));
                for (const n of begins) (ends.has(n) ? m.filesKept : m.filesHalf).push(n);
                const tag = /§(\d+)§/.exec(text);
                if (tag) m.resultTags.push(Number(tag[1]));
            } else {
                const text = blockText(block);
                if (message.role === "assistant") {
                    m.answers += tok(text);
                    continue;
                }
                const rest = cutBlocks(text, messageFound);
                const named = numbers(rest, TURN);
                if (named.length > 0) m.typed += tok(rest);
                else m.untyped += tok(rest);
                m.typedKept.push(...named);
                if (rest.trim().length > 0) m.lastUserText = rest;
            }
        }
    }
    for (const block of messageFound) m.messageTags[block.name] = (m.messageTags[block.name] ?? 0) + tok(block.text);
    for (const block of [...systemFound, ...messageFound]) {
        if (block.name === "project-memory" || block.name === "memory-updates") m.rulesInBlock += (block.text.match(/Rule \d+:/g) ?? []).length;
        if (block.name === "notes" || block.name === "session-notes") m.notesShown += (block.text.match(/Note \d+:/g) ?? []).length;
        if (block.name === "session-history") m.historySegments += (block.text.match(/\[turn-\d{4}\]/g) ?? []).length;
    }
    m.tagMarks = (JSON.stringify(messages).match(/§\d+§/g) ?? []).length;
    m.tagMarkTokens = m.tagMarks * MARK_TOKENS;
    m.tokens =
        systemTokens + harnessTools + eidnaraTools + m.untyped + m.typed + m.answers + m.calls + m.results + m.eidnaraCalls + m.eidnaraResults +
        Object.values(m.messageTags).reduce((s, n) => s + n, 0);
    return m;
}
