// cells.ts <sqlite file> <needle>...: on a copy of the file and its log (the daemon may run), each table and column whose cells hold a needle
// as text or as bytes, with the count of rows. A virtual table that this build of SQLite cannot read is named and passed over.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { basename, dirname, join } from "node:path";
const [file, ...needles] = process.argv.slice(2) as string[];
const to = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "h573-cells-"));
for (const suffix of ["", "-wal"]) if (existsSync(file + suffix)) copyFileSync(file + suffix, join(to, basename(file) + suffix));
const db = new Database(join(to, basename(file)), { readonly: true });
const tables = (db.query("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").all() as Array<{ name: string }>).map((r) => r.name);
for (const needle of needles) {
    let total = 0;
    for (const table of tables) {
        let columns: string[];
        try {
            columns = (db.query(`PRAGMA table_info("${table}")`).all() as Array<{ name: string }>).map((c) => c.name);
        } catch {
            continue;
        }
        for (const column of columns) {
            try {
                const n = (db.query(`SELECT COUNT(*) AS n FROM "${table}" WHERE instr(CAST("${column}" AS BLOB), CAST(?1 AS BLOB)) > 0`).get(needle) as { n: number }).n;
                if (n > 0) {
                    console.log(`${needle.slice(0, 24)}\t${basename(dirname(file))}/${basename(file)}\t${table}.${column}\t${n} rows`);
                    total += n;
                }
            } catch (error) {
                if (column === columns[0]) console.log(`${needle.slice(0, 24)}\t${table}\tnot read: ${String(error).slice(0, 80)}`);
            }
        }
    }
    if (total === 0) console.log(`${needle.slice(0, 24)}\t${basename(file)}\tno cell`);
}
db.close();
rmSync(to, { recursive: true, force: true });
