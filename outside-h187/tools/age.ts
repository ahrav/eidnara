// age.ts DB DAYS: sets the stamps of a STOPPED COPY of the Memory Store back by DAYS days, so that its rows read as
// written DAYS days ago. No clock of the machine is changed. Only plain epoch-millisecond columns of tables without
// custom-function triggers are moved: memory_capture_jobs, tags, cache_state, transform_session_roots,
// history_segments, temporal_marks, pass_trace, facade_mutation_ledger, scan_batches.
import { Database } from "bun:sqlite";
const [file, days] = [process.argv[2] as string, Number(process.argv[3])];
const shift = days * 24 * 60 * 60 * 1000;
const db = new Database(file);
const plan: Record<string, string[]> = {
    memory_capture_jobs: ["created_at_ms", "retry_at_ms", "paused_until_ms", "abandoned_at_ms"],
    tags: ["created_at_ms"],
    cache_state: ["last_activity_at"],
    transform_session_roots: ["observed_at", "session_activity_at"],
    history_segments: ["created_at"],
    temporal_marks: ["created_at"],
    pass_trace: ["last_received_at_ms", "last_completed_at_ms", "last_reject_at_ms"],
    facade_mutation_ledger: ["created_at_ms"],
    scan_batches: ["created_at_ms"],
};
db.exec("begin immediate");
for (const [table, columns] of Object.entries(plan)) {
    for (const column of columns) {
        const changed = db.run(`update "${table}" set "${column}" = "${column}" - ${shift} where "${column}" is not null and "${column}" > 1500000000000`).changes;
        console.log(`${table}.${column}: ${changed} rows set back ${days} days`);
    }
}
db.exec("commit");
db.exec("pragma wal_checkpoint(truncate)");
db.close();
