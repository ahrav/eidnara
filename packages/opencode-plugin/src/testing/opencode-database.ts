import { mkdirSync } from "node:fs";
import { dirname } from "node:path";
import { Database } from "../shared/sqlite";

/** The parts of OpenCode 1.19.6's schema by which a deleted session is found. OpenCode's deletion takes the messages along. */
const SCHEMA = `
    CREATE TABLE migration (id TEXT PRIMARY KEY, time_completed INTEGER NOT NULL);
    CREATE TABLE session (id TEXT PRIMARY KEY, directory TEXT NOT NULL, title TEXT NOT NULL,
        time_updated INTEGER NOT NULL);
    CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL
        REFERENCES session(id) ON DELETE CASCADE);
`;

/** When the first migration of a database that {@link makeOpenCodeDatabase} makes has run. */
export const BORN = 1_798_866_384_005;

/** Runs `sql` on OpenCode's database at `file`, as a process of OpenCode's does that ends behind it. */
export function inOpenCode(file: string, sql: string): void {
    const db = new Database(file);
    db.exec("PRAGMA journal_mode = WAL");
    db.exec("PRAGMA foreign_keys = ON");
    db.exec(sql);
    db.close();
}

export function makeOpenCodeDatabase(file: string, born = BORN): void {
    mkdirSync(dirname(file), { recursive: true });
    const migrated = (id: string, at: number) => `INSERT INTO migration VALUES ('${id}', ${at});`;
    inOpenCode(file, SCHEMA + migrated("second", born + 5) + migrated("first", born));
}

/** The SQL that adds a session with one message. */
export const addsSession = (id: string, directory: string): string =>
    `INSERT INTO session VALUES ('${id}', '${directory}', 'a secret title', ${BORN});
     INSERT INTO message VALUES ('msg_${id}', '${id}');`;

/** The SQL of a turn of a session, `later` milliseconds behind its beginning. */
export const changesSession = (id: string, later: number): string =>
    `UPDATE session SET time_updated = ${BORN + later} WHERE id = '${id}';`;

/** The SQL of OpenCode's deletion of a session. */
export const deletesSession = (id: string): string => `DELETE FROM session WHERE id = '${id}';`;
