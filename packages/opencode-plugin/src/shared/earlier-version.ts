/**
 * The id of an earlier version of a memory, which a correction replaced, where a person or the agent names a memory by
 * its id. A place asks for the newest version only where its own read serves no row for the id, and names the newest
 * version only where that read serves it: the daemon tells one that no read shows as it tells a served one.
 */

import { OBJECT_ID } from "../tools/eidnara-search/bounds";
import { isAvailable, type KernelClient } from "./kernel-client";

/** The newest version of each of `objectIds`, at most 64, that is an earlier version. A lookup that fails tells of none. */
export async function newestVersions(
    client: KernelClient,
    objectIds: readonly string[],
    signal?: AbortSignal,
): Promise<ReadonlyMap<string, string>> {
    const ids = objectIds.filter((id) => OBJECT_ID.test(id));
    if (ids.length === 0) return new Map();
    const answer = await client.chainHeads({ objectIds: ids, ...(signal ? { signal } : {}) });
    if (!isAvailable(answer)) return new Map();
    return new Map([...answer.heads].filter(([id, head]) => head !== id && OBJECT_ID.test(head)));
}

export function earlierVersionText(objectId: string, newestId: string): string {
    return `${objectId} is an earlier version of ${newestId}; this answer is for the newest.`;
}
