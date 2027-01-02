import { statSync } from "node:fs";
import { basename } from "node:path";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";

/**
 * How Pi 1.8.0 to 1.12.0 open and close the block of a file that was given with a message (`file-processor.js`). Ahead of
 * the blocks stands piped input, and behind them the first message of the command, with nothing between. Nothing in the
 * text is escaped, and Pi's `input` event has the joined text alone.
 */
export const OPENS_A_FILE = '<file name="/';
const CLOSES = "</file>\n";
/** What stands between the two for a picture: Pi's own words on it, or nothing. */
const PICTURE = /(?:\[Image[: ][^\n]*\]\n?)*<\/file>\n/y;
/** A text with more openings is no message that Pi made. */
const MAX_OPENINGS = 256;

/**
 * Where what was read of the given files stands in the first text of a message, in UTF-16 units, without the line breaks
 * that Pi puts around it.
 */
export type GivenFiles = readonly number[];

/** The path that the opening at `at` names, and where that opening ends. A path can hold a line break. */
function opening(text: string, at: number): { path: string; end: number } {
    const line = text.indexOf("\n", at);
    const ends = text.startsWith('">', line - 2) ? line - 2 : text.indexOf('">', at);
    return {
        path: text.slice(at + OPENS_A_FILE.length - 1, Math.max(ends, 0)),
        end: Math.max(ends + 2, at),
    };
}

/** Where the blocks from `at` on end by what the files that they name hold now. A file larger than the text is not read. */
function endOnDisk(text: string, at: number): number {
    if (!text.startsWith(OPENS_A_FILE, at)) return at;
    const { path, end } = opening(text, at);
    try {
        if (text[end] === "\n") {
            const read = readRegularFileSync(path, 3 * text.length + 3).replace(/^\uFEFF/, "");
            const block = `\n${read}\n${CLOSES}`;
            return text.startsWith(block, end) ? endOnDisk(text, end + block.length) : at;
        }
        PICTURE.lastIndex = end;
        const isPicture = statSync(path).isFile() && PICTURE.test(text);
        return isPicture ? endOnDisk(text, PICTURE.lastIndex) : at;
    } catch {
        return at;
    }
}

/**
 * Looks in `text`, the first text of a user's message, for the files that were given with it. The command that started
 * this Pi tells where they end, and else the files themselves do, as they are now. What neither tells, but has the form of
 * a file, is read as one all the same, up to the last line that can close it. `passed` is then the place of what can be
 * the person's words. Of a message that she `isTyped` at Pi's own terminal the form counts at the beginning alone.
 */
export function givenFiles(
    text: string,
    isTyped: boolean,
    args: readonly string[] = process.argv.slice(2),
): { files: GivenFiles; passed?: GivenFiles } | undefined {
    const starts: number[] = [];
    for (const { index } of text.matchAll(/<file name="\//g))
        if (starts.push(index) === MAX_OPENINGS) break;
    // An extension can take the line break behind the last closing off.
    const whole = `${text}\n`;
    const names = args.filter((arg) => arg.startsWith("@")).map((arg) => basename(arg.slice(1)));
    const named = starts.filter((at) => names.includes(basename(opening(whole, at).path)));
    /** Where a file that opens at `at` can end at the latest by its form, and `at` where none does. */
    const lastEnd = (at: number): number => {
        const { path, end } = opening(whole, at);
        if (!whole.startsWith(OPENS_A_FILE, at) || path === "") return at;
        const isText = whole[end] === "\n";
        const closing = isText ? whole.lastIndexOf(`\n${CLOSES}`) + 1 : whole.indexOf(CLOSES, end);
        return closing < end ? at : lastEnd(closing + CLOSES.length);
    };
    /** The files from `start` to `end`, and what follows them in that form. From `doubt` on it can be the person's. */
    const found = (start: number, end: number, doubt = end) => {
        const last = lastEnd(end);
        const closing = whole.endsWith(CLOSES, last) ? last - CLOSES.length : last;
        const isText = whole[closing - 1] === "\n";
        const opened = opening(whole, start).end;
        const from = opened + Number(isText && whole[opened] === "\n");
        const files = [from, Math.max(from, closing - Number(isText))];
        return whole.slice(doubt, closing).trim() ? { files, passed: [doubt, closing] } : { files };
    };

    const said = ["", ...args].filter((arg) => text.endsWith(CLOSES + arg));
    if (named[0] !== undefined && said.length > 0) {
        const end = text.length - Math.max(...said.map(({ length }) => length));
        // Piped input can hold such an opening too, and is read by its form where the message begins with one.
        const start = starts[0] === 0 ? 0 : named[0];
        const isSure = named[0] === 0 || (start > 0 && named.length <= names.length);
        return found(start, end, isSure ? end : start);
    }
    for (const start of starts) {
        const read = endOnDisk(whole, start);
        if (read > start) return found(start, read);
        const isNamed = named.includes(start);
        if (isTyped && start > 0 && !isNamed) continue;
        const last = lastEnd(start);
        const firstEnd = whole.indexOf(CLOSES, start) + CLOSES.length;
        if (last > start) return found(start, last, isNamed ? firstEnd : start);
        if (isNamed) return found(start, text.length, start);
    }
    return undefined;
}

/** Where the block of the first of `files` opens. What was read can begin with an opening of its own. */
const openedAt = (text: string, [from = 0]: GivenFiles) => text.lastIndexOf(OPENS_A_FILE, from - 1);

/** `text` without the blocks of `files`: what the person typed beside them, and what was piped in. */
export function besideGivenFiles(text: string, files: GivenFiles | undefined): string {
    if (!files) return text;
    const behind = text.slice(files[1]).replace(/^\n?<\/file>(?:\n|$)/, "");
    return text.slice(0, openedAt(text, files)) + behind;
}

/** The place of `files`, which stand in `stored`, in `text`, where another extension has changed what is around them. */
export function filesAgain(
    text: string,
    stored: string,
    files: GivenFiles,
): GivenFiles | undefined {
    const opened = openedAt(stored, files);
    const at = text.indexOf(stored.slice(opened, files[1]));
    return at < 0 ? undefined : files.map((place) => place - opened + at);
}

/** `files` as the daemon counts them, in the bytes of `text`. */
export const filesInBytes = (text: string, files: GivenFiles): number[] =>
    files.map((place) => Buffer.byteLength(text.slice(0, place)));

/** Whether a list of transient tools takes `read`, whose result a given file counts as. */
export function namesRead(names: readonly string[] = []): boolean {
    return names.some((name) =>
        name.endsWith("*") ? "read".startsWith(name.slice(0, -1)) : name === "read",
    );
}
