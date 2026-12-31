// Seat h482, after the seats h342 and h370: every row of the two SQLite stores of a data root as one JSON line each,
// read-only: bun dump.ts <root dir> <out file>
import { Database } from "bun:sqlite";
import { existsSync, writeFileSync } from "node:fs";
const [root, out] = process.argv.slice(2) as [string, string];
const lines: string[] = [];
for (const [short, file] of [["kernel", `${root}/eidnara/context/kernel/kernel.sqlite`], ["store", `${root}/eidnara/context/store.db`]] as const) {
    if (!existsSync(file)) continue;
    const db = new Database(file, { readonly: true });
    db.run("PRAGMA busy_timeout = 5000");
    const tables = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name").all();
    for (const { name } of tables) {
        let rows: Array<Record<string, unknown>> = [];
        try {
            rows = db.query<Record<string, unknown>, []>(`SELECT * FROM "${name}"`).all();
        } catch (error) {
            lines.push(JSON.stringify({ t: `${short}.${name}`, unread: String(error).slice(0, 120) }));
            continue;
        }
        for (const row of rows) {
            const plain: Record<string, unknown> = {};
            for (const [k, v] of Object.entries(row)) plain[k] = v instanceof Uint8Array ? { hex: Buffer.from(v).toString("hex"), text: Buffer.from(v).toString("latin1").replace(/[^\x20-\x7e]/g, ".") } : typeof v === "bigint" ? String(v) : v;
            lines.push(JSON.stringify({ t: `${short}.${name}`, r: plain }));
        }
    }
    db.close();
}
lines.sort();
writeFileSync(out, `${lines.join("\n")}\n`);
console.log(`${lines.length} rows -> ${out}`);
