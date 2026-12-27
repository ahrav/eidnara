import { isDeepStrictEqual, types } from "node:util";

import {
    copyWindow,
    messageId,
    ReferenceableAllowance,
    readOwnDataProperty,
} from "./transform-capture";
import { publicationRejection } from "./transform-publication";

/**
 * What another plugin of OpenCode's has put into the user's first message. OpenCode hands the messages to each plugin
 * in turn ahead of every request, and some write their instructions into the first prompt there. OpenCode has not
 * stored them, so they are no words of the user's, and no summary of that prompt can stand for them.
 */
export interface AddedParts {
    /** The message's place in the array, as the other plugin left it, and without what that added. */
    readonly index: number;
    readonly whole: unknown;
    readonly own: unknown;
    /** The added parts that stand ahead of all of OpenCode's, and those behind all of them. */
    readonly ahead: readonly unknown[];
    readonly behind: readonly unknown[];
}

const infoOf = (message: unknown, key: string): unknown =>
    readOwnDataProperty(readOwnDataProperty(message, "info"), key);

/** A copy of `message` with other parts. Nothing of the host's is changed, and none of its accessors runs. */
function withParts(message: object, parts: readonly unknown[]): unknown {
    return Object.create(Object.getPrototypeOf(message), {
        ...Object.getOwnPropertyDescriptors(message),
        parts: { value: [...parts], writable: true, enumerable: true, configurable: true },
    });
}

const put = (target: unknown[], index: number, value: unknown): void => {
    Object.defineProperty(target, index, {
        value,
        writable: true,
        enumerable: true,
        configurable: true,
    });
};

function firstOfUser(target: readonly unknown[]): number {
    for (let index = 0; index < target.length; index += 1)
        if (infoOf(readOwnDataProperty(target, index), "role") === "user") return index;
    return -1;
}

/** The parts of a message in an array of our own, `undefined` where one could be read by the host's code alone. */
function partsOf(message: unknown): unknown[] | undefined {
    const parts = readOwnDataProperty(message, "parts");
    if (!Array.isArray(parts) || types.isProxy(parts)) return undefined;
    return copyWindow(parts, 0, parts.length);
}

/** A part without the ids that OpenCode keeps beside its data. */
function dataOf(part: unknown): Record<string, unknown> {
    const {
        id: _id,
        sessionID: _session,
        messageID: _message,
        ...data
    } = part as Record<string, unknown>;
    return data;
}

/**
 * Finds the parts of the user's first message in `target` that another plugin has put there, and changes nothing. Such
 * a plugin copies a part of the message, id and all, and gives the copy a text of its own. `stored` has the data of a
 * part as OpenCode stored it. Of the parts with one id the one with that data is OpenCode's, and the others are not.
 *
 * `undefined` where there are none, and where one of them cannot be told for certain: the user's own words must not
 * pass for a plugin's. That is so where a part has no id that can be read, where not exactly one part has the stored
 * data, or where an added part stands between two of OpenCode's.
 */
export function findAddedParts(
    target: unknown[],
    stored: (messageId: string, partId: string) => unknown,
): AddedParts | undefined {
    if (publicationRejection(target, 0) !== null) return undefined;
    const index = firstOfUser(target);
    const whole = index < 0 ? undefined : readOwnDataProperty(target, index);
    const message = messageId(whole);
    const parts = partsOf(whole);
    if (message === undefined || !parts || parts.length < 2) return undefined;
    const places = new Map<string, number[]>();
    for (const [at, part] of parts.entries()) {
        const id = readOwnDataProperty(part, "id");
        if (typeof id !== "string") return undefined;
        places.set(id, [...(places.get(id) ?? []), at]);
    }
    if (places.size === parts.length) return undefined;
    if (publicationRejection(target, index + 1) !== null) return undefined;
    // From here on the message is plain data, and reading it runs no code of the host's.
    if (!new ReferenceableAllowance().admits(whole)) return undefined;

    const added = new Set<number>();
    for (const [id, same] of places) {
        if (same.length === 1) continue;
        const data = stored(message, id);
        if (data === null || typeof data !== "object") return undefined;
        const own = same.filter((at) => isDeepStrictEqual(dataOf(parts[at]), dataOf(data)));
        if (own.length !== 1) return undefined;
        for (const at of same) if (at !== own[0]) added.add(at);
    }
    const kept = [...parts.keys()].filter((at) => !added.has(at));
    const [first, last] = [kept[0] as number, kept.at(-1) as number];
    if (last - first >= kept.length) return undefined;
    return {
        index,
        whole,
        own: withParts(
            whole as object,
            kept.map((at) => parts[at]),
        ),
        ahead: parts.slice(0, first),
        behind: parts.slice(last + 1),
    };
}

/** Takes the parts that `findAddedParts` has just found in `target` out of it, for the time of a pass. */
export function takeOut(target: unknown[], { index, own }: AddedParts): void {
    put(target, index, own);
}

/**
 * Puts the parts of `added` into what goes out, where they would stand without Eidnara. Those ahead of the prompt go to
 * the front of the user's first message, which is the one that Eidnara puts ahead where there is one. Those behind it
 * stay behind the prompt, and join the others where a summary stands for that.
 */
export function handOn(target: unknown[], { whole, own, ahead, behind }: AddedParts): void {
    const first = firstOfUser(target);
    if (readOwnDataProperty(target, first) === own) {
        put(target, first, whole);
        return;
    }
    const id = messageId(own);
    let home = target.length - 1;
    while (home >= 0 && messageId(readOwnDataProperty(target, home)) !== id) home -= 1;
    if (publicationRejection(target, Math.max(first, home) + 1) !== null) return;
    const add = (at: number, front: readonly unknown[], back: readonly unknown[]): void => {
        const message = readOwnDataProperty(target, at);
        const parts = partsOf(message);
        if (parts && front.length + back.length > 0)
            put(target, at, withParts(message as object, [...front, ...parts, ...back]));
    };
    if (home < 0) add(first, [...ahead, ...behind], []);
    else {
        add(home, [], behind);
        add(first, ahead, []);
    }
}
