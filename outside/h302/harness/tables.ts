// Seat h302: the row count of every table of one SQLite file, read-only.
import { Database } from "bun:sqlite";
const db = new Database(process.argv[2] as string, { readonly: true });
const names = db.query("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").all() as Array<{ name: string }>;
const out: Record<string, number> = {};
for (const { name } of names) {
    try {
        out[name] = (db.query(`SELECT COUNT(*) AS n FROM "${name}"`).get() as { n: number }).n;
    } catch {
        out[name] = -1;
    }
}
console.log(JSON.stringify(Object.fromEntries(Object.entries(out).filter(([, n]) => n !== 0))));
