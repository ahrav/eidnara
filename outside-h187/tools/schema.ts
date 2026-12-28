// schema.ts DB: each table with its row count and columns (read-only)
import { Database } from "bun:sqlite";
const db = new Database(process.argv[2] as string, { readonly: true });
for (const { name } of db.query("select name from sqlite_master where type='table' order by name").all() as { name: string }[]) {
    let n = -1;
    try { n = (db.query(`select count(*) as n from "${name}"`).get() as { n: number }).n; } catch {}
    const cols = (db.query(`pragma table_info("${name}")`).all() as { name: string; type: string }[]).map((c) => `${c.name}:${c.type}`).join(", ");
    console.log(`${name} [${n}] ${cols}`);
}
for (const pragma of ["journal_mode", "auto_vacuum", "secure_delete", "freelist_count", "page_count", "page_size"]) console.log(pragma, JSON.stringify(db.query(`pragma ${pragma}`).get()));
