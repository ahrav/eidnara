// h276 rig: rows that hold a text, by table, in each SQLite file under a root (read-only). usage: bun rows.ts ROOT TEXT [show]
import { Database } from "bun:sqlite";
import { closeSync, openSync, readdirSync, readSync } from "node:fs";
import { join, relative } from "node:path";
const [root, text, show] = process.argv.slice(2) as [string, string, string | undefined];
const magic = "SQLite format 3\0";
const files = readdirSync(root, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e) => join(e.parentPath, e.name))
    .filter((p) => {
        const head = Buffer.alloc(magic.length);
        const f = openSync(p, "r");
        try { readSync(f, head, 0, head.length, 0); } finally { closeSync(f); }
        return head.toString("latin1") === magic;
    });
let total = 0;
for (const path of files) {
    const db = new Database(path, { readonly: true });
    try {
        db.run("PRAGMA busy_timeout = 5000");
        const tables = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'").all();
        for (const { name } of tables) {
            const table = `"${name.replaceAll('"', '""')}"`;
            try {
                const columns = db.query<{ name: string }, []>(`PRAGMA table_info(${table})`).all().map((c) => c.name);
                for (const column of columns) {
                    const col = `"${column.replaceAll('"', '""')}"`;
                    const n = db.query<{ n: number }, [Uint8Array]>(`SELECT count(*) AS n FROM ${table} WHERE instr(CAST(${col} AS BLOB), ?1) > 0`).get(Buffer.from(text))?.n ?? 0;
                    if (n > 0) {
                        total += n;
                        console.log(`${relative(root, path)} ${name}.${column}: ${n} row(s)`);
                        if (show) {
                            const row = db.query<Record<string, unknown>, [Uint8Array]>(`SELECT substr(CAST(${col} AS TEXT), 1, 700) AS value FROM ${table} WHERE instr(CAST(${col} AS BLOB), ?1) > 0 LIMIT 1`).get(Buffer.from(text));
                            console.log(`   ${String(row?.value).replaceAll("\n", " ").slice(0, 700)}`);
                        }
                    }
                }
            } catch (error) {
                console.log(`${relative(root, path)} ${name}: not read (${String(error).slice(0, 80)})`);
            }
        }
    } finally { db.close(); }
}
console.log(`rows with ${text}: ${total}`);
