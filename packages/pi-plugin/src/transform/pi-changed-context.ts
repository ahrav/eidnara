/**
 * What another extension of Pi changed in the array of a request before Eidnara's `context` handler got it. Pi asks the
 * extensions in turn, and each can put a message in or take one out, as Pi's own example `plan-mode` does. A pass finds
 * the id of each message by the session's branch, so it goes by the session's own messages, and the other extension's
 * change is made again in what goes to the model. Of a message that was taken out the daemon, and so a summary, gets the
 * place and none of the words.
 */

type Json = Record<string, unknown>;

export interface ChangedContext {
    /** The session's own messages, as Pi has them ahead of every extension; one that the array holds is the array's. */
    readonly messages: readonly Json[];
    /** Whether the array holds the message at `index` of {@link messages}. */
    holds(index: number): boolean;
    /** What the array holds beside them: each message, and the index of the own one that it stands behind, or -1. */
    readonly others: readonly { readonly behind: number; readonly message: Json }[];
}

/** What stands for each text and each picture of a message that another extension took out. */
export const LEFT_OUT = "[left out by another extension]";

function partsLeftOut(content: unknown): unknown {
    if (!Array.isArray(content)) return LEFT_OUT;
    return content.map((part: Json) =>
        part?.type === "toolCall"
            ? { type: "toolCall", id: part.id, name: part.name, arguments: {} }
            : { type: "text", text: LEFT_OUT },
    );
}

/**
 * `message` with {@link LEFT_OUT} for what it says and shows. Its role, its time, its count of parts, the ids and the
 * names of its calls and what the provider counted stay, so that its place and every call and result still fit. A field
 * that is not named here can hold words, and goes.
 */
export function leftOut(message: Json): Json {
    const { role, timestamp } = message;
    const content = partsLeftOut(message.content);
    switch (role) {
        case "assistant": {
            const { api, provider, model, usage, stopReason } = message;
            return { role, content, api, provider, model, usage, stopReason, timestamp };
        }
        case "toolResult": {
            const { toolCallId, toolName, isError } = message;
            return { role, toolCallId, toolName, content, isError, timestamp };
        }
        case "custom":
            return {
                role,
                customType: message.customType,
                content,
                display: message.display,
                timestamp,
            };
        case "bashExecution": {
            const { excludeFromContext } = message;
            return { role, command: LEFT_OUT, output: LEFT_OUT, excludeFromContext, timestamp };
        }
        case "branchSummary":
        case "compactionSummary":
            return { role, summary: LEFT_OUT, timestamp };
        default:
            return { role, content, timestamp };
    }
}

/** The same message in both arrays. Pi stamps a live custom message before it writes its entry. */
function keyOf(message: Json): string {
    switch (message.role) {
        case "custom":
            return JSON.stringify(["custom", message.customType, message.content]);
        case "branchSummary":
            return JSON.stringify(["branchSummary", message.fromId, message.summary]);
        case "compactionSummary":
            return "compactionSummary";
        default:
            return JSON.stringify([message.role, message.timestamp, message.toolCallId]);
    }
}

function hasContentOf(one: Json, other: Json): boolean {
    return one === other || JSON.stringify(one.content) === JSON.stringify(other.content);
}

/** `undefined` where `array` is what the session holds, but for a failed answer, which Pi drops ahead of its retry. */
export function changedContext(
    array: readonly Json[],
    session: readonly Json[],
): ChangedContext | undefined {
    const messages: Json[] = [];
    const at = new Map<string, number[]>();
    const held = new Set<Json>(array);
    const keys = new Set(array.map(keyOf));
    for (const message of session) {
        const key = keyOf(message);
        if (message.role === "system" || (message.stopReason === "error" && !keys.has(key)))
            continue;
        const places = at.get(key);
        if (places) places.push(messages.length);
        else at.set(key, [messages.length]);
        messages.push(message);
    }
    // From the newest on, so that a copy at the front takes the place of none, and a summary covers no message that is
    // still there: of several places that fit, the latest is it, or the latest with the same content.
    const places: (number | undefined)[] = [];
    let next = messages.length;
    for (let from = array.length - 1; from >= 0; from -= 1) {
        const message = array[from] as Json;
        const free = (at.get(keyOf(message)) ?? []).filter((place) => place < next);
        const alike =
            free.length > 1
                ? free.filter((one) => hasContentOf(messages[one] as Json, message))
                : [];
        const place = alike.at(-1) ?? free.at(-1);
        places[from] = place;
        next = place ?? next;
    }
    const others: { behind: number; message: Json }[] = [];
    let last = -1;
    for (const [from, message] of array.entries()) {
        const place = places[from];
        if (place === undefined) others.push({ behind: last, message });
        else {
            messages[place] = message;
            last = place;
        }
    }
    const holds = (index: number): boolean => held.has(messages[index] as Json);
    if (others.length === 0 && messages.every((_, index) => holds(index))) return undefined;
    return { messages, holds, others };
}

/**
 * The messages of a request with the change made again. `index` is the place of one in {@link ChangedContext.messages},
 * and `undefined` for one that the daemon made. What stood ahead of a message that is still there stands ahead of it.
 */
export function withChange(
    { holds, others }: ChangedContext,
    request: readonly { readonly message: Json; readonly index: number | undefined }[],
): Json[] {
    const sent: Json[] = [];
    let next = 0;
    for (const { message, index } of request) {
        if (index === undefined) {
            sent.push(message);
            continue;
        }
        for (; (others[next]?.behind ?? index) < index; next += 1)
            sent.push((others[next] as { message: Json }).message);
        if (holds(index)) sent.push(message);
    }
    return [...sent, ...others.slice(next).map(({ message }) => message)];
}
