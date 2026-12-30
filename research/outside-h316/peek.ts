import { Database } from "bun:sqlite";
const db = new Database(process.argv[2]!, { readonly: true });
for (const { name, sql } of db.query<{ name: string; sql: string }, []>("SELECT name, sql FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'").all()) {
    const n = db.query<{ c: number }, []>(`SELECT count(*) AS c FROM "${name}"`).get()?.c;
    console.log(`${name}: ${n} rows`);
    if (process.argv[3] === name) {
        console.log(sql);
        for (const row of db.query(`SELECT * FROM "${name}" LIMIT ${process.argv[4] ?? 3}`).all()) console.log(JSON.stringify(row, (_k, v) => (v instanceof Uint8Array ? `<${v.length} bytes ${Buffer.from(v).toString("latin1").slice(0, 200)}>` : v)).slice(0, 1500));
    }
}
