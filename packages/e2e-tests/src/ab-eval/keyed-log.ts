/**
 * The plain log of a keyed arm: one row for each turn the arm lived, oldest first. A lookup gives the row of one id,
 * and a search the rows that hold every word it asks for. It ranks nothing, retires nothing and stems nothing.
 */
import { accessSync, appendFileSync, closeSync, constants, openSync, readFileSync } from "node:fs";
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
export const DEFAULT_LIMIT = 5;
const SNIPPET = 240;

/** `text` cut at `OUTPUT_BYTES`; a character that the cut would split is left out. */
function cut(text: string): string {
    const head = Buffer.from(text).subarray(0, OUTPUT_BYTES);
    return new TextDecoder("utf-8", { ignoreBOM: true }).decode(head, { stream: true });
}

/** Runs `use` on a descriptor of a file that stands and is no symbolic link; `flags` say what for. */
function opened<T>(path: string, flags: number, use: (file: number) => T): T {
    const file = openSync(path, flags | constants.O_NOFOLLOW);
    try {
        return use(file);
    } finally {
        closeSync(file);
    }
}

/** The bytes of a file, where no symbolic link stands in its place. */
export function readUnlinked(path: string): Buffer {
    return opened(path, constants.O_RDONLY, (file) => readFileSync(file));
}

/** Appends `line` to a file that stands: a lost one fails the write in place of starting anew, and so does a link. */
export function appendLine(path: string, line: unknown): void {
    const flags = constants.O_WRONLY | constants.O_APPEND;
    opened(path, flags, (file) => appendFileSync(file, `${JSON.stringify(line)}\n`));
}

/** Appends `row` with each tool output cut at `OUTPUT_BYTES`. */
export function appendRow(path: string, row: KeyedRow): void {
    const tools = row.tools.map((tool) => ({ ...tool, output: cut(tool.output) }));
    appendLine(path, { ...row, tools });
}

/** The rows of the log; a missing one throws, since it would read as a log without a turn. */
function rows(path: string): KeyedRow[] {
    accessSync(path);
    return readJsonl<KeyedRow>(path);
}

export function lookup(path: string, { id }: { id: string }): KeyedRow | undefined {
    return rows(path).find((row) => row.id === id);
}

/** The names and values a tool input holds, as text; its JSON form would join an escaped line break to the word behind it. */
export function textOf(value: unknown): string {
    if (value === null || typeof value !== "object") return String(value);
    return (Array.isArray(value) ? value : Object.entries(value).flat()).map(textOf).join("\n");
}

/** What the turn of a row said and did, as the text that a search reads. */
export function rowText({ user, tools, answer }: KeyedRow): string {
    const used = tools.flatMap((tool) => [tool.name, textOf(tool.input), tool.output]);
    return [user, ...used, answer].join("\n");
}

/**
 * The words of a query stand between white space, commas and semicolons, without the punctuation around them; a hyphen
 * and any sign inside a word belong to it.
 */
function wordsOf(query: string): string[] {
    return query
        .split(/[\s,;]+/)
        .map((word) => word.match(/[\p{L}\p{N}-](?:.*[\p{L}\p{N}-])?\p{M}*/u)?.[0] ?? "")
        .filter((word) => /[\p{L}\p{N}]/u.test(word));
}

/**
 * The newest rows that hold every word of `query`, by the whole-word rule of `carries`, to which a letter outside
 * ASCII is a boundary; a query of no word finds none.
 */
export function search(
    path: string,
    { query, limit = DEFAULT_LIMIT }: { query: string; limit?: number },
): SearchHit[] {
    const words = wordsOf(query).map(standalone);
    const hits: SearchHit[] = [];
    if (words.length === 0) return hits;
    for (const row of rows(path).reverse()) {
        if (hits.length >= limit) break;
        const text = rowText(row);
        const places = words.map((word) => text.search(word));
        if (places.includes(-1)) continue;
        const from = Math.min(Math.max(...places) - SNIPPET / 2, text.length - SNIPPET);
        hits.push({ id: row.id, snippet: text.slice(Math.max(0, from)).slice(0, SNIPPET) });
    }
    return hits;
}
