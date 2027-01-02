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
 * that Pi puts around it. It is empty where the text holds no given file, also where it has the form of one.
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
 * this Pi tells where they end, and else the files themselves do, as they are now. Where neither does, a text that
 * `isTyped` at Pi's own terminal is the person's. Of any other, and of one that names a file of the command, all up to the
 * last closing counts as read. `passed` is then what of it can be the person's words.
 */
export function givenFiles(
    text: string,
    isTyped: boolean,
    args: readonly string[] = process.argv.slice(2),
): { files: GivenFiles; passed?: string } {
    // An extension can take the line break behind the last closing off.
    const whole = `${text}\n`;
    const starts = [...text.matchAll(/<file name="\//g)]
        .slice(0, MAX_OPENINGS)
        .map((it) => it.index);
    const names = args.filter((arg) => arg.startsWith("@")).map((arg) => basename(arg.slice(1)));
    const named = starts.filter((at) => names.includes(basename(opening(whole, at).path)));
    /** The files from `start` to `closing`. From `doubt` on, where there is one, it can be the person's. */
    const found = (start: number, closing: number, doubt = closing) => {
        const opened = opening(whole, start).end;
        const isText = whole[closing - 1] === "\n";
        const from = opened + Number(isText && whole[opened] === "\n");
        const files = [from, Math.max(from, closing - Number(isText))];
        const passed = whole.slice(doubt, closing);
        return passed.trim() ? { files, passed } : { files };
    };
    const behindClosing = (at: number) => whole.indexOf(CLOSES, at) + CLOSES.length;

    const said = ["", ...args].filter((arg) => text.endsWith(CLOSES + arg));
    if (names.length > 0 && starts[0] !== undefined && said.length > 0) {
        const end = text.length - Math.max(...said.map(({ length }) => length));
        const exact = starts.find((at) => endOnDisk(whole, at) === end);
        const start = exact ?? named[0] ?? starts[0];
        // Piped input can hold an opening of its own.
        const isSure = exact !== undefined || start === 0 || named.length <= names.length;
        return found(start, end - CLOSES.length, isSure ? undefined : behindClosing(start));
    }
    const read = starts.find((at) => endOnDisk(whole, at) > at);
    const end = read === undefined ? 0 : endOnDisk(whole, read);
    const goesOn = whole.startsWith(OPENS_A_FILE, end) && (!isTyped || named.includes(end));
    if (read !== undefined && !goesOn) return found(read, end - CLOSES.length);
    const start = read ?? named[0] ?? (isTyped ? undefined : starts[0]);
    const closing = whole.lastIndexOf(CLOSES);
    if (start === undefined || (closing < start && named.length === 0)) return { files: [] };
    if (closing < start) return found(start, text.length, start);
    const isOfTheCommand = read === undefined && named.length > 0;
    return found(start, closing, isOfTheCommand ? behindClosing(start) : Math.max(end, start));
}

/** `text` without the blocks of `files`: what the person typed beside them, and what was piped in. */
export function besideGivenFiles(text: string, [from, to]: GivenFiles = []): string {
    if (from === undefined || to === undefined) return text;
    const behind = text.slice(to).replace(/^\n?<\/file>(?:\n|$)/, "");
    return text.slice(0, text.lastIndexOf(OPENS_A_FILE, from)) + behind;
}

/** The place in bytes of `files`, which stand in `stored`, in `text`, which another extension may have made of it. */
export function filesAgain(text: string, stored: string, files: GivenFiles): number[] {
    const [from = 0, to] = files;
    const at = text === stored ? from : text.indexOf(stored.slice(from, to));
    const moved = at < 0 ? givenFiles(text, false).files : files.map((place) => place - from + at);
    return moved.map((place) => Buffer.byteLength(text.slice(0, place)));
}

/** Whether a list of transient tools takes `read`, whose result a given file counts as. */
export function namesRead(names: readonly string[] = []): boolean {
    return names.some((name) =>
        name.endsWith("*") ? "read".startsWith(name.slice(0, -1)) : name === "read",
    );
}
