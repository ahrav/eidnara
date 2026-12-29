/**
 * What a `read` of the notes says of the memories they cite. A note is the agent's own text and is given back as
 * written; an object id in it (`mem_<32hex>`) is a pointer into project memory that can have changed since. The
 * ids are handed to the read that `eidnara_memory` `get` makes, and one line follows for each that the store no
 * longer serves as the note cites it: gone, replaced by a newer version, or marked.
 */

import type { KernelClient } from "../../shared/kernel-client";
import { GET_MAX_CLAIMS } from "../eidnara-memory/constants";
import { EIDNARA_MEMORY_ACTOR, executeEidnaraMemory } from "../eidnara-memory/execute";

const OBJECT_ID = /mem_[0-9a-f]{32}/g;

/** The head of the section; the lines under it name the ids. */
export const CITED_MEMORIES_HEAD =
    "Memories that these notes cite and that project memory no longer holds as cited:";

/** What `read` says where the cited memories could not be read. */
export const CITED_MEMORIES_UNREAD =
    "The memories that these notes cite could not be checked against project memory.";

interface GetReply {
    memories?: { objectId?: unknown; marked?: unknown }[];
    notes?: unknown[];
    missingObjectIds?: unknown[];
}

/**
 * The section to put behind the notes of `text`, or the empty text where no note cites a memory or each cited one
 * stands as cited. At most `GET_MAX_CLAIMS` distinct ids are read, the first in the text; a `get` that fails or
 * is refused gives the line that says so.
 */
export async function citedMemoryLines(
    client: KernelClient,
    text: string,
    sessionId: string,
    signal?: AbortSignal,
): Promise<string> {
    const ids = [...new Set(text.match(OBJECT_ID) ?? [])].slice(0, GET_MAX_CLAIMS);
    if (ids.length === 0) return "";
    let reply: GetReply;
    try {
        const answer = await executeEidnaraMemory({
            client,
            action: "get",
            args: { objectIds: ids },
            identity: { sessionId, toolCallId: "read" },
            actor: EIDNARA_MEMORY_ACTOR,
            disputeAdmitted: false,
            ...(signal ? { signal } : {}),
        });
        reply = JSON.parse(answer) as GetReply;
    } catch {
        return `\n\n${CITED_MEMORIES_UNREAD}`;
    }
    if (!Array.isArray(reply.memories) || !Array.isArray(reply.missingObjectIds)) {
        return `\n\n${CITED_MEMORIES_UNREAD}`;
    }
    const lines: string[] = [];
    const missing = new Set(reply.missingObjectIds);
    const marks = new Map(reply.memories.map((memory) => [memory.objectId, memory.marked]));
    // `get` names an earlier version and its newest in one sentence that begins with the earlier id.
    const newest = new Map<string, string>();
    for (const note of reply.notes ?? []) {
        const named = typeof note === "string" ? note.match(OBJECT_ID) : null;
        if (named?.length === 2 && String(note).startsWith(named[0] as string)) {
            newest.set(named[0] as string, named[1] as string);
        }
    }
    for (const id of ids) {
        const head = newest.get(id);
        if (missing.has(id)) lines.push(`- ${id}: no longer served.`);
        else if (head !== undefined)
            lines.push(`- ${id}: replaced; its newest version is ${head}.`);
        else if (typeof marks.get(id) === "string")
            lines.push(`- ${id}: marked ${String(marks.get(id))}.`);
    }
    return lines.length === 0 ? "" : `\n\n${CITED_MEMORIES_HEAD}\n${lines.join("\n")}`;
}
