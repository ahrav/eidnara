import { createHash } from "node:crypto";

/**
 * A terminal tells the program in it which input was pasted and not typed (bracketed paste, `ESC [ 200 ~` to
 * `ESC [ 201 ~`), and Pi and OpenCode hand each paste to a plugin as one event. A mark is what is kept of one: no text
 * of it, and enough to find it again in the message that is sent.
 */
export interface PasteMark {
    /** How many characters it shows ({@link visible}). */
    chars: number;
    /** Their SHA-256. */
    digest: string;
    /** The first of them, which a search looks for. */
    head: string;
}

/** A pasted piece of a message, in UTF-16 units, its end behind it. */
export type PastedSpan = readonly [start: number, end: number];

const HEAD_CHARS = 24;
/** Marks kept; past it the oldest goes, and its text counts as typed. */
const MAX_MARKS = 64;
/** How many places that begin like a paste are compared with it: a text of one letter repeated has as many as letters. */
const MAX_PLACES = 64;
/** A paste of more characters is taken to stand at the first place that holds it. */
const MAX_CHOSEN_CHARS = 4096;

/**
 * The characters of `text` that show, and where each stands. A harness's editor writes line ends and tabs its own way,
 * drops control characters and trims, so a paste and its copy in a message are equal in these alone.
 */
function visible(text: string): { chars: string; at: Uint32Array } {
    const at = new Uint32Array(text.length);
    let chars = "";
    let count = 0;
    let from = 0;
    for (const { index, 0: run } of text.matchAll(/[\s\p{Cc}]+/gu)) {
        chars += text.slice(from, index);
        for (let unit = from; unit < index; unit++) at[count++] = unit;
        from = index + run.length;
    }
    chars += text.slice(from);
    for (let unit = from; unit < text.length; unit++) at[count++] = unit;
    return { chars, at };
}

const digestOf = (chars: string): string =>
    createHash("sha256").update(chars, "utf16le").digest("hex");

/** The mark of a paste, `undefined` for one that shows nothing. */
export function pasteMark(pasted: string): PasteMark | undefined {
    const { chars } = visible(pasted);
    return chars === ""
        ? undefined
        : { chars: chars.length, digest: digestOf(chars), head: chars.slice(0, HEAD_CHARS) };
}

/** Whether nothing but white space stands beside the piece on its first and on its last line. */
function isWholeLines(text: string, [start, end]: PastedSpan): boolean {
    return (
        /(?:^|\n)[^\S\n]*$/.test(text.slice(Math.max(0, start - 256), start)) &&
        /^[^\S\n]*(?:\n|$)/.test(text.slice(end, end + 256))
    );
}

/** Whether a paste fills lines of its own: a name or a path pasted inside a typed sentence is a part of that sentence. */
function fillsLines(text: string, span: PastedSpan): boolean {
    return text.slice(...span).includes("\n") || isWholeLines(text, span);
}

/**
 * The pieces of `text` that `marks` name, in order: each that fills lines of its own, where the user typed words beside
 * them. A message that was pasted whole is the user's own prompt, as from a dictation tool or an editor, and has none; a
 * paste that was changed after it was put in is the user's as well, since it is found no more.
 */
export function pastedSpans(text: string, marks: Iterable<PasteMark>): PastedSpan[] {
    const { chars, at } = visible(text);
    const unitsOf = (from: number, end: number): PastedSpan => [
        at[from] as number,
        (at[end - 1] as number) + 1,
    ];
    const found: PastedSpan[] = [];
    for (const mark of marks) {
        // A short paste can stand at several places, as a line of backticks does beside the fence that the user typed
        // around it. The place that is whole lines is the likely one, and the first one else.
        let place: PastedSpan | undefined;
        let from = chars.indexOf(mark.head);
        for (let places = 0; from >= 0 && places < MAX_PLACES; places++) {
            const end = from + mark.chars;
            if (end > chars.length) break;
            const isFree = found.every(([first, last]) => end <= first || from >= last);
            if (isFree && digestOf(chars.slice(from, end)) === mark.digest) {
                place ??= [from, end];
                if (mark.chars > MAX_CHOSEN_CHARS || isWholeLines(text, unitsOf(from, end))) {
                    place = [from, end];
                    break;
                }
            }
            from = chars.indexOf(mark.head, from + 1);
        }
        if (place) found.push(place);
    }
    found.sort(([a], [b]) => a - b);
    let typed = "";
    let behind = 0;
    for (const [first, last] of found) {
        typed += `${chars.slice(behind, first)} `;
        behind = last;
    }
    typed += chars.slice(behind);
    if (!/[\p{L}\p{N}]/u.test(typed)) return [];
    return found
        .map(([first, last]) => unitsOf(first, last))
        .filter((span) => fillsLines(text, span));
}

/**
 * The newest pastes of a process. One that a message held stays, since a person takes a prompt back out of the editor's
 * history and sends it again.
 */
export class PasteMarks {
    private readonly marks: PasteMark[] = [];

    add(mark: PasteMark | undefined): void {
        if (!mark) return;
        this.marks.push(mark);
        if (this.marks.length > MAX_MARKS) this.marks.shift();
    }

    spansIn(text: string): PastedSpan[] {
        return this.marks.length === 0 ? [] : pastedSpans(text, this.marks);
    }
}

/** `value` as a mark that another process made, `undefined` for anything else. */
export function readPasteMark(value: unknown): PasteMark | undefined {
    const { chars, digest, head } = (value ?? {}) as Partial<Record<keyof PasteMark, unknown>>;
    return Number.isSafeInteger(chars) &&
        typeof digest === "string" &&
        /^[0-9a-f]{64}$/.test(digest) &&
        typeof head === "string" &&
        head.length === Math.min(chars as number, HEAD_CHARS)
        ? { chars: chars as number, digest, head }
        : undefined;
}

/** `value` as the spans of `text`: ascending, disjoint, inside it. Anything else names none. */
export function readSpans(value: unknown, text: string): PastedSpan[] {
    if (!Array.isArray(value)) return [];
    let behind = 0;
    for (const span of value) {
        if (!Array.isArray(span) || span.length !== 2) return [];
        const [start, end] = span;
        if (!Number.isSafeInteger(start) || !Number.isSafeInteger(end)) return [];
        if (start < behind || end <= start || end > text.length) return [];
        behind = end;
    }
    return value as PastedSpan[];
}

/** Whether `line` ends the code fence that `open` began, by the rule of the daemon's capture. */
function endsFence(open: string, line: string): boolean {
    const marks = line.trim();
    return marks.length >= open.length && marks === open.charAt(0).repeat(marks.length);
}

/** The marks of the code fence that `text` opens and that is still open at its end, by the same rule. */
function openFence(text: string): string | undefined {
    let open: string | undefined;
    for (const line of text.split("\n")) {
        if (open === undefined) open = /^\s*(`{3,}|~{3,})/.exec(line)?.[1];
        else if (endsFence(open, line)) open = undefined;
    }
    return open;
}

/** Line ends that hide what stands behind them from the daemon's reading of a message. */
const HIDDEN_LINE_ENDS = /\r\n?|[\v\f\u0085\u2028\u2029]/g;

export interface MarkedMessage {
    /** The message with each paste in a code fence of its own, or named by its size. */
    text: string;
    /** The pastes that `text` names alone: with them it is longer than the limit, or they reach past their fence. */
    named: PastedSpan[];
}

/**
 * The message as memory capture is given it: what the user typed as they typed it, and each pasted piece in a code fence,
 * which is how a user can tell capture by hand that a text is not their own. The fence is longer than any in the piece, so
 * nothing in it ends it. A paste with which the message is longer than `limit` bytes is named by its size in its place,
 * the longest first; its text is then offered beside the message.
 */
export function markPasted(
    text: string,
    spans: readonly PastedSpan[],
    limit: number,
): MarkedMessage {
    const sizes = spans.map(([start, end]) => Buffer.byteLength(text.slice(start, end)));
    const byLength = [...sizes.entries()].sort(([, a], [, b]) => b - a).map(([index]) => index);
    for (let count = sizes.filter((size) => size > limit).length; ; count++) {
        const isNamed = new Set(byLength.slice(0, count));
        const marked = withMarks(text, spans, sizes, isNamed);
        if (count === spans.length || Buffer.byteLength(marked) <= limit)
            return { text: marked, named: spans.filter((_, index) => isNamed.has(index)) };
    }
}

/** Where a line opens like a tag, and a line that closes one, as the daemon's capture reads them. */
const OPENS_TAG = /<([A-Za-z][\w:.-]*)(?=[\s>])/g;
const CLOSES_TAG = /^[^\S\n]*<\/([A-Za-z][\w:.-]*)(?:\s[^<>\n]*)?>[^\S\n]*$/gm;
const tagNames = (tags: RegExp, text: string): Set<string> =>
    new Set([...text.matchAll(tags)].map(([, name]) => name as string));

/**
 * Whether a tag that the paste opens is closed behind it, or one that it closes is opened ahead of it. Capture reads the
 * two as one block of text that is not the user's, through every fence between them, and what was typed there goes with
 * it.
 */
function pairsWithTagOutside(text: string, [start, end]: PastedSpan): boolean {
    const pasted = text.slice(start, end);
    if (!pasted.includes("<")) return false;
    const later = tagNames(CLOSES_TAG, text.slice(end));
    const earlier = tagNames(OPENS_TAG, text.slice(0, start));
    return (
        [...tagNames(OPENS_TAG, pasted)].some((name) => later.has(name)) ||
        [...tagNames(CLOSES_TAG, pasted)].some((name) => earlier.has(name))
    );
}

/** The text of {@link markPasted}, which names the pastes of `isNamed` and adds to them each that it has to name. */
function withMarks(
    text: string,
    spans: readonly PastedSpan[],
    sizes: readonly number[],
    isNamed: Set<number>,
): string {
    let out = "";
    let behind = 0;
    for (const [index, span] of spans.entries()) {
        const [start, end] = span;
        if (pairsWithTagOutside(text, span)) isNamed.add(index);
        out += text.slice(behind, start);
        behind = end;
        const name = `[pasted text, ${sizes[index]} bytes]`;
        const pasted = text.slice(start, end).replace(HIDDEN_LINE_ENDS, "\n");
        const open = openFence(out);
        if (open !== undefined) {
            if (pasted.split("\n").some((line) => endsFence(open, line))) isNamed.add(index);
            out += isNamed.has(index) ? name : pasted;
            continue;
        }
        // A line of the user's that ends in a colon announces the paste. Capture lets one take the standing of all that
        // follows it, since it cannot tell where the announced text ends; here it is known.
        const ahead = out.trimEnd();
        const isLeadIn = /[:\uff1a][*_]*$/.test(ahead);
        out = isLeadIn ? `${ahead} ${name}\n\n` : ahead === "" ? "" : `${ahead}\n\n`;
        if (isNamed.has(index)) {
            if (!isLeadIn) out += `${name}\n\n`;
        } else {
            let fence = "```";
            for (const [run] of pasted.matchAll(/`{3,}/g))
                if (run.length >= fence.length) fence = `${run}\``;
            out += `${fence}pasted\n${pasted}\n${fence}\n\n`;
        }
        behind += /^\s*/.exec(text.slice(end))?.[0].length ?? 0;
    }
    return (out + text.slice(behind)).trimEnd();
}
