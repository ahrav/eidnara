// h276 rig: the rows of one session in the store's tags table. usage: bun tags.ts STORE.db SESSION
import { Database } from "bun:sqlite";
const [path, session] = process.argv.slice(2) as [string, string];
const db = new Database(path, { readonly: true });
const cols = db.query<{ name: string }, []>(`PRAGMA table_info("tags")`).all().map((c) => c.name);
console.log("columns:", cols.join(","));
const rows = db.query<Record<string, unknown>, [string]>(`SELECT * FROM tags WHERE session_id = ?1 ORDER BY rowid`).all(session);
for (const r of rows) {
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(r)) {
        if (v instanceof Uint8Array) out[k] = Buffer.from(v).toString("utf8").slice(0, 160);
        else if (typeof v === "string") out[k] = v.slice(0, 160);
        else out[k] = v;
    }
    console.log(JSON.stringify(out));
}
