/**
 * Deletions of sessions that the daemon has not confirmed. OpenCode reports a deletion once, and a
 * daemon that is off, or whose store is refused, does not take it, and a plugin that is off asks none. So it is noted in a small
 * file under Eidnara's data directory ahead of its request, and sent again at the end of later turns,
 * as a session opens, and ahead of a checkpoint that memory capture makes again, of any project, and ahead
 * of all else of a session that comes back under its id, until
 * the daemon has answered that the session is gone. One that the daemon itself refuses is given up: at once where the
 * session is another project's, and else behind thirty days. A note holds the session's id, one root where the daemon can
 * keep it, the time and the store that it is for, and none of the session's text. A session whose directory is not its root
 * has a note for each: an earlier release kept it under the directory. A note is sent to its store alone, since the daemon
 * of another one also answers for a session it never held.
 * While it counts as open for a client's store, that client starts no drain of its project, and holds a session
 * that comes back under its id: the request names no time, so it would delete what that one has stored since.
 * A deletion that OpenCode reported to nobody, as where Eidnara's entry is out of its settings, is found by
 * {@link noteGoneSessions} and noted as any other.
 */

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync, statSync, utimesSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import {
    physicalIdentityPath,
    readGitEntry,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { writeFileAtomicSync } from "./atomic-file";
import { getDataDir, getEidnaraStorageDir } from "./data-path";
import { isHostCallError } from "./host-client/errors";
import { defaultConnectionFilePath } from "./host-lifecycle/paths";
import { STORAGE_SUBDIRECTORY } from "./host-release-layout";
import { log, sessionLog } from "./logger";
import { areSessionsUnread } from "./opencode-sessions";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";
import {
    forgetSession,
    goneSessions,
    type NotingClient,
    noteSession,
    touchedAt,
    whereIs,
} from "./session-notes";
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
/** How long the end of a turn, or such a checkpoint, waits for the deletions noted earlier, a prompt, a
 * command or a tool call of a session that came back for its own, and the end of an instance for its own that are
 * under way. */
export const ROUND_MS = 2_000;

/** What a session is told that came back under an id whose deletion is noted, where the daemon has not confirmed that. */
export const HELD_NOTICE =
    "Eidnara holds nothing of this session yet: an earlier deletion of it has not been confirmed by the daemon. Memory and context management start for it once the daemon has confirmed that deletion; a new session works at once.";

interface Deletion {
    sessionId: string;
    projectRoot: string;
    notedAt: number;
    /** The `store` of the client it was asked through. A note of an earlier build has none, and any client sends it. */
    store: string | undefined;
    /** Whose notes told of a deletion that nobody heard of. Only a client of that database, store and person sends it, and
     * only while the session is still gone there. */
    owner?: string;
}

/** The one spelling of a root that no link takes part in, or `root` as given where nothing stands there. */
export const physical = (root: string): string => physicalIdentityPath(root) ?? root;

/**
 * The nearest folder above `root` that can have been the root in its place: a checkout, since a `.git` can have come below
 * it, or a folder that is gone, as a removed worktree is. A folder that stands and has lost its `.git` is not told from
 * any other.
 */
function formerRoot(root: string): string | undefined {
    const at = physical(dirname(root));
    if (at === root) return undefined;
    return readGitEntry(at) || !existsSync(at) ? at : formerRoot(at);
}

type DeletingClient = NotingClient & Pick<RustModeModuleClient, "deleteSession" | "closeSession">;
type CallingClient = DeletingClient & Pick<RustModeModuleClient, "call">;

/** The deletions whose request this process has under way, each with the file of its note, its client and the end of
 * that, which comes whether it failed or not. A round passes over the notes of their sessions, at any root: each by the
 * store and the id that {@link noteNames} joins. */
const underWay = new Set<{
    file: string;
    client: DeletingClient;
    deletion: Deletion;
    ended: Promise<void>;
}>();
let round: Promise<void> | undefined;

function notesDirectory(): string {
    return join(getEidnaraStorageDir(), "deletions");
}

/** The name for each root of a session in its store, so that a later deletion of it there writes over the file, and the
 * name that an earlier build gave its one note: of the store and the session's id, or of the id alone where it names none. */
function noteNames(deletion: Omit<Deletion, "notedAt">): [string, string] {
    const { sessionId, store, projectRoot, owner } = deletion;
    const named = (words: string) => `${createHash("sha256").update(words).digest("hex")}.json`;
    const earlier = store === undefined ? sessionId : JSON.stringify([store, sessionId]);
    const own = JSON.stringify([store, sessionId, projectRoot].concat(owner ?? []));
    return [named(own), named(earlier)];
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
            (note.store === undefined || typeof note.store === "string") &&
            (note.owner === undefined || typeof note.owner === "string")
        ) {
            const { sessionId, projectRoot, notedAt, store, owner } = note;
            const deletion: Deletion = { sessionId, projectRoot, notedAt, store };
            if (owner !== undefined) deletion.owner = owner;
            if (noteNames(deletion).includes(basename(file))) return deletion;
        }
    } catch {
        // The line below says so.
    }
    log.warn("a noted deletion of a session is damaged and dropped");
    removeNote(file);
    return undefined;
}

const readNotes = () => noteFiles().flatMap((file) => readNote(file) ?? []);

/** The connection file that a store is named by. */
function namedFile(store: string | undefined): string | null | undefined {
    return store === "managed-default" ? defaultConnectionFilePath(getDataDir) : store;
}

/** That file with each link followed. A daemon removes its file as it stops, and the
 * directory stays, so the links on the way to that tell an absent one. */
function fileOf(store: string | undefined): string | undefined {
    const file = namedFile(store);
    if (!file) return undefined;
    const directory = physicalIdentityPath(dirname(file));
    return physicalIdentityPath(file) ?? (directory && join(directory, basename(file)));
}

/** Whether a file stands where the store's connection file is named. */
const hasFile = (store: string | undefined) => existsSync(namedFile(store) ?? "");

/** Two names are one store where they lead to one file. While no file stands at either, nothing tells them apart, and
 * the answer is `undefined`. A deletion that nobody heard of is for the client alone for whom it was found, and waits without
 * holding anything back while its session is spared. */
function isForStoreOf(client: DeletingClient, deletion: Deletion): boolean | undefined {
    const { sessionId, store, owner } = deletion;
    if (owner !== undefined) {
        const at = whereIs(client, sessionId, owner);
        return at && at !== "spared";
    }
    if (store === undefined || store === client.store) return true;
    // Asked on both sides of the comparison, so that a file which comes or goes meanwhile leaves the answer to the next look.
    const hasOne = () => client.store === undefined || hasFile(store) || hasFile(client.store);
    const isTold = hasOne();
    const file = fileOf(store);
    if (file !== undefined && file === fileOf(client.store)) return true;
    return isTold && hasOne() ? false : undefined;
}

/** The roots of deletions that the last look found and that could not be noted, each by the store and the person of its
 * client. */
const unnotedRoots = new Map<string, Set<string>>();
const unnotedOf = (client: DeletingClient): string =>
    JSON.stringify([client.store, client.personOf?.("", "")?.name]);

/** Whether a deletion of a session of the project is noted for the client's store, for none, or for one that cannot be
 * told apart from the client's, and not confirmed. A note that cannot be read now can be of any project and any store,
 * and answers `unread`. */
export function isDeletionOpen(client: DeletingClient, projectRoot: string, unread = true) {
    const own = physical(projectRoot);
    if (unnotedRoots.get(unnotedOf(client))?.has(own) || areSessionsUnread()) return true;
    return noteFiles().some((file) => {
        const note = readNote(file);
        if (!note) return unread && touchedAt(file) !== undefined;
        return isForStoreOf(client, note) !== false && physical(note.projectRoot) === own;
    });
}

/** Whether a deletion is of the session itself, whatever project it names, and may be for the client's store. */
const isOpenOf = (client: DeletingClient, sessionId: string) => (note: Deletion) =>
    note.sessionId === sessionId && isForStoreOf(client, note) !== false;

/** The open deletion of the session. One whose request is under way counts also where its note is gone, since it can still
 * arrive. A note that cannot be read is no session's, but for the `last` one that was read of this session: that stays open
 * while its file stands and cannot be read. */
export function openDeletionOf(client: DeletingClient, sessionId: string, last?: Deletion) {
    // By its own names, where the directory cannot be listed.
    const files = last ? noteNames(last).map((name) => join(notesDirectory(), name)) : [];
    const again = files.flatMap((file) => readNote(file) ?? [])[0];
    const isUnread = !again && files.some((file) => touchedAt(file) !== undefined);
    const known = [...readNotes(), ...[...underWay].map((out) => out.deletion)];
    if (again) known.push(again);
    return known.find(isOpenOf(client, sessionId)) ?? (isUnread ? last : undefined);
}

/** What the sessions of a project are told, once for the `project` named here, where a deletion of one is noted for another
 * store than the client's: the client's file stands, and none at that one's. */
export function otherStoreNotice(client: DeletingClient, projectRoot: string) {
    if (!hasFile(client.store)) return undefined;
    const project = physical(projectRoot);
    const isAbsent = (note: Deletion) => !isForStoreOf(client, note) && !hasFile(note.store);
    const note = readNotes().find(
        (note) => physical(note.projectRoot) === project && isAbsent(note),
    );
    if (!note) return undefined;
    const message = `A deleted session of this project may still stand in another Eidnara store, which is not running: ${namedFile(note.store) ?? note.store}. It is deleted once OpenCode uses that store again.`;
    return { project, message };
}

/** The file of a deletion's note, which stands there from its writing until the daemon has answered. */
const noteFile = (deletion: Deletion) => join(notesDirectory(), noteNames(deletion)[0]);

function writeNote(deletion: Deletion): void {
    mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
    writeFileAtomicSync(noteFile(deletion), JSON.stringify(deletion));
}

/** Notes the deletion of each session that was deleted while nobody heard of it, at the roots of its directory. One whose
 * note cannot be written is found again, and counts as open until then. */
export function noteGoneSessions(client: DeletingClient): void {
    const { store } = client;
    const gone = goneSessions(client);
    if (!gone) return;
    const unnoted = new Set<string>();
    unnotedRoots.set(unnotedOf(client), unnoted);
    for (const { id: sessionId, directory, owner } of gone) {
        const roots = [directory, resolveProjectRootDirectory(directory)].map(physical);
        try {
            for (const projectRoot of new Set(roots))
                writeNote({ sessionId, projectRoot, notedAt: Date.now(), store, owner });
            forgetSession(client, sessionId, owner);
        } catch (error) {
            for (const root of roots) unnoted.add(root);
            sessionLog.warn(sessionId, "its deletion while Eidnara was away is not noted:", error);
        }
    }
}

/** Drops the note of a deletion that is over. A newer one of the same session, root and store stands in the same file, and stays. */
function dropNote(file: string, deletion: Deletion): void {
    if (isDeepStrictEqual(readNote(file), deletion)) removeNote(file);
}

/** Sends a deletion and drops its note once the daemon has answered that the session is gone. One that `isNoted` is
 * withdrawn where its note does not stand in the moment ahead of the send: once another process has it confirmed, its
 * session can have come back. It counts as under way from here on, also while it waits for `earlier`, so that the end
 * of an instance waits for the whole chain of a session's roots. */
async function send(
    client: DeletingClient,
    file: string,
    deletion: Deletion,
    isNoted = true,
    earlier?: Promise<void>,
) {
    const { sessionId, projectRoot } = deletion;
    const { promise: ended, resolve } = Promise.withResolvers<void>();
    const out = { file, client, deletion, ended };
    underWay.add(out);
    let isWithdrawn = false;
    const mayGo = () => {
        isWithdrawn = isNoted && !isDeepStrictEqual(readNote(file), deletion);
        // One that nobody heard of goes only while the session is still gone. One that is back is noted again, so that its
        // next deletion is found.
        const { owner } = deletion;
        const at = owner === undefined ? "gone" : whereIs(client, sessionId, owner);
        if (at === "back") {
            noteSession(client, sessionId, projectRoot);
            dropNote(file, deletion);
        }
        isWithdrawn ||= at !== "gone";
        return !isWithdrawn;
    };
    try {
        if (earlier) await earlier.catch(() => undefined);
        await client.deleteSession?.(sessionId, projectRoot, mayGo);
        dropNote(file, deletion);
    } catch (error) {
        if (!isWithdrawn) throw error;
    } finally {
        underWay.delete(out);
        resolve();
        client.closeSession?.(sessionId);
    }
}

/**
 * Deletes a session in the daemon. The note is on disk before this returns its promise, so a process
 * that ends ahead of the daemon's answer leaves it for the next one. The request waits for that of `earlier`, a deletion
 * of the same session at another root: behind an answer the session's routes are closed, those of a second request too.
 * `unnoted` says in the log what becomes of a deletion whose note cannot be written. One that nobody heard of has an
 * `owner`.
 */
export async function deleteDaemonSession(
    client: DeletingClient,
    sessionId: string,
    projectRoot: string,
    earlier?: Promise<void>,
    unnoted = "so it is sent now, and found again only where the session was noted",
    owner?: string,
): Promise<void> {
    if (!client.deleteSession) return;
    const deletion: Deletion = { sessionId, projectRoot, notedAt: Date.now(), store: client.store };
    if (owner !== undefined) deletion.owner = owner;
    const file = noteFile(deletion);
    let isNoted = false;
    try {
        writeNote(deletion);
        isNoted = true;
        // That of one that nobody heard of went as it was found, so one that stands is of a session that is back.
        if (owner === undefined) forgetSession(client, sessionId);
    } catch (error) {
        sessionLog.warn(sessionId, `its deletion is not noted, ${unnoted}:`, error);
    }
    await send(client, file, deletion, isNoted, earlier);
}

/** Notes the deletion of a session at each of `roots` for a plugin that asks no daemon, being off or without a hook: as a client
 * of `store` does whose daemon does not answer, so that the next one of this data home sends the notes. A store that the
 * user's file names is noted always: its directories can be away in that minute. For the default store none is written
 * where neither the directory of its connection file stands nor the store's own beside it, as the release lays them, so
 * that a machine on which Eidnara has stored nothing gets no directory. A lookup that is refused counts as standing, and
 * a data root that is refused has no such file and goes by the directory that the notes lie in. A deletion that is not
 * noted is left to the next start with Eidnara on ({@link noteGoneSessions}). */
export function noteDeletion(store: string | undefined, sessionId: string, roots: Set<string>) {
    const file = defaultConnectionFilePath(getDataDir);
    const run = file && dirname(file);
    const signs = run ? [run, join(dirname(run), STORAGE_SUBDIRECTORY)] : [getEidnaraStorageDir()];
    if (store === "managed-default" && signs.every((at) => touchedAt(at) === undefined)) return;
    const off = { store, deleteSession: () => Promise.reject(new Error("no daemon is asked")) };
    const unnoted = "so the next start has to find it, where the session was noted";
    for (const root of roots)
        deleteDaemonSession(off, sessionId, root, undefined, unnoted).catch(() => {});
}

/**
 * A failure that keeps its note ends it, since a daemon that is off or whose store is refused fails
 * them all, but a refusal of the deletion does not. Behind that and a note that is given up it goes on: the daemon
 * has just answered.
 * The deletion that failed goes behind the others, so that one that is refused each time holds none
 * of them up. A `sessionId` has the deletions of that session alone sent.
 */
async function sendNoted(client: DeletingClient, sessionId?: string): Promise<void> {
    for (const file of noteFiles()) {
        const deletion = readNote(file);
        if (!deletion || !isForStoreOf(client, deletion)) continue;
        if (sessionId !== undefined && sessionId !== deletion.sessionId) continue;
        const [, session] = noteNames(deletion);
        if ([...underWay].some((out) => noteNames(out.deletion)[1] === session)) continue;
        try {
            await send(client, file, deletion);
        } catch (error) {
            if (isHostCallError(error) && error.code === ANOTHER_PROJECTS) {
                // A process that did not run the session knows only the root that it finds now.
                const former = formerRoot(deletion.projectRoot);
                if (former) {
                    const { sessionId, owner } = deletion;
                    await deleteDaemonSession(
                        client,
                        sessionId,
                        former,
                        undefined,
                        undefined,
                        owner,
                    ).catch(() => {});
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
            try {
                if (statSync(file, { throwIfNoEntry: false })) utimesSync(file, now, now);
            } catch (failure) {
                log.warn("the note of a session's deletion keeps its place:", failure);
            }
            if (!isRefused) return;
        }
    }
}

/** Sends what is noted for the session itself, whatever becomes of the others, behind each request of it that is out. */
export async function resendDeletionOf(client: CallingClient, sessionId: string): Promise<void> {
    if (!client.deleteSession) return;
    const deletion = openDeletionOf(client, sessionId);
    if (deletion && !isForStoreOf(client, deletion)) {
        // The daemon writes its file as it starts, which tells whose the deletion is. This request stores nothing.
        const { projectRoot } = deletion;
        const method = "session.status";
        const body = { method, session_id: sessionId };
        await client.call({ sessionId, projectRoot, method, body }).catch(() => {});
        client.closeSession?.(sessionId);
    }
    const isOwn = isOpenOf(client, sessionId);
    const out = () => [...underWay].find((sent) => isOwn(sent.deletion));
    while (out()) await out()?.ended;
    await sendNoted(client, sessionId);
}

/**
 * Sends the deletions that were noted for the client's store, or for none, and not confirmed. One round runs at a time,
 * whichever store it is for. It waits for `roundMs` at most. What is still
 * out then goes on by itself, and beside it goes only what a session waits for that came back.
 */
export async function resendDeletions(client: DeletingClient, roundMs = ROUND_MS): Promise<void> {
    if (!client.deleteSession) return;
    // For each caller: one that joins a round has a store and a name of its own, and its drain comes next.
    noteGoneSessions(client);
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
    const settled = Promise.all(own.map((request) => request.ended));
    await withTimeout(settled, forMs, "the deletions are still out").catch(() => {});
    return underWay.size === 0;
}
