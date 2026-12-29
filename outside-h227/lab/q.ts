// q.ts DB SQL: one read-only query of a copied store
import { Database } from "bun:sqlite";
const db = new Database(process.argv[2] as string, { readonly: true });
for (const row of db.query(process.argv[3] as string).all()) console.log(JSON.stringify(row));
