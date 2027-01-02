/**
 * The sessions of OpenCode that the daemon can hold, each with a small note beside the store. OpenCode reports a deletion once
 * and leaves no trace of it in its database, so one that it makes while nobody listens is heard of by nobody: Eidnara's entry
 * is out of its settings, her configuration file is refused, or the volume of the store is not mounted. A session is noted
 * here while OpenCode's database holds it, ahead of its calls to the daemon, and one that is noted and that the same database
 * holds no more was deleted. The deletion is then noted as any other (`session-deletions.ts`), and this note goes.
 *
 * What one database, store or person's name has noted says nothing of another's, so each has notes of its own: a session of
 * another database or another machine is not missed here, and a database that cannot be read gives no answer at all.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, rmSync, statSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { writeFileAtomicSync } from "./atomic-file";
import { getEidnaraStorageDir } from "./data-path";
import { log } from "./logger";
import {
    __openCodeSessionsTest,
    type HeldSession,
    isTime,
    readHeldSessions,
    warnOnce,
} from "./opencode-sessions";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

const MAX_NOTE_BYTES = 64 * 1024;

export type NotingClient = Pick<RustModeModuleClient, "store" | "personOf">;

/** A session as its row was when it was noted, and the path of the database that held it. */
interface SessionNote extends HeldSession {
    path: string;
}

const digest = (words: string): string => createHash("sha256").update(words).digest("hex");
const notesDirectory = () => join(getEidnaraStorageDir(), "sessions");

/** Whose notes they are, by which each name ends. The person is the one whom the session's route names, and without a route
 * the one whom the next route names. */
const ownerOf = (client: NotingClient, database: string, sessionId = "", root = ""): string =>
    digest(JSON.stringify([database, client.store, client.personOf?.(sessionId, root)?.name]));
const nameOf = (sessionId: string, owner: string): string => `${digest(sessionId)}-${owner}`;

/** The owners whose sessions this process has noted whole. */
const notedWhole = new Set<string>();
export const __sessionNotesTest = {
    endProcess: () => {
        notedWhole.clear();
        __openCodeSessionsTest.endProcess();
    },
};

/** The names of all notes, and none where nothing was noted. A file of another name is no note. */
function noteNames(): string[] {
    try {
        return readdirSync(notesDirectory()).filter((name) =>
            /^[\da-f]{64}-[\da-f]{64}$/.test(name),
        );
    } catch (error) {
        if (isRecord(error) && error.code === "ENOENT") return [];
        throw error;
    }
}

/** When `path` was last touched, and `undefined` where nothing stands there. A lookup that is refused gives 0, since
 * something may. */
export function touchedAt(path: string): number | undefined {
    try {
        return statSync(path, { throwIfNoEntry: false })?.mtimeMs;
    } catch (error) {
        // Below a file nothing stands. Bun throws there where Node gives none.
        return isRecord(error) && error.code === "ENOTDIR" ? undefined : 0;
    }
}

/** The note of that name. One that is gone or damaged gives none. One that is refused now can tell of an older copy, or of a
 * session that is gone, so without it nothing is told of any session. */
function readNote(name: string): SessionNote | undefined {
    try {
        const file = join(notesDirectory(), name);
        const text = readRegularFileSync(file, MAX_NOTE_BYTES, { noFollow: true });
        const { id, directory, changedAt, path } = JSON.parse(text) as SessionNote;
        const isWhole = isAbsolute(directory) && isAbsolute(path) && isTime(changedAt);
        const isNamed = nameOf(id, name.slice(name.indexOf("-") + 1)) === name;
        return isWhole && isNamed ? { id, directory, changedAt, path } : undefined;
    } catch (error) {
        if (isRecord(error) && ["EACCES", "EPERM", "EIO"].includes(String(error.code))) throw error;
        return undefined;
    }
}

function write(note: SessionNote, owner: string): void {
    try {
        mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
        writeFileAtomicSync(join(notesDirectory(), nameOf(note.id, owner)), JSON.stringify(note));
    } catch (error) {
        warnOnce("a session is not noted, so its deletion can be missed:", error);
    }
}

/** Brings a session's note to its row. A note that is newer than the row tells of an older copy of the database, so it
 * stays until {@link goneSessions} has seen it. A session with no folder of its own has no root to be deleted at. */
function refresh(note: SessionNote, owner: string): void {
    const noted = readNote(nameOf(note.id, owner));
    const isNoted = noted?.changedAt === note.changedAt && noted.directory === note.directory;
    if (isNoted || (noted?.changedAt ?? 0) > note.changedAt || !isAbsolute(note.directory)) return;
    write(note, owner);
}

/** Notes a session ahead of a call that names it, with the time of its last change by then, unless OpenCode's database does
 * not hold it. */
export function noteSession(client: NotingClient, sessionId: string, projectRoot: string): void {
    readHeldSessions(({ database, path, one }) => {
        const session = one(sessionId);
        const owner = ownerOf(client, database, sessionId, projectRoot);
        if (session) refresh({ ...session, path }, owner);
    });
}

/** Takes away the note of a session whose deletion is noted: that of `owner`, or the client's own. */
export function forgetSession(client: NotingClient, sessionId: string, owner?: string): void {
    const of = owner ?? readHeldSessions(({ database }) => ownerOf(client, database));
    try {
        if (of) rmSync(join(notesDirectory(), nameOf(sessionId, of)), { force: true });
    } catch (error) {
        warnOnce("the note of a deleted session stays, so its deletion is sent again:", error);
    }
}

/** Whether the session has a note of another database, which still stands or cannot be looked for: the daemon holds one
 * session of the id for both. */
function isElsewhere(id: string, owner: string, path: string, names = noteNames()): boolean {
    const own = digest(id);
    return names.some((name) => {
        if (!name.startsWith(own) || name.endsWith(owner)) return false;
        const other = readNote(name)?.path ?? path;
        return other !== path && touchedAt(other) !== undefined;
    });
}

/**
 * Where a session stands now that {@link goneSessions} gave to `owner`, and `undefined` while that cannot be told. It is
 * `spared` where the notes are not the client's over OpenCode's present database, where a message of it is left there, and
 * where it is {@link isElsewhere}.
 */
export const whereIs = (
    client: NotingClient,
    sessionId: string,
    owner: string,
): "gone" | "back" | "spared" | undefined =>
    readHeldSessions(({ database, path, one, hasMessage }) => {
        if (ownerOf(client, database) !== owner) return "spared";
        if (one(sessionId)) return "back";
        return hasMessage(sessionId) || isElsewhere(sessionId, owner, path) ? "spared" : "gone";
    });

/**
 * The sessions that were noted and that OpenCode's database holds no more, each with the owner of its note. The first look of
 * a process notes every session that the database holds, too: an earlier release, which noted none, can have stored any.
 *
 * Not among them is one of which a message is left there, since OpenCode deletes both, and one that was noted in another
 * database as well which still stands, as behind a copy: the daemon holds one session of the id for both. Where a session
 * that stands was changed last ahead of the time in its note, the database is an older copy of itself, and what it lacks can
 * have begun behind the copy. So nothing counts as deleted then, the notes of what it lacks go, and the others are laid anew.
 * It gives `undefined` where the look got no answer.
 */
export const goneSessions = (
    client: NotingClient,
): (HeldSession & { owner: string })[] | undefined =>
    readHeldSessions(({ database, path, all, one, hasMessage }) => {
        const owner = ownerOf(client, database);
        const every = noteNames();
        const names = every.filter((name) => name.endsWith(owner));
        const sessions = all();
        const standing = new Set(sessions.map(({ id }) => nameOf(id, owner)));
        const lacking = names.filter((name) => !standing.has(name));
        const isFirst = !notedWhole.has(owner);
        const notes = new Map<string, SessionNote | undefined>();
        const noteOf = (name: string) => {
            if (!notes.has(name)) notes.set(name, readNote(name));
            return notes.get(name);
        };
        const missed = lacking
            .flatMap((name) => noteOf(name) ?? [])
            .filter(({ id }) => !hasMessage(id));
        if (!isFirst && missed.length === 0) return [];
        // The row is read behind its note: another process can change both in this moment.
        const older = names.flatMap((name) => {
            const noted = noteOf(name);
            const session = noted && one(noted.id);
            return session && session.changedAt < noted.changedAt ? [session] : [];
        });
        if (older.length > 0) {
            if (lacking.length > 0)
                log.warn(
                    "a session in OpenCode's database is older than Eidnara's note of it, as in an older copy, so none that it lacks counts as deleted",
                );
            for (const name of lacking) rmSync(join(notesDirectory(), name), { force: true });
            for (const session of older) write({ ...session, path }, owner);
        }
        for (const session of isFirst ? sessions : [])
            if (noteOf(nameOf(session.id, owner))?.changedAt !== session.changedAt)
                refresh({ ...session, path }, owner);
        notedWhole.add(owner);
        const deleted =
            older.length > 0 ? [] : missed.filter(({ id }) => !isElsewhere(id, owner, path, every));
        return deleted.map((session) => ({ ...session, owner }));
    }, true);
