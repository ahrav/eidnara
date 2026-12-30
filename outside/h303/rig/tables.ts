// Seat h303: which tables of a SQLite store hold a word. bun tables.ts <person> <store: memory|kernel|opencode> <word> [groupColumn]
// Works on a copy of the file and its log, so the daemon's store is not opened. Prints table.column: rows that hold the word.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h303.0aRkP9";
const [person, store, word, group] = process.argv.slice(2) as [string, string, string, string | undefined];
const share = `${S}/${person}/.local/share`;
const source = store === "memory" ? `${share}/eidnara/context/store.db` : store === "kernel" ? `${share}/eidnara/context/kernel/kernel.sqlite` : `${share}/opencode/opencode.db`;
const dir = mkdtempSync(join(S, "t", "tables-"));
const copy = join(dir, "copy.db");
copyFileSync(source, copy);
for (const ext of ["-wal", "-shm"]) if (existsSync(source + ext)) copyFileSync(source + ext, copy + ext);
const db = new Database(copy);
const tables = (db.query("select name from sqlite_master where type='table' and name not like 'sqlite_%'").all() as Array<{ name: string }>).map((t) => t.name);
let total = 0;
for (const table of tables) {
    let columns: Array<{ name: string }>;
    try {
        columns = db.query(`pragma table_info("${table}")`).all() as Array<{ name: string }>;
    } catch {
        continue;
    }
    for (const column of columns) {
        let rows = 0;
        try {
            rows = (db.query(`select count(*) as n from "${table}" where instr(cast("${column.name}" as blob), cast(?1 as blob)) > 0`).get(word) as { n: number }).n;
        } catch {
            continue;
        }
        if (rows === 0) continue;
        total += rows;
        let by = "";
        const g = group && columns.some((c) => c.name === group) ? group : columns.find((c) => /^(session_id|session|sessionID|source_session)$/i.test(c.name))?.name;
        if (g) {
            const groups = db.query(`select "${g}" as g, count(*) as n from "${table}" where instr(cast("${column.name}" as blob), cast(?1 as blob)) > 0 group by 1 order by 2 desc`).all(word) as Array<{ g: unknown; n: number }>;
            by = ` by ${g}: ${groups.map((x) => `${String(x.g).slice(0, 30)}=${x.n}`).join(", ")}`;
        }
        console.log(`${table}.${column.name}: ${rows} rows${by}`);
    }
}
console.log(`total rows that hold ${word}: ${total}; tables: ${tables.length}`);
db.close();
rmSync(dir, { recursive: true, force: true });
