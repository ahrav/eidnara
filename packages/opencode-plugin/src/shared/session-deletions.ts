/**
 * Deletions of sessions that the daemon has not confirmed. OpenCode reports a deletion once, and a
 * daemon that is off, or whose store is refused, does not take it. So a deletion is noted in a small
 * file under Eidnara's data directory ahead of its request, and sent again at the end of later turns,
 * as a session opens, and ahead of a checkpoint that memory capture makes again, of any project, until
 * the daemon has answered that the session is gone. One that the daemon itself refuses is given up: at once where the
 * session is another project's, and else behind thirty days. A note holds the session's id, its
 * project's directory, the time and the store that it is for, and none of the session's text. It is
 * sent to that store alone, since the daemon of another one also answers for a session it never held.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, rmSync, statSync, utimesSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { physicalIdentityPath } from "../features/context/project-identity";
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
/** How long the end of a turn, or such a checkpoint, waits for the deletions noted earlier, and the end of an instance
 * for its own that are under way. */
const ROUND_MS = 2_000;

interface Deletion {
    sessionId: string;
    projectRoot: string;
    notedAt: number;
    /** The `store` of the client it was asked through. A note of an earlier build has none, and any client sends it. */
    store: string | undefined;
}

type DeletingClient = Pick<RustModeModuleClient, "deleteSession" | "closeSession" | "store">;

/** The requests that this process has under way: the file of each one's note, its client, and a promise that settles
 * behind it, whether it failed or not. Those that send again pass over the files. */
const underWay = new Set<{ file: string; client: DeletingClient; settled: Promise<void> }>();
let round: Promise<void> | undefined;

function notesDirectory(): string {
    return join(getEidnaraStorageDir(), "deletions");
}

/** One name for each session in its store, so that a later deletion of it there writes over the file. An earlier build,
 * whose notes name no store, made it of the session's id alone. */
function noteName({ sessionId, store }: Pick<Deletion, "sessionId" | "store">): string {
    const named = store === undefined ? sessionId : JSON.stringify([store, sessionId]);
    return `${createHash("sha256").update(named).digest("hex")}.json`;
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
            if (basename(file) === noteName({ sessionId, store }))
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
    const physical = (root: string) => physicalIdentityPath(root) ?? root;
    const own = physical(projectRoot);
    return noteFiles().some((file) => {
        const note = readNote(file);
        if (!note) return touchedAt(file) !== undefined;
        return isForStoreOf(client, note) && physical(note.projectRoot) === own;
    });
}

/** Drops the note of a deletion that is over. A newer one of the same session and store stands in the same file, and stays. */
function dropNote(file: string, deletion: Deletion): void {
    if (isDeepStrictEqual(readNote(file), deletion)) removeNote(file);
}

/** Sends a deletion and drops its note once the daemon has answered that the session is gone. */
async function send(client: DeletingClient, file: string, deletion: Deletion): Promise<void> {
    const { sessionId, projectRoot } = deletion;
    const { promise: settled, resolve: settle } = Promise.withResolvers<void>();
    const request = { file, client, settled };
    underWay.add(request);
    try {
        await client.deleteSession?.(sessionId, projectRoot);
        dropNote(file, deletion);
    } finally {
        underWay.delete(request);
        settle();
        client.closeSession?.(sessionId);
    }
}

/**
 * Deletes a session in the daemon. The note is on disk before this returns its promise, so a process
 * that ends ahead of the daemon's answer leaves it for the next one.
 */
export async function deleteDaemonSession(
    client: DeletingClient,
    sessionId: string,
    projectRoot: string,
): Promise<void> {
    if (!client.deleteSession) return;
    const deletion: Deletion = { sessionId, projectRoot, notedAt: Date.now(), store: client.store };
    const file = join(notesDirectory(), noteName(deletion));
    try {
        mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
        writeFileAtomicSync(file, JSON.stringify(deletion));
    } catch (error) {
        sessionLog.warn(sessionId, "its deletion is not noted, so it is sent once:", error);
    }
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
        if ([...underWay].some((request) => request.file === file)) continue;
        try {
            await send(client, file, deletion);
        } catch (error) {
            if (isHostCallError(error) && error.code === ANOTHER_PROJECTS) {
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

/**
 * Waits for the deletions that `client` has under way, for `forMs` at most, and says whether this process has none under
 * way then, of any client: one that failed is over, too. It sends nothing. One that the daemon has not answered keeps
 * its note, where that could be written.
 */
export async function settleDeletions(client: DeletingClient, forMs = ROUND_MS): Promise<boolean> {
    const own = [...underWay].filter((request) => request.client === client);
    const settled = Promise.all(own.map((request) => request.settled));
    await withTimeout(settled, forMs, "the deletions are still out").catch(() => {});
    return underWay.size === 0;
}
