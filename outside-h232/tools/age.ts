// age.ts DATA_ROOT DAYS: sets the stamps of a STOPPED COPY of a data root back by DAYS days, so that its rows read as
// written DAYS days ago. No clock of the machine is changed. After seat h187's age.ts. In the Memory Store the plain
// epoch-millisecond columns of tables without custom-function triggers are moved; in the Kernel store the
// `retain_until` of the captured sources (`evidence_meta`, class `harness_capture`), as seat h187 moved it.
import { Database } from "bun:sqlite";
import { join } from "node:path";
const [root, days] = [process.argv[2] as string, Number(process.argv[3])];
const shift = days * 24 * 60 * 60 * 1000;
const store = new Database(join(root, "eidnara/context/store.db"));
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
store.exec("begin immediate");
for (const [table, columns] of Object.entries(plan)) {
    for (const column of columns) {
        try {
            const changed = store.run(`update "${table}" set "${column}" = "${column}" - ${shift} where "${column}" is not null and "${column}" > 1500000000000`).changes;
            console.log(`store.db ${table}.${column}: ${changed} rows set back ${days} days`);
        } catch (error) {
            console.log(`store.db ${table}.${column}: not moved (${String(error).slice(0, 120)})`);
        }
    }
}
store.exec("commit");
store.exec("pragma wal_checkpoint(truncate)");
store.close();
const kernel = new Database(join(root, "eidnara/context/kernel/kernel.sqlite"));
try {
    const changed = kernel.run(`update evidence_meta set retain_until = retain_until - ${shift} where retention_class = 'harness_capture' and retain_until is not null`).changes;
    console.log(`kernel.sqlite evidence_meta.retain_until (harness_capture): ${changed} rows set back ${days} days`);
} catch (error) {
    console.log(`kernel.sqlite evidence_meta.retain_until: not moved (${String(error).slice(0, 200)})`);
}
kernel.exec("pragma wal_checkpoint(truncate)");
kernel.close();
