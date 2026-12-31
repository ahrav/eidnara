/**
 * The id of an earlier version of a memory, which a correction replaced, where a person or the agent names a memory by
 * its id. A place asks for the newest version only where its own read serves no row for the id, and names the newest
 * version only where that read serves it: the daemon tells one that no read shows as it tells a served one.
 */

import { OBJECT_ID } from "../tools/eidnara-search/bounds";
import { type CallOptions, isAvailable, type KernelClient } from "./kernel-client";
import { markableId } from "./memory-mark-command";

/** `newestVersions` maps earlier ids matching `OBJECT_ID` to their chain heads. It returns an empty map when `isAvailable(answer)` is false. */
export async function newestVersions(
    client: KernelClient,
    objectIds: readonly string[],
    options: CallOptions,
): Promise<ReadonlyMap<string, string>> {
    const ids = objectIds.filter((id) => OBJECT_ID.test(id));
    if (ids.length === 0) return new Map();
    const answer = await client.chainHeads({ ...options, objectIds: ids });
    if (!isAvailable(answer)) return new Map();
    return new Map([...answer.heads].filter(([id, head]) => head !== id));
}

export function earlierVersionText(objectId: string, newestId: string): string {
    return `${objectId} is an earlier version of ${markableId(newestId)}; this answer is for the newest.`;
}

/** An id of the form of `OBJECT_ID` inside a word, in letters of either case, with no letter, digit, `_` or `-` beside it. */
const HELD_ID =
    /(?<![0-9a-z_-])(?:mem_[0-9a-f]{32}|memreview-decision-[0-9a-f]{64})(?![0-9a-z_-])/gi;

/**
 * The id that `word` holds where it is none as it stands: one that was copied with the quotes, the comma or the period
 * of the line that showed it, or typed in capitals. `undefined` for a word that is an id of that form, that holds none,
 * or that holds two.
 */
export function copiedId(word: string): string | undefined {
    if (OBJECT_ID.test(word)) return undefined;
    const held = word.match(HELD_ID) ?? [];
    return held.length === 1 ? held[0]?.toLowerCase() : undefined;
}

export function copiedIdText(word: string, objectId: string): string {
    return `"${word}" is not the id of a memory as it stands. It was read as ${objectId}, the id that it holds.`;
}
