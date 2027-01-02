/**
 * Under which project root the user typed each message of a session (#1324). A later process finds another root for the
 * session where a repository was made in its folder since, or taken away around it, and what was typed under the earlier one
 * is that project's.
 *
 * Each message has a note of its own on the disk, named by a digest of the session and one of the message's id. It holds the
 * root and no text. It stands for a week, since a message is offered for 48 hours and the answer to it as long from its own
 * end, and also where the daemon has the message by then: a later process reads the transcript anew, and would offer the
 * message under the root of that time. The notes of a session go once the daemon has deleted it.
 */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import {
    physicalIdentityPath,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import { getEidnaraStorageDir } from "./data-path";
import { sessionLog } from "./logger";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

const NOTE_MAX_AGE_MS = 7 * 24 * 60 * 60 * 1_000;
/** In the place of a root, which no root is. */
export const UNREAD = "";
const MAX_NOTE_BYTES = 64 * 1024;
const LOOK_EVERY_MS = 60 * 60 * 1_000;
/** When this process last looked for notes of that age, by `Date.now()`. */
let lookedAt = 0;
const directory = () => join(getEidnaraStorageDir(), "typed-roots");
const digest = (words: string): string => createHash("sha256").update(words).digest("hex");
const physical = (path: string): string => physicalIdentityPath(path) ?? path;
export const noteName = (sessionId: string, id: string) => [sessionId, id].map(digest).join("-");
const isGone = (error: unknown): boolean => isRecord(error) && error.code === "ENOENT";
const notesOf = (sessionId: string): string[] => {
    const own = digest(sessionId);
    try {
        return readdirSync(directory()).filter((name) => name.startsWith(own));
    } catch (error) {
        if (isGone(error)) return [];
        throw error;
    }
};
/** The root of a note and, where that was a guess, the folder that the guess was of. */
function readNote(name: string): [string, string?] {
    const roots = JSON.parse(readRegularFileSync(join(directory(), name), MAX_NOTE_BYTES));
    const isPath = (root: unknown) => typeof root === "string" && isAbsolute(root);
    if (!Array.isArray(roots) || !roots.length || !roots.every(isPath))
        throw new Error("the note is damaged");
    return [roots[0], roots[1]];
}

/** Whether the daemon alone can have named `root`: it lies below its checkout's, and is in use as a project of its own. */
const isNamedByDaemon = (root: string) => physical(resolveProjectRootDirectory(root)) !== root;
/** Whether `root` is no answer to the guess of the note, but a repository that was made or taken away since. */
function isLater(name: string, root: string): boolean {
    try {
        const [noted, folder] = readNote(name);
        return !!folder && noted !== root && !(folder === root && isNamedByDaemon(root));
    } catch (error) {
        return !isGone(error);
    }
}

/**
 * Notes that the messages of `ids` were typed while the session went by `root`. `folder` is the session's own where no
 * daemon has said yet whether that is in use as a project, and `root` is its checkout's then: a guess, in whose place the
 * daemon's word on it is noted later, without a `folder`. Where a note stands a guess says nothing new.
 */
export function noteTyped(sessionId: string, ids: string[], root: string, folder?: string): void {
    const now = Date.now();
    try {
        mkdirSync(directory(), { recursive: true, mode: 0o700 });
        const roots = [root, ...(folder ? [folder] : [])].map(physical);
        for (const name of ids.map((id) => noteName(sessionId, id)))
            if (folder ? !existsSync(join(directory(), name)) : !isLater(name, physical(root)))
                writeFileSync(join(directory(), name), JSON.stringify(roots));
        if (now - lookedAt < LOOK_EVERY_MS) return;
        lookedAt = now;
        for (const name of readdirSync(directory())) {
            const file = join(directory(), name);
            // Another process can look at the same time.
            const at = statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? now;
            if (now - at > NOTE_MAX_AGE_MS) rmSync(file, { force: true });
        }
    } catch (error) {
        sessionLog.warn(sessionId, "the root of a typed message is not noted:", error);
    }
}

/** For a session that the daemon has deleted. */
export function dropTyped(sessionId: string): void {
    try {
        for (const name of notesOf(sessionId)) rmSync(join(directory(), name), { force: true });
    } catch (error) {
        sessionLog.warn(sessionId, "the notes of typed messages are not removed:", error);
    }
}

/**
 * The messages that were typed in the session under another root than `root`, by {@link noteName}, each with that root, or
 * with {@link UNREAD} where its note cannot be read. It throws where the directory of the notes cannot. A `root` that the
 * daemon has named is its answer to each guess of that folder.
 */
export function typedElsewhere(sessionId: string, root: string): Map<string, string> {
    const own = physical(root);
    const isNamed = isNamedByDaemon(own);
    const at = new Map<string, string>();
    for (const name of notesOf(sessionId)) {
        try {
            const [noted, folder] = readNote(name);
            if (((isNamed && folder) || noted) !== own) at.set(name, noted);
        } catch (error) {
            // A deletion can take a note away meanwhile.
            if (isGone(error)) continue;
            sessionLog.warn(sessionId, "the note of a typed message cannot be read:", error);
            at.set(name, UNREAD);
        }
    }
    return at;
}
