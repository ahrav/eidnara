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
const NOTE_NAME = /^[0-9a-f]{64}\.json$/;

/** From where a session is offered. By a note it goes to no other store and to no other person. */
export interface OfferedFrom {
    folder: string;
    store: string | undefined;
    person: string | undefined;
}

const notesDirectory = () => join(getEidnaraStorageDir(), "unconfirmed");
/** A session can be noted from several places, as for two stores of one data home. */
const nameOf = (sessionId: string, place: string) =>
    `${createHash("sha256")
        .update(JSON.stringify([sessionId, place]))
        .digest("hex")}.json`;
const placeOf = ({ folder, store, person }: OfferedFrom) =>
    JSON.stringify([physical(folder), store ?? null, person ?? null]);

/** Whether the session is noted now. */
export function noteUnconfirmed(sessionId: string, from: OfferedFrom): boolean {
    try {
        mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
        const place = placeOf(from);
        const note = { sessionId, place, notedAt: Date.now() };
        writeFileAtomicSync(join(notesDirectory(), nameOf(sessionId, place)), JSON.stringify(note));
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

/** What is noted now. This removes each note behind the age that capture takes, and each damaged one. */
function readNotes() {
    let names: string[];
    try {
        names = readdirSync(notesDirectory()).filter((name) => NOTE_NAME.test(name));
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
                nameOf(sessionId, place) === name &&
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

/** The sessions noted from there. */
export function unconfirmedSessions(from: OfferedFrom): string[] {
    const place = placeOf(from);
    return readNotes().flatMap((note) => (note.place === place ? [note.sessionId] : []));
}

/** For a session that needs no offer by a note any more: the note from where it was `offered`, unless another process wrote
 * it behind that read of the session, or each one of a session that is gone. */
export function dropUnconfirmed(
    sessionId: string,
    offered?: { from: OfferedFrom; readAt: number },
): void {
    const isCovered = (note: { place: string; notedAt: number }) =>
        !offered || (note.place === placeOf(offered.from) && note.notedAt <= offered.readAt);
    for (const note of readNotes()) {
        if (note.sessionId !== sessionId || !isCovered(note)) continue;
        try {
            rmSync(note.file, { force: true });
        } catch (error) {
            log.warn("the note of an unconfirmed session cannot be removed:", error);
        }
    }
}
