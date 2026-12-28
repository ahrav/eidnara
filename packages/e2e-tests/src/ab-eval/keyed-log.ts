/**
 * The plain log of a keyed arm: one row for each turn the arm lived, oldest first. A lookup gives the row of one id,
 * and a search the rows that hold every word it asks for. It ranks nothing, retires nothing and stems nothing.
 */
import { appendFileSync } from "node:fs";
import type { ToolExchange } from "./gateway";
import { readJsonl } from "./results";
import { standalone } from "./world";

/** The two files under a keyed arm's `keyed/` directory: the driver writes the first, the server the second. */
export const TURNS_FILE = "turns.jsonl";
export const CALLS_FILE = "calls.jsonl";

export interface KeyedRow {
    /** The driver's key of the turn. */
    id: string;
    session: number;
    turn: number;
    user: string;
    tools: ToolExchange[];
    answer: string;
}

export interface SearchHit {
    id: string;
    snippet: string;
}

/** Working values, which no measurement chose. */
const OUTPUT_BYTES = 16 * 1024;
const DEFAULT_LIMIT = 5;
const SNIPPET_CHARS = 240;

/** `text` cut at `OUTPUT_BYTES`; a character that the cut would split is left out. */
function cut(text: string): string {
    const head = Buffer.from(text).subarray(0, OUTPUT_BYTES);
    return new TextDecoder("utf-8", { ignoreBOM: true }).decode(head, { stream: true });
}

export function appendRow(path: string, row: KeyedRow): void {
    const tools = row.tools.map((tool) => ({ ...tool, output: cut(tool.output) }));
    appendFileSync(path, `${JSON.stringify({ ...row, tools })}\n`);
}

export function lookup(path: string, { id }: { id: string }): KeyedRow | undefined {
    return readJsonl<KeyedRow>(path).find((row) => row.id === id);
}

/** The values a tool input holds, as text; its JSON form would join an escaped line break to the word behind it. */
function textOf(value: unknown): string {
    return value !== null && typeof value === "object"
        ? Object.values(value).map(textOf).join("\n")
        : String(value);
}

/** The words of a query stand between white space, without the punctuation around them; a hyphen belongs to its word. */
function wordsOf(query: string): string[] {
    return query
        .split(/\s+/)
        .map((word) => word.replace(/^[^\p{L}\p{N}-]+|[^\p{L}\p{N}-]+$/gu, ""))
        .filter((word) => /[\p{L}\p{N}]/u.test(word));
}

/** The newest rows that hold every word of `query`, by the whole-word rule of `carries`; a query of no word finds none. */
export function search(
    path: string,
    { query, limit = DEFAULT_LIMIT }: { query: string; limit?: number },
): SearchHit[] {
    const words = wordsOf(query).map(standalone);
    const hits: SearchHit[] = [];
    if (words.length === 0) return hits;
    for (const row of readJsonl<KeyedRow>(path).reverse()) {
        if (hits.length >= limit) break;
        const text = [row.user, ...row.tools.map(textOf), row.answer].join("\n");
        const places = words.map((word) => text.search(word));
        if (places.includes(-1)) continue;
        const from = Math.max(0, Math.max(...places) - SNIPPET_CHARS / 2);
        hits.push({ id: row.id, snippet: text.slice(from, from + SNIPPET_CHARS) });
    }
    return hits;
}
