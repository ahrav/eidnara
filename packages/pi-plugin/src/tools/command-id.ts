import { createHash } from "node:crypto";

/** The daemon rejects a facade `command_id` longer than this many UTF-8 bytes. */
export const COMMAND_ID_MAX_BYTES = 128;

/** Hashing makes repeated oversized ids produce the same bounded id, so a retry keeps its identity. */
export function boundedCommandId(id: string): string {
    if (Buffer.byteLength(id) <= COMMAND_ID_MAX_BYTES) return id;
    return `pi-${createHash("sha256").update(id).digest("hex")}`;
}

/**
 * The id of this execution of a tool call, which a write's identity derives from. A provider can give two calls of one
 * session one id, as a server does that numbers the calls of each answer from zero. The session's branch then holds a
 * result under the id already: the call is a later execution, not the first one delivered again, which has no result
 * yet. It gets an id of its own, so its write is neither refused as a reused key nor answered as the first one's
 * repeat. The daemon's recorder of tool results reads two turns under one call id as two executions in the same way. A
 * first execution keeps the provider's id, so its ids are those of every earlier build.
 */
export function executionCallId(
    branch: readonly { type?: string; message?: unknown }[],
    toolCallId: string,
): string {
    let earlier = 0;
    for (const entry of branch) {
        if (entry.type !== "message") continue;
        const message = entry.message as { role?: unknown; toolCallId?: unknown } | undefined;
        if (message?.role === "toolResult" && message.toolCallId === toolCallId) earlier += 1;
    }
    return earlier === 0 ? toolCallId : `${toolCallId}#execution-${earlier + 1}`;
}
