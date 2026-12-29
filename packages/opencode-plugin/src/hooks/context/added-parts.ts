import { types } from "node:util";
import { sha256Hex } from "../../shared/kernel-client";
import { stableStringify } from "../../shared/stable-json";
import { canonicalJsonLength } from "./edit-recipe";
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
    /** The message's place in the array, the message as the other plugin left it, and a copy without what that added. */
    readonly index: number;
    readonly whole: object;
    readonly own: unknown;
    readonly parts: readonly unknown[];
    /** The added parts that stand ahead of all of OpenCode's, and those behind all of them. */
    readonly ahead: readonly unknown[];
    readonly behind: readonly unknown[];
    /** The bytes of the added parts, which go out beside the messages that a pass reads. */
    readonly bytes: number;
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

/** What a part says, without the ids that OpenCode keeps beside its data. */
export function partDigest(part: unknown): string {
    const {
        id: _id,
        sessionID: _session,
        messageID: _message,
        ...data
    } = part as Record<string, unknown>;
    return sha256Hex(stableStringify(data));
}

/**
 * Finds the parts of the user's first message in `target` that another plugin has put there, and changes nothing. Such
 * a plugin copies a part of the message, id and all, and gives the copy a text of its own. `stored` has the digests
 * of the parts whose id is `shared` as OpenCode stored them, and is asked once, ahead of all that is judged by them;
 * `present` has each id in the message. Of the parts with one id the one with its digest is OpenCode's, and the others
 * are not.
 *
 * `undefined` where there are none, and where one of them cannot be told for certain: the user's own words must not
 * pass for a plugin's. That is so where a part has no id that can be read, where not exactly one part has the stored
 * data, or where an added part stands between two of OpenCode's.
 */
export function findAddedParts(
    target: unknown[],
    stored: (
        messageId: string,
        shared: readonly string[],
        present: Pick<ReadonlyMap<string, unknown>, "has">,
    ) => ReadonlyMap<string, string>,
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
    // From here on the message is plain data, and reading it runs no code of the host's.
    if (!new ReferenceableAllowance().admits(whole)) return undefined;

    const added = new Set<number>();
    const shared = [...places].filter(([, same]) => same.length > 1);
    const digests = stored(
        message,
        shared.map(([id]) => id),
        places,
    );
    for (const [id, same] of shared) {
        const digest = digests.get(id);
        if (digest === undefined) return undefined;
        const own = same.filter((at) => partDigest(parts[at]) === digest);
        if (own.length !== 1) return undefined;
        for (const at of same) if (at !== own[0]) added.add(at);
    }
    const kept = [...parts.keys()].filter((at) => !added.has(at));
    const [first, last] = [kept[0] as number, kept.at(-1) as number];
    if (last - first >= kept.length) return undefined;
    const [ahead, behind] = [parts.slice(0, first), parts.slice(last + 1)];
    return {
        index,
        whole: whole as object,
        own: withParts(
            whole as object,
            kept.map((at) => parts[at]),
        ),
        parts,
        ahead,
        behind,
        bytes: bytesOf([...ahead, ...behind]),
    };
}

const bytesOf = (parts: readonly unknown[]): number =>
    parts.reduce((bytes: number, part) => bytes + canonicalJsonLength(part) + 1, 0);

/** Whether the added parts still have the size that the pass was judged by. No code of the host's runs for it. */
export function hasItsBytes({ ahead, behind, bytes }: AddedParts): boolean {
    const parts = [...ahead, ...behind];
    return new ReferenceableAllowance().admits(...parts) && bytesOf(parts) === bytes;
}

/** Whether the message still is what `findAddedParts` saw. A change inside a part or `info` shows in the copy as well. */
function isAsFound({ whole, own, parts }: AddedParts): boolean {
    const now = partsOf(whole);
    const keys = Reflect.ownKeys(whole);
    return (
        now?.length === parts.length &&
        now.every((part, at) => part === parts[at]) &&
        keys.length === Reflect.ownKeys(own as object).length &&
        keys.every(
            (key) =>
                key === "parts" ||
                Object.is(readOwnDataProperty(whole, key), readOwnDataProperty(own, key)),
        )
    );
}

/**
 * The slots of OpenCode's array from `start` to `end` as a pass reads them: the first prompt is the copy without what
 * was added, and the array itself is left alone. Where the host has changed that message since, it is there as it
 * stands, so the pass finds its source changed and gives nothing.
 */
export function slotsWithout(
    added: AddedParts | undefined,
    target: readonly unknown[],
    start: number,
    end: number,
): unknown[] | undefined {
    const slots = copyWindow(target, start, end);
    const at = (added?.index ?? -1) - start;
    if (added && slots && at >= 0 && slots[at] === added.whole && isAsFound(added))
        slots[at] = added.own;
    return slots;
}

/**
 * Puts the parts of `added` into `sent`, which is about to go out, where they would stand without Eidnara. Those ahead
 * of the prompt go to the front of the user's first message, which is the one that Eidnara puts ahead where there is
 * one. Those behind it stay behind the prompt, or behind that message where a summary stands for the prompt.
 */
export function handOn(sent: unknown[], { whole, own, ahead, behind }: AddedParts): void {
    // The host has changed the message behind the window, and it goes out as it stands.
    if (sent.includes(whole)) return;
    const first = firstOfUser(sent);
    if (sent[first] === own) {
        sent[first] = whole;
        return;
    }
    const id = messageId(own);
    const home = sent.findIndex((message) => messageId(message) === id);
    const add = (at: number, front: readonly unknown[], back: readonly unknown[]): void => {
        const message = sent[at];
        const parts = partsOf(message);
        if (parts && front.length + back.length > 0)
            sent[at] = withParts(message as object, [...front, ...parts, ...back]);
    };
    if (home < 0) add(first, ahead, behind);
    else {
        add(home, [], behind);
        add(first, ahead, []);
    }
}
