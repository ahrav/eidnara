/**
 * The id of an earlier version of a memory, which a correction replaced, where a person or the agent names a memory by
 * its id. A place asks for the newest version only where its own read serves no row for the id, and names the newest
 * version only where that read serves it: the daemon tells one that no read shows as it tells a served one.
 */

import { OBJECT_ID } from "../tools/eidnara-search/bounds";
import { type CallOptions, isAvailable, type KernelClient } from "./kernel-client";
import { markableId } from "./memory-mark-command";

/** `newestVersions` maps earlier ids matching `form` to their chain heads. It returns an empty map when `isAvailable(answer)` is false. */
export async function newestVersions(
    client: KernelClient,
    objectIds: readonly string[],
    options: CallOptions,
    form = OBJECT_ID,
): Promise<ReadonlyMap<string, string>> {
    const ids = objectIds.filter((id) => form.test(id));
    if (ids.length === 0) return new Map();
    const answer = await client.chainHeads({ ...options, objectIds: ids });
    if (!isAvailable(answer)) return new Map();
    return new Map([...answer.heads].filter(([id, head]) => head !== id));
}

export function earlierVersionText(objectId: string, newestId: string): string {
    return `${objectId} is an earlier version of ${markableId(newestId)}; this answer is for the newest.`;
}
