/**
 * Deletions of sessions that the daemon has not confirmed. OpenCode reports a deletion once, and a
 * daemon that is off, or whose store is refused, does not take it. So a deletion is noted in a small
 * file under Eidnara's data directory ahead of its request, and sent again at the end of later turns,
 * as a session opens, and ahead of a checkpoint that memory capture makes again, of any project, until
 * the daemon has answered that the session is gone. One that the daemon itself refuses is given up: at once where the
 * session is another project's, and else behind thirty days. A note holds the session's id and its
 * project's directory, and none of its text.
 */

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync, statSync, utimesSync } from "node:fs";
import { join } from "node:path";
import {
    physicalIdentityPath,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { writeFileAtomicSync } from "./atomic-file";
import { getEidnaraStorageDir } from "./data-path";
import { isHostCallError } from "./host-client/errors";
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
    /** The session's directory, which can lie below the root that its routes name. */
    projectRoot: string;
    notedAt: number;
}

type DeletingClient = Pick<RustModeModuleClient, "deleteSession" | "closeSession">;

/** The sessions whose request this process has under way. Those that send again pass over them. */
const underWay = new Set<string>();
let round: Promise<void> | undefined;

function notesDirectory(): string {
    return join(getEidnaraStorageDir(), "deletions");
}

/** The files of the notes, the one untouched for longest first. A directory that cannot be read stands for itself, as a
 * note that cannot be read. */
function noteFiles(): string[] {
    let names: string[];
    try {
        names = readdirSync(notesDirectory());
    } catch {
        return existsSync(notesDirectory()) ? [notesDirectory()] : [];
    }
    return names
        .filter((name) => name.endsWith(".json"))
        .map((name) => join(notesDirectory(), name))
        .map((file) => ({ file, at: statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? 0 }))
        .sort((a, b) => a.at - b.at)
        .map(({ file }) => file);
}

/** The deletion noted in `file`. A file that is gone or cannot be read now gives none, and one that holds no deletion goes. */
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
            typeof note.notedAt === "number"
        ) {
            const { sessionId, projectRoot, notedAt } = note;
            return { sessionId, projectRoot, notedAt };
        }
    } catch {
        // The line below says so.
    }
    log.warn("a noted deletion of a session is damaged and dropped");
    rmSync(file, { force: true });
    return undefined;
}

/** Whether a deletion of a session of the project is noted and not confirmed. A note that cannot be read now can be of
 * any project. */
export function isDeletionOpen(projectRoot: string): boolean {
    const own = resolveProjectRootDirectory(projectRoot);
    return noteFiles().some((file) => {
        const note = readNote(file);
        return note ? resolveProjectRootDirectory(note.projectRoot) === own : existsSync(file);
    });
}

/**
 * Deletes the session at the checkout's root and, where its directory lies below that, also there: an earlier release kept
 * a session of such a folder under the folder's key, and the daemon deletes no other project's session. So one of the two
 * can refuse it, and only a refusal by both is one.
 */
async function deleteAtEachRoot(client: DeletingClient, deletion: Deletion): Promise<void> {
    const { sessionId, projectRoot: directory } = deletion;
    const own = physicalIdentityPath(directory) ?? directory;
    const roots = new Set([resolveProjectRootDirectory(directory), own]);
    let refusals = 0;
    for (const root of roots) {
        try {
            await client.deleteSession?.(sessionId, root);
        } catch (error) {
            refusals += 1;
            if (!isAnotherProjects(error) || refusals === roots.size) throw error;
        }
    }
}

const isAnotherProjects = (error: unknown): boolean =>
    isHostCallError(error) && error.code === ANOTHER_PROJECTS;

/** Sends a deletion and drops its note once the daemon has answered that the session is gone. */
async function send(client: DeletingClient, file: string, deletion: Deletion): Promise<void> {
    const { sessionId } = deletion;
    underWay.add(sessionId);
    try {
        await deleteAtEachRoot(client, deletion);
        rmSync(file, { force: true });
    } finally {
        underWay.delete(sessionId);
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
    const name = createHash("sha256").update(sessionId).digest("hex");
    const file = join(notesDirectory(), `${name}.json`);
    const deletion: Deletion = { sessionId, projectRoot, notedAt: Date.now() };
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
        if (!deletion || underWay.has(deletion.sessionId)) continue;
        try {
            await send(client, file, deletion);
        } catch (error) {
            if (isAnotherProjects(error)) {
                sessionLog.warn(deletion.sessionId, "its deletion is given up: another project's");
                rmSync(file, { force: true });
                continue;
            }
            sessionLog.warn(deletion.sessionId, "its deletion waits for the daemon:", error);
            const now = new Date();
            const isRefused = isHostCallError(error) && error.code === REFUSED;
            if (isRefused && now.getTime() - deletion.notedAt > NOTE_MAX_AGE_MS) {
                sessionLog.warn(deletion.sessionId, "its deletion is given up behind 30 days");
                rmSync(file, { force: true });
                continue;
            }
            if (statSync(file, { throwIfNoEntry: false })) utimesSync(file, now, now);
            return;
        }
    }
}

/**
 * Sends the deletions that were noted and not confirmed. It waits for `roundMs` at most. What is still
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
