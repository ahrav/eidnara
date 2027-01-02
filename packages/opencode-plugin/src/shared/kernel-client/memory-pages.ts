import { Buffer } from "node:buffer";
import type { Deadline } from "../host-client";
import {
    isAvailable,
    type KernelClient,
    type ReadArgs,
    type ReadCursor,
    type ReadResult,
} from "./client";
import { MEMORY_DOMAIN_ID, type ReadPayload, type ReadRow } from "./wire";

/** The daemon breaks commit ties by UTF-8 byte order, so ids compare as bytes here too. */
function followsCursor(before: ReadCursor, { object }: ReadRow): boolean {
    const ahead = object.created_commit_seq - before.createdCommitSeq;
    if (ahead !== 0) return ahead < 0;
    return Buffer.compare(Buffer.from(object.object_id), Buffer.from(before.objectId)) > 0;
}

/**
 * The reads go through up to sixteen pages at the first page's snapshot. A page holds at most
 * 8,192 memories and 8 MiB of row bytes, or one heavier row alone (under 31 MiB for texts without
 * redaction placeholders), so sixteen full pages cover 131,072 memories (a project that keeps 100
 * memories a day for more than three years) and charge at most 128 MiB of rows, each page with a
 * small envelope beside them; sixteen pages of one heavier row each charge under 496 MiB.
 */
const MAX_PAGES = 16;

/**
 * Reads the memories of a surface page by page, newest first, and hands each page to `take`, which ends the read by
 * `false`. No row of another kind takes a place of a page. Only the first page is gated, asks for the block's room and
 * keeps tokens; later pages read its snapshot. `read` is the first page, or the state of a read that gave none or that
 * the caller's signal cancelled. `truncated` says that memories were left unread: `take` ended the read, `maxPages` or
 * the deadline did, which is that of one read for all pages together, or the daemon refused a later page or answered it
 * from another snapshot, over another connection, or with a row at or before the cursor.
 */
export async function readMemoryPages(
    client: KernelClient,
    args: Omit<ReadArgs, "asOf" | "before" | "objectIds" | "decisionsOf" | "deadlineMs">,
    take: (page: ReadPayload) => boolean,
    bounds: { deadline?: Deadline; maxPages?: number } = {},
): Promise<{ read: ReadResult; truncated: boolean }> {
    const { deadline = client.startDeadline(), maxPages = MAX_PAGES } = bounds;
    const connection = client.connectionIdentity();
    let prior: { first: ReadResult; asOf: number; before: ReadCursor } | undefined;
    for (let pages = 1; ; pages += 1) {
        const page = await client.read({
            ...args,
            decisionsOf: MEMORY_DOMAIN_ID,
            deadlineMs: deadline.remainingMs(),
            ...(prior && { gated: false, blockRoom: false, cacheTokens: false }),
            ...(prior && { asOf: prior.asOf, before: prior.before }),
        });
        if (prior) {
            const { first, asOf, before } = prior;
            // An expired deadline ends a page too, so only the caller's own signal marks a cancelled read.
            if (!isAvailable(page) && args.signal?.aborted) return { read: page, truncated: true };
            // A reply from another daemon connection can reuse the same `known_as_of` for a different store state.
            const continues =
                isAvailable(page) &&
                page.known_as_of === asOf &&
                client.connectionIdentity() === connection &&
                page.rows.every((row) => followsCursor(before, row));
            if (!continues) return { read: first, truncated: true };
        }
        if (!isAvailable(page)) return { read: page, truncated: false };
        const first = prior?.first ?? page;
        const wantsMore = take(page);
        const last = page.rows.at(-1)?.object;
        if (!page.truncated || !wantsMore || !last || pages >= maxPages || deadline.isExpired())
            return { read: first, truncated: page.truncated };
        const before = { createdCommitSeq: last.created_commit_seq, objectId: last.object_id };
        prior = { first, asOf: page.known_as_of, before };
    }
}

/** Every memory that a read of `args` serves, as one page: `truncated` says that some were left unread. */
export async function readMemories(
    client: KernelClient,
    args: Parameters<typeof readMemoryPages>[1],
): Promise<ReadResult> {
    const rows: ReadRow[] = [];
    const { read, truncated } = await readMemoryPages(client, args, (page) => {
        for (const row of page.rows) rows.push(row);
        return true;
    });
    return isAvailable(read) ? { ...read, rows, truncated } : read;
}
