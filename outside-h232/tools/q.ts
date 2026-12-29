// q.ts DB SQL: one read-only query, rows as JSON lines (blobs as latin1 text, cut)
import { Database } from "bun:sqlite";
const db = new Database(process.argv[2] as string, { readonly: true });
const dec = new TextDecoder("latin1");
for (const row of db.query(process.argv[3] as string).all() as Record<string, unknown>[]) {
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(row)) out[k] = v instanceof Uint8Array ? dec.decode(v).slice(0, Number(process.env.CUT ?? 100)) : typeof v === "string" ? v.slice(0, Number(process.env.CUT ?? 100)) : v;
    console.log(JSON.stringify(out));
}
