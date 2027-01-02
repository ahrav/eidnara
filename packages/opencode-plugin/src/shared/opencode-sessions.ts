/** What OpenCode's own database says of its sessions, by which one is found that was deleted while nobody heard of it. */

import { realpathSync, statSync } from "node:fs";
import { refreshOpenCodeDbPresence, withReadOnlySessionDb } from "../hooks/context/read-session-db";
import { getOpenCodeDbPath } from "./data-path";
import { log } from "./logger";

const SESSIONS = "SELECT id, directory, time_updated AS changedAt FROM session";

export interface HeldSession {
    id: string;
    directory: string;
    /** When OpenCode last changed the session, by its row. */
    changedAt: number;
}

interface HeldSessions {
    /** Tells this database from another one by its path, its inode and the time of its first migration: a new one at the old
     * path has another time, and a copy that is moved there another inode. */
    database: string;
    all: () => HeldSession[];
    one: (sessionId: string) => HeldSession | undefined;
    /** OpenCode deletes a session's messages with it, so one of which a message is left was not deleted. */
    hasMessage: (sessionId: string) => boolean;
}

/** The failure that the log was told of last: each call to the daemon reads the database, and can meet it again. */
let toldFailure: string | undefined;

/** What `read` makes of OpenCode's database, and `undefined` where there is none, or it cannot be read or has another form:
 * that says nothing of any session. */
export function readHeldSessions<T>(read: (held: HeldSessions) => T): T | undefined {
    try {
        if (!refreshOpenCodeDbPresence()) return undefined;
        return withReadOnlySessionDb((db) => {
            const path = realpathSync(getOpenCodeDbPath());
            const { ino } = statSync(path, { bigint: true });
            const first = db.prepare("SELECT MIN(time_completed) AS at FROM migration").get();
            const { at } = first as { at: unknown };
            if (typeof at !== "number") throw new Error("it names no first migration");
            return read({
                database: JSON.stringify([path, String(ino), at]),
                all: () => db.prepare(SESSIONS).all() as HeldSession[],
                one: (id) =>
                    (db.prepare(`${SESSIONS} WHERE id = ?`).get(id) ?? undefined) as
                        | HeldSession
                        | undefined,
                hasMessage: (id) =>
                    Boolean(db.prepare("SELECT 1 FROM message WHERE session_id = ?").get(id)),
            });
        });
    } catch (error) {
        const failure = String(error);
        if (failure !== toldFailure)
            log.warn(
                "whether a session was deleted while Eidnara was away cannot be told:",
                failure,
            );
        toldFailure = failure;
        return undefined;
    }
}
