/**
 * What another extension of Pi changed in the array of a request before Eidnara's `context` handler got it. Pi asks the
 * extensions in turn. Two changes are taken, and each is made again in what goes to the model: a message of the role
 * `user` or `custom` that the session does not hold, and a note that is left out, which is a message of the role
 * `custom` that an extension wrote, as Pi's own example `plan-mode` does.
 */

import { ReferenceableAllowance } from "@eidnara/opencode/hooks/context/transform-capture";

import { isPiRole, withoutDetails } from "./pi-ck";

type Json = Record<string, unknown>;

export interface ChangedContext {
    /** The session's own messages in order, each as the array holds it, with {@link NOTE_LEFT_OUT} for a missing note. */
    readonly messages: readonly Json[];
    /** The same as the session has them, by which each finds its entry. */
    readonly own: readonly Json[];
    /** What the array holds beside them: each message, and the index of the own one that it stands behind, or -1. */
    readonly others: readonly { readonly behind: number; readonly message: Json }[];
    /** The length of {@link others} in JSON. */
    readonly otherBytes: number;
}

/** All that the daemon gets of a note that the array lacks, beside its id. */
export const NOTE_LEFT_OUT: Json = { role: "custom", content: "[left out by another extension]" };

/** The same message in both arrays. Pi stamps a live note before it writes its entry, so a note goes by its content. */
function keyOf(message: Json): string {
    switch (message.role) {
        case "custom":
            return JSON.stringify(["custom", message.customType, message.content]);
        case "branchSummary":
        case "compactionSummary":
            return JSON.stringify([message.role, message.fromId, message.summary]);
        default:
            return JSON.stringify([message.role, message.timestamp, message.toolCallId]);
    }
}

function jsonBytes(message: Json): number | undefined {
    const isPlain = (value: Json) => new ReferenceableAllowance().admits(value);
    const plain = isPlain(message) ? message : withoutDetails(message);
    return plain === message || isPlain(plain)
        ? Buffer.byteLength(JSON.stringify(plain))
        : undefined;
}

/**
 * `undefined` where `array` is what the session holds, but for a failed answer, which Pi drops ahead of its retry, and
 * `null` where it differs by more than the two changes.
 */
export function changedContext(
    array: readonly Json[],
    session: readonly Json[],
): ChangedContext | null | undefined {
    const source = session.filter(({ role }) => role !== "system");
    const keys = source.map(keyOf);
    const held = new Set(keys);
    const messages: Json[] = [];
    const own: Json[] = [];
    const others: { behind: number; message: Json }[] = [];
    let otherBytes = 0;
    let next = 0;
    const lacksOnlyNotes = (end: number): boolean => {
        for (; next < end; next += 1) {
            const message = source[next] as Json;
            if (message.role === "assistant" && message.stopReason === "error") continue;
            if (message.role !== "custom") return false;
            own.push(message);
            messages.push(NOTE_LEFT_OUT);
        }
        return true;
    };
    for (const message of array) {
        if (!isPiRole(message.role)) return null;
        const key = keyOf(message);
        if (held.has(key)) {
            const place = keys.indexOf(key, next);
            if (place < 0 || !lacksOnlyNotes(place)) return null;
            own.push(source[place] as Json);
            messages.push(message);
            next = place + 1;
            continue;
        }
        // An answer or a result that was put in could part a call from its result.
        const isAdded = message.role === "user" || message.role === "custom";
        const bytes = isAdded ? jsonBytes(message) : undefined;
        if (bytes === undefined) return null;
        others.push({ behind: messages.length - 1, message });
        otherBytes += bytes;
    }
    if (!lacksOnlyNotes(source.length)) return null;
    if (others.length === 0 && !messages.includes(NOTE_LEFT_OUT)) return undefined;
    return { messages, own, others, otherBytes };
}

/**
 * The messages of a request with the two changes made again. `index` is the place of one in
 * {@link ChangedContext.messages}, and `undefined` for one that the daemon made. What stood behind a message that a
 * summary covers stands behind the summary.
 */
export function withChange(
    { messages, others }: ChangedContext,
    request: readonly { readonly message: Json; readonly index: number | undefined }[],
): Json[] {
    const sent: Json[] = [];
    let next = 0;
    const addThrough = (index: number): void => {
        for (; next < others.length && (others[next]?.behind ?? 0) <= index; next += 1)
            sent.push(others[next]?.message as Json);
    };
    for (const { message, index } of request) {
        if (index !== undefined) addThrough(index - 1);
        if (index === undefined || messages[index] !== NOTE_LEFT_OUT) sent.push(message);
        if (index !== undefined) addThrough(index);
    }
    addThrough(messages.length);
    return sent;
}
