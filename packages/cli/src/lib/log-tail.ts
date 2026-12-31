import { closeSync, constants, fstatSync, lstatSync, openSync, readSync } from "node:fs";
import { getOlderLogPath } from "@eidnara/opencode/shared/data-path";

export const DEFAULT_LOG_TAIL_BYTES = 4 * 1024 * 1024;

export const TRUNCATED_RECORD_MARKER = "[truncated record] ";

/**
 * The last lines of the log. One that was begun a moment ago holds little, so the rest of `maxBytes` is
 * read from the log that was set aside for it; without that one, or where it cannot be read, the lines
 * of the log itself are all.
 */
export function readLogTailLines(path: string, maxBytes = DEFAULT_LOG_TAIL_BYTES): string[] {
    const { lines, unread } = readTail(path, maxBytes);
    if (unread <= 0) return lines;
    try {
        const older = readTail(getOlderLogPath(path), unread).lines;
        return [...older.slice(0, older.at(-1) === "" ? -1 : undefined), ...lines];
    } catch {
        return lines;
    }
}

/**
 * Whether the log, with the one that was set aside for it, is longer than `maxBytes`: lines stand ahead of those that
 * `readLogTailLines` gives then, and a report that tells of these has to say so.
 */
export function hasLinesAhead(path: string, maxBytes = DEFAULT_LOG_TAIL_BYTES): boolean {
    const sizeOf = (file: string): number => {
        try {
            const entry = lstatSync(file);
            return entry.isFile() ? entry.size : 0;
        } catch {
            return 0;
        }
    };
    return sizeOf(path) + sizeOf(getOlderLogPath(path)) > maxBytes;
}

/**
 * Limits the read to the final `maxBytes` to bound memory use.
 * The open mirrors the runtime logger's: O_NOFOLLOW fails on a symlink instead of reading its
 * target, so a redirected log path cannot pull another file into a report, and O_NONBLOCK lets
 * fstat reject a FIFO with no writer instead of blocking.
 */
function readTail(path: string, maxBytes: number): { lines: string[]; unread: number } {
    const { O_RDONLY, O_NOFOLLOW, O_NONBLOCK } = constants;
    const fd = openSync(path, O_RDONLY | (O_NOFOLLOW ?? 0) | (O_NONBLOCK ?? 0));
    try {
        const entry = fstatSync(fd);
        if (!entry.isFile()) throw new Error(`not a regular file: ${path}`);
        const size = entry.size;
        const start = Math.max(0, size - maxBytes);
        // One extra byte before the window tells whether the window opens on a record boundary.
        const readStart = start > 0 ? start - 1 : 0;
        const length = size - readStart;
        const buffer = Buffer.allocUnsafe(length);
        let offset = 0;
        while (offset < length) {
            const read = readSync(fd, buffer, offset, length - offset, readStart + offset);
            if (read === 0) break;
            offset += read;
        }
        const bytes = buffer.subarray(0, offset);
        if (start === 0)
            return { lines: bytes.toString("utf-8").split(/\r?\n/), unread: maxBytes - size };

        const opensOnBoundary = bytes[0] === 0x0a;
        const lines = bytes.subarray(1).toString("utf-8").split(/\r?\n/);
        if (opensOnBoundary) return { lines, unread: 0 };

        // The first split entry began mid-record or mid-UTF-8 sequence.
        const partial = lines.shift() ?? "";
        // A record larger than the window has no complete line; return its read portion with `TRUNCATED_RECORD_MARKER`.
        if (!lines.some((line) => line !== "")) {
            lines.unshift(`${TRUNCATED_RECORD_MARKER}${partial.replace(/^\uFFFD+/, "")}`);
        }
        return { lines, unread: 0 };
    } finally {
        closeSync(fd);
    }
}
