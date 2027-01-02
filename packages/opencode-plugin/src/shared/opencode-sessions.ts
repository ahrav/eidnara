/** What OpenCode's own database says of its sessions, by which one is found that was deleted while nobody heard of it. */

import { realpathSync, statSync } from "node:fs";
import { dirname } from "node:path";
import { withReadOnlySessionDb } from "../hooks/context/read-session-db";
import { log } from "./logger";
import { isRecord } from "./record-type-guard";

const SESSIONS = "SELECT id, directory, time_updated AS changedAt FROM session";

export interface HeldSession {
    id: string;
    directory: string;
    /** When OpenCode last changed the session, by its row. */
    changedAt: number;
}

interface HeldSessions {
    path: string;
    /** Tells this database from another one by its path, its inode, that of its directory and the time of its first
     * migration. A new one at the old path has another time, and a copy that is moved there another inode. Where the file
     * alone is mounted elsewhere, its directory lacks the log that holds the latest sessions. */
    database: string;
    all: () => HeldSession[];
    one: (sessionId: string) => HeldSession | undefined;
    /** OpenCode deletes a session's messages with it, so one of which a message is left was not deleted. */
    hasMessage: (sessionId: string) => boolean;
}

/** A database of another release of OpenCode's, which a later look does not read either. */
class AnotherForm extends Error {}

/** One below zero would read as that of an older copy. */
export const isTime = (at: unknown): boolean => Number.isSafeInteger(at) && Number(at) >= 0;

function decode(row: unknown): HeldSession {
    const { id, directory, changedAt } = row as HeldSession;
    if (typeof id === "string" && typeof directory === "string" && isTime(changedAt))
        return { id, directory, changedAt };
    throw new AnotherForm("a session's row has another form");
}

const told = new Map<string, string>();
export const __openCodeSessionsTest = { endProcess: () => told.clear() };
const UNTOLD = "whether a session was deleted while Eidnara was away cannot be told:";
/** Tells the log of a failure once until another one comes: each call to the daemon can meet it again. */
export function warnOnce(words: string, error: unknown): void {
    const failure = String((isRecord(error) && error.code) || error);
    if (told.get(words) !== failure) log.warn(words, error);
    told.set(words, failure);
}

let isUnread = false;

/** Whether the last look for deleted sessions failed in a way that can pass. Until a later one succeeds, nothing says whether a
 * session was deleted whose messages wait. */
export const areSessionsUnread = (): boolean => isUnread;

/** What `read` makes of OpenCode's database, and `undefined` where there is none, or it cannot be read or has another form:
 * that says nothing of any session. One that is not there can be named otherwise, so a later look finds none either. Only
 * a whole look, as `isLook` says, tells {@link areSessionsUnread}: one row can be read where that fails. */
export function readHeldSessions<T>(
    read: (held: HeldSessions) => T,
    isLook = false,
): T | undefined {
    try {
        const result = withReadOnlySessionDb((db, opened) => {
            // The rows come from the file that was opened, and its name can lead to another one by now.
            const path = realpathSync(opened.path);
            const { dev, ino } = statSync(path, { bigint: true });
            if (dev !== opened.dev || ino !== opened.ino) throw new Error("the file was replaced");
            const first = db.prepare("SELECT MIN(time_completed) AS at FROM migration").get();
            const { at } = first as { at: unknown };
            if (typeof at !== "number") throw new AnotherForm("it names no first migration");
            return read({
                path,
                database: JSON.stringify([path, String(ino), statSync(dirname(path)).ino, at]),
                all: () => db.prepare(SESSIONS).all().map(decode),
                one: (id) => {
                    const row = db.prepare(`${SESSIONS} WHERE id = ?`).get(id);
                    return row ? decode(row) : undefined;
                },
                hasMessage: (id) =>
                    Boolean(db.prepare("SELECT 1 FROM message WHERE session_id = ?").get(id)),
            });
        });
        if (isLook) {
            isUnread = false;
            told.delete(UNTOLD);
        }
        return result;
    } catch (error) {
        const isAbsent = isRecord(error) && ["ENOENT", "ENOTDIR"].includes(String(error.code));
        const isOfAnotherForm =
            error instanceof AnotherForm || /no such (table|column)/.test(String(error));
        if (isLook) isUnread = !isAbsent && !isOfAnotherForm;
        warnOnce(UNTOLD, error);
        return undefined;
    }
}
