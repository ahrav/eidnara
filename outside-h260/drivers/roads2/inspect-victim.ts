import { Database } from "bun:sqlite";
const [root, victim] = process.argv.slice(2);
const kernel = new Database(`${root}/eidnara/context/kernel/kernel.sqlite`, { readonly: true });
const store = new Database(`${root}/eidnara/context/store.db`, { readonly: true });
const use = kernel.query("SELECT use_outcome_id, deleted_at, created_commit_seq, invalidated_commit_seq FROM use_outcomes WHERE session_id=?").all(victim);
console.log("use records of the session:", JSON.stringify(use));
const deletedAt = Math.max(...(use as { deleted_at: number | null }[]).map((row) => row.deleted_at ?? 0));
const when = new Map((kernel.query("SELECT commit_seq, recorded_at FROM commit_log").all() as { commit_seq: number; recorded_at: number }[]).map((row) => [row.commit_seq, row.recorded_at]));
let found = 0;
let afterDelete = 0;
const examples: string[] = [];
for (const row of kernel.query("SELECT object_id, created_commit_seq created, invalidated_commit_seq ended, CAST(decision_payload AS TEXT) payload FROM decisions WHERE object_id LIKE 'mem%'").all() as { object_id: string; created: number; ended: number | null; payload: string }[]) {
    try {
        const rationale = JSON.parse(JSON.parse(row.payload).rationale);
        if (rationale.session !== victim) continue;
        found += 1;
        const born = when.get(row.created) ?? 0;
        if (born > deletedAt) afterDelete += 1;
        if (examples.length < 3 && born > deletedAt) examples.push(`${row.object_id} born at commit ${row.created} (${born - deletedAt} ms behind the delete's mark), ${row.ended === null ? "live" : "ended"}, source ${rationale.source}, speaker ${rationale.speaker}, message ${rationale.message}`);
    } catch {
        // plain rationale
    }
}
console.log(`memories whose provenance names the session: ${found}; born behind the delete's mark: ${afterDelete}`);
for (const example of examples) console.log("  e.g.", example);
console.log("jobs of the session:", JSON.stringify(store.query("SELECT role, COUNT(*) n, SUM(commit_seq IS NOT NULL) stored, SUM(commit_seq IS NULL AND abandoned_at_ms IS NULL) waiting, MIN(commit_seq) first_commit, MAX(commit_seq) last_commit FROM memory_capture_jobs WHERE session_id=? GROUP BY 1").all(victim)));
console.log("session record still stands:", JSON.stringify(store.query("SELECT COUNT(*) n FROM cache_state WHERE session_id=?").get(victim)));
console.log("kernel tip:", JSON.stringify(kernel.query("SELECT MAX(commit_seq) tip FROM commit_log").get()));
