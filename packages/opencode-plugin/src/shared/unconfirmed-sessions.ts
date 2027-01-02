/**
 * The sessions of OpenCode whose last words the daemon had not confirmed when OpenCode ended. Each is noted in a small file
 * under Eidnara's data directory: its id, its folder, the store and the person that it was offered to, and the time. The
 * file holds none of the session's text, which OpenCode's own database has. The next session that is opened in that folder
 * has memory capture offer it again, as going on in it would. The note goes once the daemon has taken the session.
 */

import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { writeFileAtomicSync } from "./atomic-file";
import { getEidnaraStorageDir } from "./data-path";
import { log } from "./logger";
import { CAPTURE_MAX_AGE_MS } from "./memory-capture";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";
import { physical } from "./session-deletions";

const MAX_NOTE_BYTES = 64 * 1024;
/** Another file in the directory is none of these: it can be a note that another process is writing. */
const NOTE_NAME = /^[0-9a-f]{64}-[0-9a-f]{64}\.json$/;

/** From where a session is offered. By a note it goes to no other store and to no other person. */
export interface OfferedFrom {
    folder: string;
    store: string | undefined;
    person: string | undefined;
}

const notesDirectory = () => join(getEidnaraStorageDir(), "unconfirmed");
const digestOf = (...words: unknown[]) =>
    createHash("sha256").update(JSON.stringify(words)).digest("hex");
const ofSession = (sessionId: string) => `${digestOf(sessionId)}-`;
/** A session can be noted from several places, as for two stores of one data home. Each write has a file of its own, so
 * that who removes what he has read takes no newer note of another process. */
const nameOf = (sessionId: string, place: string, notedAt: number) =>
    `${ofSession(sessionId)}${digestOf(place, notedAt)}.json`;
const placeOf = ({ folder, store, person }: OfferedFrom) =>
    JSON.stringify([physical(folder), store ?? null, person ?? null]);

/** Whether the session is noted now. */
export function noteUnconfirmed(sessionId: string, from: OfferedFrom): boolean {
    try {
        mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
        const place = placeOf(from);
        const notedAt = Date.now();
        const file = join(notesDirectory(), nameOf(sessionId, place, notedAt));
        writeFileAtomicSync(file, JSON.stringify({ sessionId, place, notedAt }));
        dropUnconfirmed(sessionId, { from, readAt: notedAt });
        return true;
    } catch (error) {
        log.warn("a session that the daemon has not confirmed cannot be noted:", error);
        return false;
    }
}

function readNote(text: string): Record<string, unknown> {
    try {
        const note: unknown = JSON.parse(text);
        return isRecord(note) ? note : {};
    } catch {
        return {};
    }
}

/** What is noted now, of one session or of all. This removes each note behind the age that capture takes, and each damaged
 * one. */
function readNotes(ofOne = "") {
    let names: string[];
    try {
        names = readdirSync(notesDirectory()).filter(
            (name) => NOTE_NAME.test(name) && name.startsWith(ofOne),
        );
    } catch {
        return [];
    }
    return names.flatMap((name) => {
        const file = join(notesDirectory(), name);
        try {
            const text = readRegularFileSync(file, MAX_NOTE_BYTES, { noFollow: true });
            const { sessionId, place, notedAt } = readNote(text);
            if (
                typeof sessionId === "string" &&
                typeof place === "string" &&
                typeof notedAt === "number" &&
                nameOf(sessionId, place, notedAt) === name &&
                Math.abs(Date.now() - notedAt) <= CAPTURE_MAX_AGE_MS
            )
                return [{ file, sessionId, place, notedAt }];
            rmSync(file, { force: true });
        } catch {
            // A file that cannot be read or removed now is passed over.
        }
        return [];
    });
}

/** The sessions noted from there, each with the time of its latest note. */
export function unconfirmedSessions(from: OfferedFrom): Map<string, number> {
    const place = placeOf(from);
    const own = readNotes().filter((note) => note.place === place);
    own.sort((one, other) => one.notedAt - other.notedAt);
    return new Map(own.map(({ sessionId, notedAt }) => [sessionId, notedAt]));
}

/** How many sessions are noted for the store and the person, in whatever folder. With `isOver` none is noted any more. */
export function unconfirmedAnywhere({ store, person }: OfferedFrom, isOver = false): number {
    const own = readNotes().filter(
        ({ place }) => place === placeOf({ folder: JSON.parse(place)[0], store, person }),
    );
    if (isOver) for (const { sessionId } of own) dropUnconfirmed(sessionId);
    return new Set(own.map(({ sessionId }) => sessionId)).size;
}

/** For a session that needs no offer by a note any more: the notes from where it was `offered` that stood ahead of that read
 * of the session, or each one of a session that is gone. */
export function dropUnconfirmed(
    sessionId: string,
    offered?: { from: OfferedFrom; readAt: number },
): void {
    const isCovered = (note: { place: string; notedAt: number }) =>
        !offered || (note.place === placeOf(offered.from) && note.notedAt < offered.readAt);
    for (const note of readNotes(ofSession(sessionId)).filter(isCovered)) {
        try {
            rmSync(note.file, { force: true });
        } catch (error) {
            log.warn("the note of an unconfirmed session cannot be removed:", error);
        }
    }
}
