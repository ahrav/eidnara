import { estimateTokens } from "../../shared/token-estimator";

/** The query validator checks the fused route's 4 KiB UTF-8 limit before trimming or tokenization. */
export const MAX_QUERY_BYTES = 4096;
export const MAX_QUERY_TOKENS = 512;
/** The snapshot scan searches at most this many distinct words. The fused route and a list of ids take at most this many operands, repeats included. */
export const MAX_QUERY_ATOMS = 16;
/** Missing or non-finite result-limit requests default to 10. */
export const DEFAULT_SEARCH_RESULT_LIMIT = 10;
/** The fused route serves at most 32 entries. */
export const MAX_SEARCH_RESULT_LIMIT = 32;
/** The text of `searchProjectLead`, the marks around the stored texts and the words behind a cut one come on top of this budget. */
export const MAX_RENDERED_RESULT_TOKENS = 4096;
/** Renderers must apply the 1024-byte field limit before tokenization or compression. */
export const MAX_RENDER_FIELD_BYTES = 1024;

export function boundDynamicField(text: string): string {
    return truncateUtf8Bytes(text, MAX_RENDER_FIELD_BYTES);
}

/** The end of a field that the memory tool cut, and what the search says behind a memory's stored text that it cut. */
export const TRUNCATION_MARKER = "… [truncated]";

/**
 * How an answer of the search writes a stored text, which is already cut to its bound: `within` a line of the tool's, or on
 * `lines` of its own. `behind` is what the tool says behind a field.
 */
export interface FieldForm {
    within(text: string): string;
    lines(text: string): string;
    behind(words: string): string;
}

/** The form that the token bounds count: the stored texts and the tool's other words, so that no result gives way to a mark. */
export const COUNTED: FieldForm = {
    within: (text) => text,
    lines: (text) => text,
    behind: () => "",
};

/**
 * The form in which a part of an answer is shown: each stored text as it is stored, between two marks. `counted` is that
 * part in the form {@link COUNTED}. The marks are the first pair of which it holds neither, in any case and with white
 * space in it or not, so no text from outside the tool opens a field or ends one. U+0085 is white space here.
 */
export function shownForm(counted: string): FieldForm {
    const folded = counted.replace(/[\s\u0085]+/g, "").toLowerCase();
    let name = "stored";
    for (let n = 2; folded.includes(`<${name}>`) || folded.includes(`</${name}>`); n += 1) {
        name = `stored-${n}`;
    }
    const marks = [`<${name}>`, `</${name}>`];
    return {
        within: (text) => (text === "" ? "" : marks.join(text)),
        lines: (text) => marks.join(`\n${text}\n`),
        behind: (words) => words,
    };
}

/** `text` with a space for each of its line ends, by Unicode: CRLF, which is one, LF, CR, VT, FF, NEL, LS and PS. */
export function onOneLine(text: string): string {
    return text.replace(/\r\n|[\n\r\v\f\u0085\u2028\u2029]/g, " ");
}

export function renderAntiMemoryWarningLine(args: {
    trigger: string;
    rejectedStrategy: string;
    rejectionReason: string | null;
    saferAlternative: string | null | undefined;
    boundField: (text: string) => string;
    citation?: string;
    /** Marked stale: the line then tells of a rejection that has ended, and asks for no check. */
    isStale?: boolean;
}): string {
    // `boundField` can erase a non-empty alternative, so the renderer tests its output before adding the clause.
    const boundedAlternative = args.saferAlternative ? args.boundField(args.saferAlternative) : "";
    const alternative =
        boundedAlternative.length > 0 ? ` Safer alternative: ${boundedAlternative}.` : "";
    const citation = args.citation ? ` (see ${args.citation})` : "";
    const trigger = args.boundField(args.trigger);
    const reason =
        args.rejectionReason === null
            ? `stored anti-memory payload is unparseable${args.isStale ? "" : "; the approach stays rejected"}`
            : args.boundField(args.rejectionReason);
    const advice = args.isStale
        ? `The rejection no longer applies${trigger ? ` to ${trigger}` : ""}.`
        : `Verify before proceeding: confirm the rejection no longer applies to ${trigger}.`;
    return `⚠ Previously rejected: ${args.boundField(args.rejectedStrategy)}. Reason: ${reason}.${alternative} ${advice}${citation}`;
}

export type QueryBoundsViolation = "bytes" | "tokens" | "atoms";

export interface QueryBoundsDetail {
    violation: QueryBoundsViolation;
    limit: number;
    actual: number;
}

export class QueryBoundsError extends Error {
    readonly violation: QueryBoundsViolation;
    readonly limit: number;
    readonly actual: number;

    constructor(detail: QueryBoundsDetail) {
        super(describeQueryBoundsViolation(detail));
        this.name = "QueryBoundsError";
        this.violation = detail.violation;
        this.limit = detail.limit;
        this.actual = detail.actual;
    }
}

export function describeQueryBoundsViolation(detail: QueryBoundsDetail): string {
    switch (detail.violation) {
        case "bytes":
            return `query is too large: ${detail.actual} bytes of UTF-8 exceeds the ${detail.limit}-byte maximum`;
        case "tokens":
            return `query is too large: ~${detail.actual} estimated tokens exceeds the ${detail.limit}-token maximum`;
        case "atoms":
            return `query is too complex: ${detail.actual} search terms exceeds the ${detail.limit}-term maximum`;
    }
}

/**
 * Runs of letters, digits, and underscores are operands; every other character separates them.
 * `QUERY_OPERAND_SEPARATOR` is a coarse pre-check, not the daemon's atom rule.
 */
const QUERY_OPERAND_SEPARATOR = /[^\p{L}\p{N}_]+/u;

/** The operands of `query` in order, duplicates kept. */
export function splitQueryOperands(query: string): string[] {
    return query.split(QUERY_OPERAND_SEPARATOR).filter(Boolean);
}

/** Duplicates count separately in the raw boundary used by the daemon route. */
export function countQueryAtoms(query: string): number {
    return splitQueryOperands(query).length;
}

/** The id of a memory as the tool and capture write it, or as an accepted proposal of the memory reviewer writes it. */
export const OBJECT_ID = /^(?:mem_[0-9a-f]{32}|memreview-decision-[0-9a-f]{64})$/;
const OBJECT_ID_AT_COMMIT = /^(mem_[0-9a-f]{32})@\d+$/;

/** A whole query of bare ids or legacy `id@commit` tokens, deduplicated in request order. */
export function parseObjectIdQuery(query: string): string[] | null {
    const tokens = query
        .trim()
        .split(/[\s,]+/)
        .filter(Boolean);
    if (tokens.length === 0) return null;
    const ids = new Set<string>();
    for (const token of tokens) {
        const id = OBJECT_ID.test(token) ? token : OBJECT_ID_AT_COMMIT.exec(token)?.[1];
        if (id === undefined) return null;
        ids.add(id);
    }
    return [...ids];
}

/**
 * Budget-only check for whole lists of IDs, including bare or JSON-quoted `id:` selectors.
 * Whitespace, commas, and semicolons separate the list; normal routing keeps the original text.
 */
function isMemoryIdList(query: string): boolean {
    const tokens = query.split(/[\s,;]+/).filter(Boolean);
    if (tokens.length === 0) return false;
    return tokens.every((token) => {
        if (!token.startsWith("id:")) {
            return OBJECT_ID.test(token) || OBJECT_ID_AT_COMMIT.test(token);
        }
        const value = token.slice(3);
        if (OBJECT_ID.test(value)) return true;
        if (!value.startsWith('"')) return false;
        try {
            const decoded: unknown = JSON.parse(value);
            return typeof decoded === "string" && OBJECT_ID.test(decoded);
        } catch {
            return false;
        }
    });
}

export type ExplicitQueryPreparation =
    | { ok: true; query: string; ids: string[] | null; snapshotOnly: boolean }
    | ({ ok: false } & QueryBoundsDetail);

/**
 * The validator checks bytes before trimming, so an over-cap whitespace-only query rejects without trim work.
 * Prose with more operands than the fused route takes goes to the snapshot scan alone (`snapshotOnly`).
 */
export function prepareExplicitQuery(raw: string): ExplicitQueryPreparation {
    const bytes = Buffer.byteLength(raw, "utf8");
    if (bytes > MAX_QUERY_BYTES) {
        return { ok: false, violation: "bytes", limit: MAX_QUERY_BYTES, actual: bytes };
    }
    const trimmed = raw.trim();
    // An empty query is reported as missing by the caller; it needs no atom or token count.
    if (trimmed === "") return { ok: true, query: trimmed, ids: null, snapshotOnly: false };
    const ids = parseObjectIdQuery(trimmed);
    const atoms = countQueryAtoms(trimmed);
    if (atoms > MAX_QUERY_ATOMS && (ids !== null || isMemoryIdList(trimmed))) {
        return { ok: false, violation: "atoms", limit: MAX_QUERY_ATOMS, actual: atoms };
    }
    const tokens = estimateTokens(trimmed);
    if (tokens > MAX_QUERY_TOKENS) {
        return { ok: false, violation: "tokens", limit: MAX_QUERY_TOKENS, actual: tokens };
    }
    return { ok: true, query: trimmed, ids, snapshotOnly: atoms > MAX_QUERY_ATOMS };
}

/** The cast supplies the `String.prototype.isWellFormed` signature for ES2022 library typings. */
export function isWellFormed(text: string): boolean {
    return (text as string & { isWellFormed(): boolean }).isWellFormed();
}

const utf8Encoder = new TextEncoder();
let utf8Scratch = new Uint8Array(MAX_RENDER_FIELD_BYTES);

/** `truncateUtf8Bytes` returns the longest prefix of `text` that preserves surrogate pairs and fits within `maxBytes` UTF-8 bytes. */
export function truncateUtf8Bytes(text: string, maxBytes: number): string {
    // A UTF-16 code unit encodes to at most 3 bytes.
    if (text.length * 3 <= maxBytes) return text;
    // Every code unit encodes to at least one byte, so the cut falls within the first `maxBytes + 1` units.
    const window = text.length > maxBytes ? text.slice(0, maxBytes + 1) : text;
    if (Number.isSafeInteger(maxBytes) && maxBytes >= 0 && isWellFormed(window)) {
        // `Buffer.byteLength` is exact for well-formed text.
        if (text.length <= maxBytes && Buffer.byteLength(text, "utf8") <= maxBytes) return text;
        if (utf8Scratch.length < maxBytes) utf8Scratch = new Uint8Array(maxBytes);
        let { read } = utf8Encoder.encodeInto(window, utf8Scratch.subarray(0, maxBytes));
        // In a well-formed window a cut after a high surrogate splits a pair.
        if (read > 0 && (window.charCodeAt(read - 1) & 0xfc00) === 0xd800) read -= 1;
        return text.slice(0, read);
    }
    return text.slice(0, utf8PrefixEnd(text, maxBytes));
}

/** A surrogate pair encodes as one 4-byte code point; a lone surrogate encodes as 3-byte U+FFFD. The cut falls on a code point boundary. */
function utf8PrefixEnd(text: string, maxBytes: number): number {
    let bytes = 0;
    let end = 0;
    while (end < text.length) {
        const unit = text.charCodeAt(end);
        const pair = (unit & 0xfc00) === 0xd800 && (text.charCodeAt(end + 1) & 0xfc00) === 0xdc00;
        const size = pair ? 4 : unit < 0x80 ? 1 : unit < 0x800 ? 2 : 3;
        if (bytes + size > maxBytes) break;
        bytes += size;
        end += pair ? 2 : 1;
    }
    return end;
}

/** The function returns the largest index in `[0, upper]` whose prefix satisfies monotone `fits`, or -1 when none fits. */
export function binarySearchLargestFit(upper: number, fits: (index: number) => boolean): number {
    let low = 0;
    let high = upper;
    let best = -1;
    while (low <= high) {
        const mid = (low + high) >> 1;
        if (fits(mid)) {
            best = mid;
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    return best;
}

/**
 * Missing or non-finite values use the default; finite values are floored and clamped to [1, MAX_SEARCH_RESULT_LIMIT].
 */
export function normalizeSearchResultLimit(limit?: number): number {
    if (typeof limit !== "number" || !Number.isFinite(limit)) {
        return DEFAULT_SEARCH_RESULT_LIMIT;
    }
    return Math.min(MAX_SEARCH_RESULT_LIMIT, Math.max(1, Math.floor(limit)));
}
