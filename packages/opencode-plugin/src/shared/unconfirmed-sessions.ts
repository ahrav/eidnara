/**
 * The sessions of OpenCode whose last words the daemon had not confirmed when OpenCode ended. Each is noted in a small file
 * under Eidnara's data directory: its id, the root of its project, the store and the person that its route names, and the
 * time. The file holds none of the session's text, which OpenCode's own database has. The next opening of the project
 * offers the session to memory capture again, and the note goes once the daemon has taken that.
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

/** Where a session is offered: to another project, another store or under another name it never goes by a note. */
export interface OfferedTo {
    projectRoot: string;
    store: string | undefined;
    person: string | undefined;
}

const notesDirectory = () => join(getEidnaraStorageDir(), "unconfirmed");
const noteOf = (sessionId: string) =>
    join(notesDirectory(), `${createHash("sha256").update(sessionId).digest("hex")}.json`);
const placeOf = ({ projectRoot, store, person }: OfferedTo) =>
    JSON.stringify([physical(projectRoot), store ?? null, person ?? null]);

/** Whether the session is noted now. */
export function noteUnconfirmed(sessionId: string, to: OfferedTo): boolean {
    try {
        mkdirSync(notesDirectory(), { recursive: true, mode: 0o700 });
        const note = { sessionId, place: placeOf(to), notedAt: Date.now() };
        writeFileAtomicSync(noteOf(sessionId), JSON.stringify(note));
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

export function dropUnconfirmed(sessionId: string): void {
    try {
        rmSync(noteOf(sessionId), { force: true });
    } catch (error) {
        log.warn("the note of a session that the daemon has confirmed cannot be removed:", error);
    }
}

/** The sessions noted for that place. A note that is older than what capture takes goes unread, and so does a damaged one. */
export function unconfirmedSessions(to: OfferedTo): string[] {
    let names: string[];
    try {
        names = readdirSync(notesDirectory());
    } catch {
        return [];
    }
    const place = placeOf(to);
    // Another name is that of a note which another process is writing.
    return names
        .filter((name) => name.endsWith(".json"))
        .flatMap((name) => {
            const file = join(notesDirectory(), name);
            try {
                const text = readRegularFileSync(file, MAX_NOTE_BYTES);
                const { sessionId, place: noted, notedAt } = readNote(text);
                const isNote = typeof sessionId === "string" && noteOf(sessionId) === file;
                if (isNote && Date.now() - Number(notedAt) <= CAPTURE_MAX_AGE_MS)
                    return noted === place ? [sessionId] : [];
                rmSync(file, { force: true });
            } catch {
                // A file that cannot be read or removed now is passed over.
            }
            return [];
        });
}
