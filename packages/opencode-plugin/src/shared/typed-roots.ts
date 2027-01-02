/**
 * Under which project root the user typed each message of a session (#1324). A later process finds another root for the
 * session where a repository was made in its folder since, or taken away around it, and what was typed under the earlier one
 * is that project's.
 *
 * A note stands on the disk for each session and root. Its name is a digest of the two. With each message it gets a line with
 * the root, as JSON, and one with the message's id, in one write, since two processes can add to it. It holds no text. The
 * notes of a session go once the daemon has deleted it.
 */
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import {
    physicalIdentityPath,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import { getEidnaraStorageDir } from "./data-path";
import { sessionLog } from "./logger";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

/** A note grows by some 100 bytes with each message. */
const MAX_NOTE_BYTES = 8 * 1024 * 1024;
const directory = () => join(getEidnaraStorageDir(), "typed-roots");
const digest = (words: string): string => createHash("sha256").update(words).digest("hex");
const noteOf = (sessionId: string, root: string) =>
    join(directory(), [sessionId, root].map(digest).join("-"));

/** Notes that the messages of `ids` were typed while the session went by `root`. */
export function noteTyped(sessionId: string, root: string, ids: string[]): void {
    if (ids.length === 0) return;
    const at = physicalIdentityPath(root) ?? root;
    try {
        mkdirSync(directory(), { recursive: true, mode: 0o700 });
        const lines = [JSON.stringify(at), ...ids].map((line) => `${line}\n`);
        appendFileSync(noteOf(sessionId, at), lines.join(""));
    } catch (error) {
        sessionLog.warn(sessionId, "the root of a typed message is not noted:", error);
    }
}

/** Has `act` take each note of the session, and says in the log where one cannot be read or removed. */
function eachNote(sessionId: string, act: (file: string) => void): void {
    const attempt = (step: () => void): void => {
        try {
            step();
        } catch (error) {
            // No directory stands where nothing was noted, and a deletion can take a note away meanwhile.
            if (!isRecord(error) || error.code !== "ENOENT")
                sessionLog.warn(sessionId, "a note of typed messages is not read:", error);
        }
    };
    const own = digest(sessionId);
    attempt(() => {
        for (const name of readdirSync(directory()))
            if (name.startsWith(own)) attempt(() => act(join(directory(), name)));
    });
}

/** For a session that the daemon has deleted. */
export const dropTyped = (sessionId: string): void =>
    eachNote(sessionId, (file) => rmSync(file, { force: true }));

/**
 * The messages that were typed in the session under another root than `root`, by their ids, each with that root. A message
 * that is noted under both was typed while no daemon said whether the folder is in use, and `root` is the answer. So is a
 * `root` below its checkout's, which the daemon alone can have named: nothing counts as typed elsewhere there.
 */
export function typedElsewhere(sessionId: string, root: string): Map<string, string> {
    const own = physicalIdentityPath(root) ?? root;
    const at = new Map<string, string>();
    if (physicalIdentityPath(resolveProjectRootDirectory(own)) !== own) return at;
    const here = new Set<string>();
    eachNote(sessionId, (file) => {
        const lines = readRegularFileSync(file, MAX_NOTE_BYTES).split("\n");
        const noted: unknown = JSON.parse(lines[0] ?? "");
        if (typeof noted !== "string" || file !== noteOf(sessionId, noted))
            throw new Error("the note is damaged");
        for (const id of lines.filter((line) => line !== "" && !line.startsWith('"')))
            if (noted === own) here.add(id);
            else at.set(id, noted);
    });
    for (const id of here) at.delete(id);
    return at;
}
