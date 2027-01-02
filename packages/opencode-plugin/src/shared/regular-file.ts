import type { Stats } from "node:fs";
import { closeSync, constants, fstatSync, openSync, readFileSync, readSync } from "node:fs";
import { open } from "node:fs/promises";

/**
 * A FIFO without a writer blocks a blocking read-only open; O_NONBLOCK lets the function reject it after fstat.
 * Callers see `ENOENT` for missing paths and an `Error` for non-regular files. When `options.noFollow` is true and
 * the platform supports `O_NOFOLLOW`, a symbolic link at `filePath` fails the open with `ELOOP`. `options.opened` takes
 * the status of the opened file, which a name looked up again need not lead to.
 */
export function readRegularFileBytesSync(
    filePath: string,
    maxBytes?: number,
    options: { readonly noFollow?: boolean; readonly opened?: { stat?: Stats } } = {},
): Buffer {
    const { O_RDONLY, O_NONBLOCK, O_NOFOLLOW } = constants;
    const fd = openSync(
        filePath,
        O_RDONLY | (O_NONBLOCK ?? 0) | (options.noFollow === true ? (O_NOFOLLOW ?? 0) : 0),
    );
    try {
        const stat = fstatSync(fd);
        if (options.opened) options.opened.stat = stat;
        if (!stat.isFile()) {
            throw new Error(`not a regular file: ${filePath}`);
        }
        if (maxBytes === undefined) return readFileSync(fd);
        if (stat.size > maxBytes) {
            throw new Error(`file exceeds ${maxBytes} bytes: ${filePath}`);
        }
        const buffer = Buffer.allocUnsafe(stat.size + 1);
        let length = 0;
        while (length < buffer.length) {
            const count = readSync(fd, buffer, length, buffer.length - length, length);
            if (count === 0) break;
            length += count;
        }
        if (length > stat.size) {
            throw new Error(`file grew while it was read: ${filePath}`);
        }
        return buffer.subarray(0, length);
    } finally {
        closeSync(fd);
    }
}

/** The text of `readRegularFileBytesSync`, with U+FFFD in place of each byte that is not UTF-8. */
export function readRegularFileSync(
    filePath: string,
    maxBytes?: number,
    options?: { readonly noFollow?: boolean },
): string {
    return readRegularFileBytesSync(filePath, maxBytes, options).toString("utf8");
}

export async function readRegularFile(filePath: string): Promise<string> {
    const { O_RDONLY, O_NONBLOCK } = constants;
    const handle = await open(filePath, O_RDONLY | (O_NONBLOCK ?? 0));
    try {
        if (!(await handle.stat()).isFile()) {
            throw new Error(`not a regular file: ${filePath}`);
        }
        return await handle.readFile("utf8");
    } finally {
        await handle.close();
    }
}
