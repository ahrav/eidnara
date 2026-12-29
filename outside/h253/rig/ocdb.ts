// Seat h253: what OpenCode's own database holds for one person, read from a copy. bun ocdb.ts <copy.db>
import { Database } from "bun:sqlite";
const db = new Database(process.argv[2] as string, { readonly: true });
const tables = db.query("select name from sqlite_master where type='table' order by name").all() as Array<{ name: string }>;
console.log("tables:", tables.map((t) => t.name).join(", "));
for (const t of tables) {
    const n = (db.query(`select count(*) as n from "${t.name}"`).get() as { n: number }).n;
    console.log(`${t.name}: ${n} rows`);
}
try {
    const sessions = db.query("select * from session").all() as Array<Record<string, unknown>>;
    for (const s of sessions) console.log("session:", JSON.stringify(s).slice(0, 420));
} catch (e) {
    console.log("no session table:", String(e));
}
