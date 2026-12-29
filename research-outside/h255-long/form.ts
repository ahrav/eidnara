import { Database } from "bun:sqlite";
import { copyFileSync, statSync } from "node:fs";
// The tags of a finished store, minted again a fold at a time: 60 rows a fold, the tail 200 rows long, by each form of the write.
const [store, out] = process.argv.slice(2) as [string, string];
const source = new Database(store, { readonly: true });
const all = source.query("SELECT * FROM tags ORDER BY session_id, tag_number").all() as any[];
const ddl = (source.query("SELECT sql FROM sqlite_master WHERE name = 'tags'").get() as any).sql as string;
for (const [name, sql] of [
    ["kept", ""],
    ["update", "UPDATE tags SET source_bytes = X'' WHERE session_id = ?1 AND tag_number < ?2 AND token_count > 0 AND source_bytes <> X''"],
    ["replace", "INSERT OR REPLACE INTO tags SELECT session_id, tag_number, block_id, kind, token_count, created_at_ms, X'' FROM tags WHERE session_id = ?1 AND tag_number < ?2 AND token_count > 0 AND source_bytes <> X''"],
] as const) {
    const path = `${out}/form-${name}.db`;
    const db = new Database(path, { create: true });
    db.run("PRAGMA secure_delete = ON");
    db.run("DROP TABLE IF EXISTS tags");
    db.run(ddl);
    const put = db.prepare("INSERT INTO tags VALUES (?,?,?,?,?,?,?)");
    let ms = 0;
    let n = 0;
    for (const row of all) {
        put.run(row.session_id, row.tag_number, row.block_id, row.kind, row.token_count, row.created_at_ms, row.source_bytes.length ? row.source_bytes : new Uint8Array(row.token_count * 3));
        n += 1;
        if (sql && n % 60 === 0) {
            const t = performance.now();
            db.prepare(sql).run(row.session_id, row.tag_number - 200);
            ms += performance.now() - t;
        }
    }
    const pages = (db.query("PRAGMA page_count").get() as any).page_count;
    const free = (db.query("PRAGMA freelist_count").get() as any).freelist_count;
    db.close();
    console.log(name, "rows", n, "file", (statSync(path).size / 1e6).toFixed(2), "MB, pages", pages, "free", free, "ms a fold", (ms / Math.max(1, Math.floor(n / 60))).toFixed(2));
}
