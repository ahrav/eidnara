import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const [root, list] = process.argv.slice(2);
const kernel = new Database(`${root}/eidnara/context/kernel/kernel.sqlite`, { readonly: true });
const store = new Database(`${root}/eidnara/context/store.db`, { readonly: true });
const when = new Map((kernel.query("SELECT commit_seq, recorded_at FROM commit_log").all() as { commit_seq: number; recorded_at: number }[]).map((row) => [row.commit_seq, row.recorded_at]));
const bySession = new Map<string, { born: number; id: string }[]>();
for (const row of kernel.query("SELECT object_id, created_commit_seq created, CAST(decision_payload AS TEXT) payload FROM decisions WHERE object_id LIKE 'mem%' AND invalidated_commit_seq IS NULL").all() as { object_id: string; created: number; payload: string }[]) {
    try {
        const rationale = JSON.parse(JSON.parse(row.payload).rationale);
        if (typeof rationale.session !== "string") continue;
        const entry = bySession.get(rationale.session) ?? [];
        entry.push({ born: when.get(row.created) ?? 0, id: row.object_id });
        bySession.set(rationale.session, entry);
    } catch {
        // plain rationale
    }
}
let marked = 0, recordLeft = 0, jobsLeft = 0, after = 0, sessionsWithAfter = 0;
for (const line of readFileSync(list, "utf8").trim().split("\n")) {
    const { id, delay, killedAt } = JSON.parse(line);
    const use = kernel.query("SELECT COUNT(*) n, SUM(deleted_at IS NOT NULL) deleted, MAX(deleted_at) at FROM use_outcomes WHERE session_id=?").get(id) as { n: number; deleted: number; at: number | null };
    const record = (store.query("SELECT COUNT(*) n FROM cache_state WHERE session_id=?").get(id) as { n: number }).n;
    const jobs = store.query("SELECT COUNT(*) n, SUM(commit_seq IS NULL AND abandoned_at_ms IS NULL) waiting, SUM(commit_seq IS NOT NULL) stored FROM memory_capture_jobs WHERE session_id=?").get(id) as { n: number; waiting: number | null; stored: number | null };
    const memories = bySession.get(id) ?? [];
    const bornAfter = use.at ? memories.filter((memory) => memory.born > (use.at as number)).length : 0;
    if (use.n > 0 && use.deleted === use.n) marked += 1;
    if (record > 0) recordLeft += 1;
    if ((jobs.n ?? 0) > 0) jobsLeft += 1;
    after += bornAfter;
    if (bornAfter > 0) sessionsWithAfter += 1;
    console.log(`${id} kill ${killedAt} ms: use records ${use.n} deleted ${use.deleted ?? 0}; session record ${record}; jobs ${jobs.n} (waiting ${jobs.waiting ?? 0}, stored ${jobs.stored ?? 0}); live memories from it ${memories.length}, born behind the delete's mark ${bornAfter}`);
}
console.log(`sessions with every use record deleted: ${marked}; with a session record left: ${recordLeft}; with job rows left: ${jobsLeft}; live memories born behind a delete's mark: ${after} in ${sessionsWithAfter} sessions`);
