import { closeSync, constants, fstatSync, lstatSync, openSync, readSync, statSync } from "node:fs";
import { dirname } from "node:path";

import { parseConfigJsonc, parseJsoncTree } from "../shared/jsonc-parser";
import { isRecord } from "../shared/record-type-guard";
import { screenUserTier } from "./fold-authority";
import { REMOVED_CONFIG_KEYS } from "./schema/eidnara";
import { buildSchema } from "./schema/json-schema";

/**
 * This plugin's own reading of the user-only `memory.pasted_text.enabled`, which each request
 * that queues capture sources sends (`pasted_text_reading`): `"on"` for a clean read that
 * leaves the key on, `"opted_out"` for a clean read of the key `false` in its own place, and
 * `"off"` for any doubt. The daemon stores a pasted block only when its own read and this one
 * are both on, so this reading can only restrict; the daemon reads `"opted_out"` as off.
 */
export type PastedTextReading = "on" | "opted_out" | "off";

/** The largest user document either reader takes; a larger one reads off. */
const MAX_USER_DOCUMENT_BYTES = 1024 * 1024;

/**
 * The daemon settings the plugins' schema does not name, as JSON pointers. A member on the way
 * to one of them is named by a setting, as the daemon's reader takes it; any other member that
 * the schema does not name reads off. A daemon test
 * (`the_plugins_reading_names_every_daemon_setting_the_schema_does_not`) pins this list to the
 * daemon's own.
 */
export const DAEMON_ONLY_SETTINGS: readonly string[] = [
    "/memory/budget_tokens",
    "/memory/user_profile_budget_tokens",
    "/memory_classifier/inject_docs",
    "/memory_classifier/tasks/review-user-memories/schedule",
    "/prompt_surface/guidance_override_text",
    "/user_memories/enabled",
];

/**
 * Reads the key in this process's own view of the file system, with the rules of the daemon's
 * reader, at the places this plugin's user document is read at (`userConfigPlaces`): the
 * folded base, and the base as written when it differs, read in the daemon's order (the folded
 * place, the written place, then the folded place again) so that a clean false at either place
 * is seen. A reading that is not on returns at once, and on needs every place on. With no base
 * there is no user document and the key takes its default. A selected variable that holds
 * U+FFFD, which Node and Bun put in place of bytes that are no UTF-8, may name another directory
 * than the user's and reads off.
 */
export function readPastedTextReading(places: {
    folded: string | undefined;
    written: string | undefined;
    variable: string | undefined;
}): PastedTextReading {
    const { folded, written, variable } = places;
    if (variable?.includes("\uFFFD")) return "off";
    if (folded === undefined) return "on";
    const first = readingUnder(folded);
    if (first !== "on" || written === undefined || written === folded) return first;
    const second = readingUnder(written);
    if (second !== "on") return second;
    return readingUnder(folded);
}

/**
 * The reading of the user document under `base`: `eidnara.jsonc`, and `eidnara.json` only when
 * the first name is not found, whose answer stands only while `eidnara.jsonc` is still cleanly
 * absent after it. `beforeRecheck` runs between the read of `eidnara.json` and that last look,
 * for a test that changes the directories there.
 */
export function readingUnder(
    base: string,
    beforeRecheck: () => void = () => {},
): PastedTextReading {
    const jsonc = `${base}.jsonc`;
    const first = readingAt(jsonc);
    if (first !== undefined) return first;
    const second = readingAt(`${base}.json`) ?? "on";
    beforeRecheck();
    // An `eidnara.json` renamed to `eidnara.jsonc` between the two lookups was missed by both,
    // and a not-found through a directory that cannot be reached is no clean absence.
    try {
        lstatSync(jsonc);
        return "off";
    } catch (error) {
        return errorCode(error) === "ENOENT" && !unreachableAncestor(jsonc) ? second : "off";
    }
}

/**
 * The reading of the document at `path`: `undefined` when its open reports that it is not
 * found under a directory that can be reached, and `"off"` for a name that cannot be opened or
 * read or closed, a link at the name, a file that is no regular file or is over the bound, a
 * read whose length differs from the size the open found, and a file whose stamp after the
 * read differs from the stamp before it. `read` reads the opened file, `readSync` but for a
 * test that makes a read return other bytes than the file holds.
 */
export function readingAt(
    path: string,
    read: ReadAt = readAtOffset,
): PastedTextReading | undefined {
    const { O_RDONLY, O_NONBLOCK, O_NOFOLLOW } = constants;
    let fd: number;
    try {
        fd = openSync(path, O_RDONLY | (O_NONBLOCK ?? 0) | (O_NOFOLLOW ?? 0));
    } catch (error) {
        if (errorCode(error) !== "ENOENT") return "off";
        return unreachableAncestor(path) ? "off" : undefined;
    }
    let reading: PastedTextReading;
    try {
        reading = readingOpened(fd, path, read);
    } catch {
        reading = "off";
    }
    try {
        closeSync(fd);
    } catch {
        return "off";
    }
    return reading;
}

/** One read of an opened file into `buffer` at `offset`, from the file's byte `position`. */
type ReadAt = (
    fd: number,
    buffer: Buffer,
    offset: number,
    length: number,
    position: number,
) => number;

function readAtOffset(
    fd: number,
    buffer: Buffer,
    offset: number,
    length: number,
    position: number,
): number {
    return readSync(fd, buffer, offset, length, position);
}

function readingOpened(fd: number, path: string, read: ReadAt): PastedTextReading {
    const before = fstatSync(fd, { bigint: true });
    if (!before.isFile() || before.size > BigInt(MAX_USER_DOCUMENT_BYTES)) return "off";
    // One byte past the size the open found, so a file longer than that is seen.
    const buffer = Buffer.alloc(Number(before.size) + 1);
    let length = 0;
    while (length < buffer.length) {
        const count = read(fd, buffer, length, buffer.length - length, length);
        if (count === 0) break;
        length += count;
    }
    if (length > MAX_USER_DOCUMENT_BYTES || BigInt(length) !== before.size) return "off";
    const after = lstatSync(path, { bigint: true });
    const stamp = (s: typeof before) => [s.dev, s.ino, s.size, s.mtimeNs, s.ctimeNs].join(":");
    if (stamp(before) !== stamp(after)) return "off";
    let text: string;
    try {
        text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(
            buffer.subarray(0, length),
        );
    } catch {
        return "off";
    }
    return pastedTextReadingOf(text);
}

/**
 * Whether a directory on the way to `path` cannot be reached: a link whose target is not there,
 * or an entry whose status call fails for another reason than that it is not found.
 */
function unreachableAncestor(path: string): boolean {
    for (let dir = dirname(path); ; dir = dirname(dir)) {
        try {
            if (lstatSync(dir).isSymbolicLink()) {
                try {
                    statSync(dir);
                } catch {
                    return true;
                }
            }
        } catch (error) {
            if (errorCode(error) !== "ENOENT") return true;
        }
        if (dirname(dir) === dir) return false;
    }
}

function errorCode(error: unknown): string | undefined {
    return (error as NodeJS.ErrnoException | undefined)?.code;
}

/**
 * The reading of a user document's text, as the daemon's reader takes the same text: off for a
 * document that is no JSONC, holds a member twice in one object, or that the user tier's
 * authority checks reject; for a key written as an `{env:}` or `{file:}` reference, holding
 * U+E000, or naming the key at any place but `memory.pasted_text`; for a member that neither the
 * plugins' schema nor a daemon setting names where the members are fixed; for `memory` or
 * `memory.pasted_text` as anything but an object, a member of `memory.pasted_text` other than
 * `enabled`, and the key with a value that is no boolean. `enabled` at the top of the document,
 * `memory.enabled`, `memory.auto_capture` or `memory.auto_promote` with any value but `true`
 * withdraws the consent, but beside the key's own `false` the reading is still the user's
 * opt-out.
 */
export function pastedTextReadingOf(text: string): PastedTextReading {
    let written: unknown;
    let rejected = false;
    try {
        if (holdsADuplicateMember(parseJsoncTree(text))) return "off";
        written = parseConfigJsonc(text, {
            onRejectedKey: () => {
                rejected = true;
            },
        });
    } catch {
        return "off";
    }
    if (rejected || !isRecord(written)) return "off";
    if (screenUserTier(text).rejections.length > 0) return "off";
    if (holdsAMisplacedKey(written, [])) return "off";
    if (holdsAnUnknownMember(written, pluginConfigSchema(), [])) return "off";
    // The plugin's own switch at the top of the document withdraws the consent too.
    const off = "enabled" in written && written.enabled !== true;
    const memory = written.memory;
    if (memory === undefined) return off ? "off" : "on";
    if (!isRecord(memory)) return "off";
    const withdrawn =
        off ||
        ["enabled", "auto_capture", "auto_promote"].some(
            (name) => name in memory && memory[name] !== true,
        );
    const entry = memory.pasted_text;
    if (entry === undefined) return withdrawn ? "off" : "on";
    if (!isRecord(entry)) return "off";
    if (Object.keys(entry).some((name) => name !== "enabled")) return "off";
    const enabled = entry.enabled;
    if (enabled === false) return "opted_out";
    if (enabled !== undefined && typeof enabled !== "boolean") return "off";
    return withdrawn ? "off" : "on";
}

type JsoncNode = ReturnType<typeof parseJsoncTree>;

function holdsADuplicateMember(node: JsoncNode): boolean {
    const children = node.children ?? [];
    if (node.type === "object") {
        const names = new Set<string>();
        for (const property of children) {
            const name = property.children?.[0]?.value;
            if (typeof name !== "string") continue;
            if (names.has(name)) return true;
            names.add(name);
        }
    }
    return children.some(holdsADuplicateMember);
}

/**
 * The member names serde_json reads as its own markers: the daemon refuses a document that holds
 * one as a member name, at any depth, since its parse would read another value there.
 */
const SERDE_TOKENS: readonly string[] = [
    "$serde_json::private::RawValue",
    "$serde_json::private::Number",
];

/**
 * Whether `value`, at `path`, holds a key the daemon's reader takes as a misplaced opt-out or
 * cannot read: one written as an `{env:}` or `{file:}` reference, one holding U+E000, one of
 * serde_json's markers ({@link SERDE_TOKENS}), or one a
 * part of whose name, split at each `/` and `.`, is `pastedtext` when put in lower case with
 * `-` and `_` left out, at any place but `memory.pasted_text` itself.
 */
function holdsAMisplacedKey(value: unknown, path: readonly string[]): boolean {
    if (Array.isArray(value)) return value.some((item) => holdsAMisplacedKey(item, path));
    if (!isRecord(value)) return false;
    return Object.entries(value).some(([name, member]) => {
        const namesTheKey = name
            .split(/[/.]/)
            .some((part) => part.replace(/[-_]/g, "").toLowerCase() === "pastedtext");
        const atTheKey = path.length === 1 && path[0] === "memory" && name === "pasted_text";
        if (
            name.includes("{env:") ||
            name.includes("{file:") ||
            name.includes("\uE000") ||
            SERDE_TOKENS.includes(name) ||
            (namesTheKey && !atTheKey)
        ) {
            return true;
        }
        return holdsAMisplacedKey(member, [...path, name]);
    });
}

type SchemaNode = Record<string, unknown>;

let pluginSchema: SchemaNode | undefined;

/** The plugins' schema as JSON Schema, the value the daemon embeds as its schema asset. */
function pluginConfigSchema(): SchemaNode {
    pluginSchema ??= buildSchema();
    return pluginSchema;
}

/**
 * Whether `value`, a part of a user document at `path`, holds a member that nothing names at a
 * place where the members are fixed, as the daemon's `holds_an_unknown_member` reads it over
 * the same schema: an object of the plugins' schema (`schema`) that admits no other member, or a
 * block only a daemon setting names (`schema` is `undefined`), where a member is known when the
 * schema names it, a daemon setting runs through it ({@link DAEMON_ONLY_SETTINGS}), or, at the
 * top, the plugins drop it (`REMOVED_CONFIG_KEYS`). A map of names the user chooses admits every
 * name, and each entry is checked against the schema the map gives it. The members of a
 * free-form object are not looked at. A value that hides the members it stands in for is a
 * doubt: a value that is no object where the schema reads only an object or on the way to a
 * daemon setting, an object where the schema reads no object, and an array where it reads no
 * array. A step into a map entry or an array item is `*`, so no setting runs through it.
 */
function holdsAnUnknownMember(
    value: unknown,
    schema: SchemaNode | undefined,
    path: readonly string[],
): boolean {
    // A value that is no object where the schema reads only an object, or on the way to a daemon
    // setting, hides the members it stands in for.
    if (!isRecord(value)) {
        const requiresAnObject =
            schema === undefined
                ? leadsToADaemonSetting(path)
                : schema.anyOf === undefined && schema.type === "object";
        if (requiresAnObject) return true;
    }
    if (Array.isArray(value)) {
        if (schema === undefined) return !isADaemonSetting(path);
        const array = arraySchema(schema);
        if (array === undefined) return true;
        const item = array.items;
        if (!isSchemaNode(item)) return false;
        return value.some((member) => holdsAnUnknownMember(member, item, [...path, "*"]));
    }
    if (!isRecord(value)) return false;
    const entries = Object.entries(value);
    if (schema === undefined) {
        return entries.some(
            ([name, member]) =>
                !namesADaemonSetting([...path, name]) ||
                holdsAnUnknownMember(member, undefined, [...path, name]),
        );
    }
    const object = objectSchema(schema);
    if (object === undefined) return true;
    switch (object.kind) {
        case "fixed":
            return entries.some(([name, member]) => {
                const named = object.properties[name];
                const nested = isSchemaNode(named) ? named : undefined;
                const within = [...path, name];
                const removed = path.length === 0 && Object.hasOwn(REMOVED_CONFIG_KEYS, name);
                const known = nested !== undefined || namesADaemonSetting(within) || removed;
                return !known || (!removed && holdsAnUnknownMember(member, nested, within));
            });
        case "map":
            return entries.some(([name, member]) => {
                const named = object.properties?.[name];
                return isSchemaNode(named)
                    ? holdsAnUnknownMember(member, named, [...path, name])
                    : holdsAnUnknownMember(member, object.entry, [...path, "*"]);
            });
        case "free":
            return false;
    }
}

type ObjectReading =
    | { kind: "fixed"; properties: Record<string, unknown> }
    | { kind: "map"; properties: Record<string, unknown> | undefined; entry: SchemaNode }
    | { kind: "free" };

/** How `schema` reads an object, `undefined` when it reads none; of an `anyOf`, the first that does. */
function objectSchema(schema: SchemaNode): ObjectReading | undefined {
    if (Array.isArray(schema.anyOf)) {
        for (const alternative of schema.anyOf) {
            const reading = isSchemaNode(alternative) ? objectSchema(alternative) : undefined;
            if (reading !== undefined) return reading;
        }
        return undefined;
    }
    const properties = isSchemaNode(schema.properties) ? schema.properties : undefined;
    if (schema.type !== "object" && properties === undefined) return undefined;
    const extra = schema.additionalProperties;
    if (extra === false) return { kind: "fixed", properties: properties ?? {} };
    if (isSchemaNode(extra)) return { kind: "map", properties, entry: extra };
    return { kind: "free" };
}

/** The alternative of `schema` that reads an array, `undefined` when it reads none. */
function arraySchema(schema: SchemaNode): SchemaNode | undefined {
    if (Array.isArray(schema.anyOf)) {
        for (const alternative of schema.anyOf) {
            const reading = isSchemaNode(alternative) ? arraySchema(alternative) : undefined;
            if (reading !== undefined) return reading;
        }
        return undefined;
    }
    return schema.type === "array" || "items" in schema ? schema : undefined;
}

function isSchemaNode(value: unknown): value is SchemaNode {
    return isRecord(value) && !Array.isArray(value);
}

/** Whether a daemon setting the schema does not name runs through the member at `path`. */
function namesADaemonSetting(path: readonly string[]): boolean {
    return DAEMON_ONLY_SETTINGS.some((pointer) => {
        const parts = pointer.slice(1).split("/");
        return path.every((step, index) => parts[index] === step);
    });
}

/** Whether a daemon setting the schema does not name runs past `path`, so a block stands there. */
function leadsToADaemonSetting(path: readonly string[]): boolean {
    return DAEMON_ONLY_SETTINGS.some((pointer) => {
        const parts = pointer.slice(1).split("/");
        return parts.length > path.length && path.every((step, index) => parts[index] === step);
    });
}

/** Whether the member at `path` is a daemon setting the schema does not name, not a block above one. */
function isADaemonSetting(path: readonly string[]): boolean {
    return DAEMON_ONLY_SETTINGS.some((pointer) => pointer === `/${path.join("/")}`);
}
