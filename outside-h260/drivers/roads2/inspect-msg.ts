import { Database } from "bun:sqlite";
const [root, session, message] = process.argv.slice(2);
const kernel = new Database(`${root}/eidnara/context/kernel/kernel.sqlite`, { readonly: true });
const found: string[] = [];
for (const row of kernel.query("SELECT object_id, created_commit_seq created, invalidated_commit_seq ended, CAST(decision_payload AS TEXT) payload FROM decisions WHERE object_id LIKE 'mem%'").all() as { object_id: string; created: number; ended: number | null; payload: string }[]) {
    try {
        const rationale = JSON.parse(JSON.parse(row.payload).rationale);
        if (rationale.session === session && rationale.message === message) found.push(`${row.object_id} born@${row.created} ${row.ended === null ? "live" : "ended"}`);
    } catch {
        // plain rationale
    }
}
console.log(`memories of message ${message}: ${found.length}: ${found.join(", ")}`);
