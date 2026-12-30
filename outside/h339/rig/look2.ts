// Seat h339: which rows of store.db hold a word, by table, with their key columns: bun look2.ts <root> <word>
import { Database } from "bun:sqlite";
import { S } from "./lib";
const [root = "sx", word = "zq1m22"] = process.argv.slice(2);
const store = new Database(`${S}/d/${root}/eidnara/context/store.db`, { readonly: true });
for (const t of store.query("SELECT name FROM sqlite_master WHERE type='table'").all() as Array<{ name: string }>) {
    const cols = (store.query(`PRAGMA table_info("${t.name}")`).all() as Array<{ name: string }>).map((c) => c.name);
    const where = cols.map((c) => `CAST("${c}" AS TEXT) LIKE ?1`).join(" OR ");
    const rows = store.query(`SELECT * FROM "${t.name}" WHERE ${where}`).all(`%${word}%`) as Array<Record<string, unknown>>;
    for (const r of rows) {
        const short: Record<string, string> = {};
        for (const [k, v] of Object.entries(r)) {
            const text = v instanceof Uint8Array ? Buffer.from(v).toString("utf8") : String(v);
            const at = text.indexOf(word);
            short[k] = at >= 0 ? `…${text.slice(Math.max(0, at - 90), at + 40)}…` : text.slice(0, 60);
        }
        console.log(t.name, JSON.stringify(short).slice(0, 900));
    }
}
