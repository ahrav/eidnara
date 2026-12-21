import { Database } from "bun:sqlite";
import { readdirSync } from "node:fs";
import { join } from "node:path";

/** One capture source the daemon queued: a message's text under its role. */
export interface CaptureJob {
    session_id: string;
    role: string;
    text: string;
}

/** Every capture source the daemon under `dataDir` queued, in its order, read from its store file. */
export function captureJobs(dataDir: string): CaptureJob[] {
    for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
        if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
        const db = new Database(join(dataDir, name), { readonly: true });
        try {
            const table = db
                .query(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                )
                .get();
            if (!table) continue;
            return db
                .query<CaptureJob, []>(
                    "SELECT session_id, role, text FROM memory_capture_jobs ORDER BY rowid",
                )
                .all();
        } finally {
            db.close();
        }
    }
    return [];
}
