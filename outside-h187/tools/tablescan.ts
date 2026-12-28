// tablescan.ts DB...: for each table of each SQLite file, the count of live rows that hold each made-up marker of seat
// h187 in any column (text, or a blob read as bytes). Opened read-only; a copy is scanned, never a store in use.
import { Database } from "bun:sqlite";

const MARKERS = "h187rulepi h187ruleoc h187waitpi h187waitoc h187tooloutpi h187tooloutoc h187filebodypi h187filebodyoc k4-notes-pi k4-notes-oc h187foldfirstoc h187foldoc0 h187notepi001 h187noteoc001 h187notedismpi002 h187notedismoc002 h187stalepi h187staleoc h187delruleoc h187delplainoc h187deltooloutoc h187delpromptoc h187delnoteoc h187delrulepi h187delplainpi h187laterpi h187lateroc".split(" ");
const decoder = new TextDecoder("latin1");
for (const file of process.argv.slice(2)) {
    const db = new Database(file, { readonly: true });
    const tables = (db.query("select name from sqlite_master where type='table' order by name").all() as { name: string }[]).map((row) => row.name);
    console.log(`## ${file}`);
    for (const table of tables) {
        let rows: Record<string, unknown>[];
        try {
            rows = db.query(`select * from "${table}"`).all() as Record<string, unknown>[];
        } catch (error) {
            console.log(`${table}: unreadable (${String(error).slice(0, 80)})`);
            continue;
        }
        const counts = new Map<string, number>();
        for (const row of rows) {
            const text = Object.values(row)
                .map((value) => (typeof value === "string" ? value : value instanceof Uint8Array ? decoder.decode(value) : ""))
                .join("\u0000");
            for (const marker of MARKERS) if (text.includes(marker)) counts.set(marker, (counts.get(marker) ?? 0) + 1);
        }
        const found = [...counts].map(([marker, n]) => `${marker}=${n}`).join(" ");
        if (process.env.ALL_TABLES || found) console.log(`${table} (${rows.length} rows): ${found}`);
    }
    db.close();
}
