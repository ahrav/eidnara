// Seat h339: what the kernel's store under a data root holds of a made-up word: bun look.ts <root name> <word>
import { Database } from "bun:sqlite";
import { S } from "./lib";
const [root = "sm", word = "zq6a5"] = process.argv.slice(2);
const db = new Database(`${S}/d/${root}/eidnara/context/kernel/kernel.sqlite`, { readonly: true });
const rows = db.query("SELECT object_id, decision_kind, scope_id, created_commit_seq, invalidated_commit_seq, substr(CAST(decision_payload AS TEXT), 1, 420) AS payload FROM decisions WHERE CAST(decision_payload AS TEXT) LIKE ? ORDER BY created_commit_seq").all(`%${word}%`);
for (const r of rows) console.log(JSON.stringify(r));
console.log("rows", rows.length);
const store = new Database(`${S}/d/${root}/eidnara/context/store.db`, { readonly: true });
for (const t of store.query("SELECT name FROM sqlite_master WHERE type='table'").all() as Array<{ name: string }>) {
    const cols = (store.query(`PRAGMA table_info("${t.name}")`).all() as Array<{ name: string }>).map((c) => c.name);
    const where = cols.map((c) => `CAST("${c}" AS TEXT) LIKE ?1`).join(" OR ");
    const n = (store.query(`SELECT COUNT(*) AS n FROM "${t.name}" WHERE ${where}`).get(`%${word}%`) as { n: number }).n;
    if (n > 0) {
        console.log("store", t.name, n);
        if (t.name === "memory_capture_jobs") console.log(JSON.stringify(store.query(`SELECT * FROM memory_capture_jobs WHERE ${where}`).all(`%${word}%`)).slice(0, 1500));
    }
}
