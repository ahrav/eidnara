import { Database } from "bun:sqlite";
const db = new Database(process.argv[2]!, { readonly: true });
db.run("PRAGMA busy_timeout = 5000");
for (const row of db.query(process.argv[3]!).all()) console.log(JSON.stringify(row, (_k, v) => (v instanceof Uint8Array ? `<${v.length}b ${Buffer.from(v).toString("latin1").slice(0, 300)}>` : v)).slice(0, Number(process.argv[4] ?? 600)));
