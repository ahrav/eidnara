import { Database } from "bun:sqlite";
import { existsSync } from "node:fs";
import { join } from "node:path";

/** One row of the daemon's capture queue: a message's text under its role. */
export interface CaptureJob {
    session_id: string;
    message_id: string;
    role: string;
    text: string;
    /** 1 where the daemon still owes the message an extraction, and 0 behind its end. */
    open: number;
}

/**
 * The rows the daemon's store under `dataDir` holds in its capture queue now, in their order. A
 * row's text is its source's text until the job commits or is abandoned, and empty behind that.
 * No row where the store or its table is not there yet, which shows no empty queue.
 */
export function captureJobs(dataDir: string): CaptureJob[] {
    const store = join(dataDir, "eidnara", "context", "store.db");
    if (!existsSync(store)) return [];
    const db = new Database(store, { readonly: true });
    try {
        const table = db
            .query(
                "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
            )
            .get();
        if (!table) return [];
        return db
            .query<CaptureJob, []>(
                "SELECT session_id, message_id, role, text, commit_seq IS NULL AND abandoned_at_ms IS NULL AS open FROM memory_capture_jobs ORDER BY rowid",
            )
            .all();
    } finally {
        db.close();
    }
}
