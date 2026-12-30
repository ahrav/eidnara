/**
 * Deletions of sessions that the daemon has not confirmed. OpenCode reports a deletion once, and a
 * daemon that is off, or whose store is refused, does not take it. So a deletion is noted in a small
 * file under Eidnara's data directory ahead of its request, and sent again at the end of later turns,
 * as a session opens, and ahead of a checkpoint that memory capture makes again, of any project, until
 * the daemon has answered that the session is gone. One that the daemon itself refuses is given up: at once where the
 * session is another project's, and else behind thirty days. A note holds the session's id, one root where the daemon can
 * keep it, the time and the store that it is for, and none of the session's text. A session whose directory is not its root
 * has a note for each: an earlier release kept it under the directory. A note is sent to its store alone, since the daemon
 * of another one also answers for a session it never held.
 */

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync, statSync, utimesSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { physicalIdentityPath, readGitEntry } from "../features/context/project-identity";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { writeFileAtomicSync } from "./atomic-file";
import { getDataDir, getEidnaraStorageDir } from "./data-path";
import { isHostCallError } from "./host-client/errors";
import { defaultConnectionFilePath } from "./host-lifecycle/paths";
import { log, sessionLog } from "./logger";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";
import { withTimeout } from "./with-timeout";

const MAX_NOTE_BYTES = 64 * 1024;
/**
 * What the daemon answers where a damaged row of its store stands against the deletion, and answers
 * again each time. Any other failure, as of a daemon that is off or that opens its store, can pass.
 */
const REFUSED = "source_retirement_failed";
/** What the daemon answers where the session is another project's, which the noted directory never deletes. */
const ANOTHER_PROJECTS = "session_unresolved";
/** A deletion that is refused once more behind this age is given up. */
const NOTE_MAX_AGE_MS = 30 * 24 * 60 * 60 * 1_000;
/** How long the end of a turn, or such a checkpoint, waits for the deletions noted earlier. */
const ROUND_MS = 2_000;

interface Deletion {
    sessionId: string;
    projectRoot: string;
    notedAt: number;
    /** The `store` of the client it was asked through. A note of an earlier build has none, and any client sends it. */
    store: string | undefined;
}

/** The one spelling of a root that no link takes part in, or `root` as given where nothing stands there. */
export const physicalSpelling = (root: string) => physicalIdentityPath(root) ?? root;

/**
 * The nearest folder above `root` that can have been the root in its place: a checkout, since a `.git` can have come below
 * it, or a folder that is gone, as a removed worktree is. A folder that stands and has lost its `.git` is not told from
 * any other.
 */
function formerRoot(root: string): string | undefined {
    const at = physicalSpelling(dirname(root));
    if (at === root) return undefined;
    return readGitEntry(at) || !existsSync(at) ? at : formerRoot(at);
}

type DeletingClient = Pick<RustModeModuleClient, "deleteSession" | "closeSession" | "store">;

/** The sessions whose request this process has under way at any root, each by the store and the id that {@link noteNames} joins.
 * Those that send again pass over them. */
const underWay = new Set<string>();
let round: Promise<void> | undefined;

function notesDirectory(): string {
    return join(getEidnaraStorageDir(), "deletions");
}

/** The name for each root of a session in its store, so that a later deletion of it there writes over the file, and the
 * name that an earlier build gave its one note: of the store and the session's id, or of the id alone where it names none. */
function noteNames({ sessionId, store, projectRoot }: Omit<Deletion, "notedAt">): [string, string] {
    const named = (words: string) => `${createHash("sha256").update(words).digest("hex")}.json`;
    const earlier = store === undefined ? sessionId : JSON.stringify([store, sessionId]);
    return [named(JSON.stringify([store, sessionId, projectRoot])), named(earlier)];
}

/** When `path` was last touched, and `undefined` where nothing stands there. A lookup that is refused gives 0, since
 * something may. */
function touchedAt(path: string): number | undefined {
    try {
        return statSync(path, { throwIfNoEntry: false })?.mtimeMs;
    } catch (error) {
        // Below a file nothing stands. Bun throws there where Node gives none.
        return isRecord(error) && error.code === "ENOTDIR" ? undefined : 0;
    }
}

/** The files of the notes, the one untouched for longest first. A directory that cannot be read stands for itself, as a
 * note that cannot be read. */
function noteFiles(): string[] {
    let names: string[];
    try {
        names = readdirSync(notesDirectory());
    } catch {
        return [notesDirectory()];
    }
    return names
        .filter((name) => name.endsWith(".json"))
        .map((name) => join(notesDirectory(), name))
        .map((file) => ({ file, at: touchedAt(file) ?? 0 }))
        .sort((a, b) => a.at - b.at)
        .map(({ file }) => file);
}

/** Removes the file of a note. One that cannot be removed stays, as a note that may wait. */
function removeNote(file: string): void {
    try {
        rmSync(file, { force: true });
    } catch (error) {
        log.warn("the note of a session's deletion cannot be removed:", error);
    }
}

/** The deletion noted in `file`. A file that is gone or cannot be read now gives none, and one that holds no deletion, or
 * another one than its name says, goes. */
function readNote(file: string): Deletion | undefined {
    let text: string;
    try {
        text = readRegularFileSync(file, MAX_NOTE_BYTES);
    } catch {
        return undefined;
    }
    try {
        const note: unknown = JSON.parse(text);
        if (
            isRecord(note) &&
            typeof note.sessionId === "string" &&
            typeof note.projectRoot === "string" &&
            typeof note.notedAt === "number" &&
            (note.store === undefined || typeof note.store === "string")
        ) {
            const { sessionId, projectRoot, notedAt, store } = note;
            if (noteNames({ sessionId, store, projectRoot }).includes(basename(file)))
                return { sessionId, projectRoot, notedAt, store };
        }
    } catch {
        // The line below says so.
    }
    log.warn("a noted deletion of a session is damaged and dropped");
    removeNote(file);
    return undefined;
}

/** The connection file that a store is named by, with each link followed. A daemon removes its file as it stops, and the
 * directory stays, so the links on the way to that tell an absent one. */
function fileOf(store: string | undefined): string | undefined {
    const file = store === "managed-default" ? defaultConnectionFilePath(getDataDir) : store;
    if (!file) return undefined;
    const directory = physicalIdentityPath(dirname(file));
    return physicalIdentityPath(file) ?? (directory && join(directory, basename(file)));
}

/** Two names are one store where they lead to one file. */
function isForStoreOf(client: DeletingClient, { store }: Deletion): boolean {
    if (store === undefined || store === client.store) return true;
    const file = fileOf(store);
    return file !== undefined && file === fileOf(client.store);
}

/** Whether a deletion of a session of the project is noted for the client's store, or for none, and not confirmed. A note
 * that cannot be read now can be of any project and any store. */
export function isDeletionOpen(client: DeletingClient, projectRoot: string): boolean {
    const own = physicalSpelling(projectRoot);
    return noteFiles().some((file) => {
        const note = readNote(file);
        if (!note) return touchedAt(file) !== undefined;
        return isForStoreOf(client, note) && physicalSpelling(note.projectRoot) === own;
    });
}

/** Drops the note of a deletion that is over. A newer one of the same session, root and store stands in the same file, and stays. */
function dropNote(file: string, deletion: Deletion): void {
    if (isDeepStrictEqual(readNote(file), deletion)) removeNote(file);
}

/** Sends a deletion and drops its note once the daemon has answered that the session is gone. */
async function send(client: DeletingClient, file: string, deletion: Deletion): Promise<void> {
    const { sessionId, projectRoot } = deletion;
    const [, session] = noteNames(deletion);
    underWay.add(session);
    try {
        await client.deleteSession?.(sessionId, projectRoot);
        dropNote(file, deletion);
    } finally {
        underWay.delete(session);
        client.closeSession?.(sessionId);
    }
}

/**
 * Deletes a session in the daemon. The note is on disk before this returns its promise, so a process
 * that ends ahead of the daemon's answer leaves it for the next one. The request waits for that of `earlier`, a deletion
 * of the same session at another root: behind an answer the session's routes are closed, those of a second request too.
 */
export async function deleteDaemonSession(
    client: DeletingClient,
    sessionId: string,
    projectRoot: string,
    earlier?: Promise<void>,
): Promise<void> {
    if (!client.deleteSession) return;
    const deletion: Deletion = { sessionId, projectRoot, notedAt: Date.now(), store: client.store };
    const file = join(notesDirectory(), noteNames(deletion)[0]);
    try {
        mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
        writeFileAtomicSync(file, JSON.stringify(deletion));
    } catch (error) {
        sessionLog.warn(sessionId, "its deletion is not noted, so it is sent once:", error);
    }
    if (earlier) await earlier.catch(() => undefined);
    await send(client, file, deletion);
}

/**
 * A failure that keeps its note ends it, since a daemon that is off or whose store is refused fails
 * them all. Behind a note that is given up it goes on: the daemon has just answered.
 * The deletion that failed goes behind the others, so that one that is refused each time holds none
 * of them up.
 */
async function sendNoted(client: DeletingClient): Promise<void> {
    for (const file of noteFiles()) {
        const deletion = readNote(file);
        if (!deletion || !isForStoreOf(client, deletion)) continue;
        if (underWay.has(noteNames(deletion)[1])) continue;
        try {
            await send(client, file, deletion);
        } catch (error) {
            if (isHostCallError(error) && error.code === ANOTHER_PROJECTS) {
                // A process that did not run the session knows only the root that it finds now.
                const former = formerRoot(deletion.projectRoot);
                if (former) {
                    await deleteDaemonSession(client, deletion.sessionId, former).catch(() => {});
                    dropNote(file, deletion);
                    continue;
                }
                sessionLog.warn(deletion.sessionId, "its deletion is given up: another project's");
                dropNote(file, deletion);
                continue;
            }
            sessionLog.warn(deletion.sessionId, "its deletion waits for the daemon:", error);
            const now = new Date();
            const isRefused = isHostCallError(error) && error.code === REFUSED;
            if (isRefused && now.getTime() - deletion.notedAt > NOTE_MAX_AGE_MS) {
                sessionLog.warn(deletion.sessionId, "its deletion is given up behind 30 days");
                dropNote(file, deletion);
                continue;
            }
            if (statSync(file, { throwIfNoEntry: false })) utimesSync(file, now, now);
            return;
        }
    }
}

/**
 * Sends the deletions that were noted for the client's store, or for none, and not confirmed. One round runs at a time,
 * whichever store it is for. It waits for `roundMs` at most. What is still
 * out then goes on by itself, and nothing is sent beside it.
 */
export async function resendDeletions(client: DeletingClient, roundMs = ROUND_MS): Promise<void> {
    if (!client.deleteSession) return;
    round ??= sendNoted(client)
        .catch((error) => log.warn("the noted deletions of sessions are not sent:", error))
        .finally(() => {
            round = undefined;
        });
    await withTimeout(round, roundMs, "the noted deletions are still out").catch(() => {});
}
