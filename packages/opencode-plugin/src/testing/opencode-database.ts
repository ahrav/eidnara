/**
 * SQL over the parts of OpenCode 1.19.6's schema by which a deleted session is found. A test opens the database itself: no
 * module beside the two that the module graph names may.
 */

/** When the first migration of a database has run that {@link makesDatabase} makes. */
export const BORN = 1_798_866_384_005;

/** Runs `sql` as a process of OpenCode's does that ends behind it. */
export function inOpenCode(db: { exec(sql: string): unknown; close(): void }, sql: string): void {
    db.exec("PRAGMA journal_mode = WAL");
    db.exec("PRAGMA foreign_keys = ON");
    db.exec(sql);
    db.close();
}

/** Makes the tables. OpenCode's deletion of a session takes its messages along. */
export const makesDatabase = (born = BORN): string => `
    CREATE TABLE migration (id TEXT PRIMARY KEY, time_completed INTEGER NOT NULL);
    CREATE TABLE session (id TEXT PRIMARY KEY, directory TEXT NOT NULL, title TEXT NOT NULL,
        time_updated INTEGER NOT NULL);
    CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL
        REFERENCES session(id) ON DELETE CASCADE);
    INSERT INTO migration VALUES ('second', ${born + 5});
    INSERT INTO migration VALUES ('first', ${born});`;

/** Adds a session with one message. */
export const addsSession = (id: string, directory: string): string =>
    `INSERT INTO session VALUES ('${id}', '${directory.replaceAll("'", "''")}', 'a secret title', ${BORN});
     INSERT INTO message VALUES ('msg_${id}', '${id}');`;

/** A turn of a session, `later` milliseconds behind its beginning. */
export const changesSession = (id: string, later: number): string =>
    `UPDATE session SET time_updated = ${BORN + later} WHERE id = '${id}';`;

export const deletesSession = (id: string): string => `DELETE FROM session WHERE id = '${id}';`;
