// Dumps each store's tables with their keys: one JSON object a table.
import { DatabaseSync } from "node:sqlite";
const [, , file, label] = process.argv;
const db = new DatabaseSync(file, { readOnly: true });
const version = db.prepare("select sqlite_version() v").get().v;
const tables = db.prepare("select name, sql from sqlite_master where type='table' order by name").all();
for (const t of tables) {
  const cols = db.prepare(`select name, type, pk, "notnull" nn from pragma_table_xinfo('${t.name}') order by cid`).all();
  const pk = cols.filter((c) => c.pk > 0).sort((a, b) => a.pk - b.pk).map((c) => c.name);
  const indexes = db.prepare(`select name, "unique" u, origin, partial from pragma_index_list('${t.name}')`).all();
  const uniques = [];
  const plain = [];
  for (const ix of indexes) {
    const icols = db.prepare(`select name from pragma_index_info('${ix.name}') order by seqno`).all().map((c) => c.name ?? "<expr>");
    (ix.u ? uniques : plain).push({ name: ix.name, origin: ix.origin, partial: !!ix.partial, cols: icols });
  }
  console.log(JSON.stringify({ store: label, sqlite: version, table: t.name, cols: cols.map((c) => c.name), pk, uniques, plain,
    without_rowid: /WITHOUT\s+ROWID/i.test(t.sql ?? ""), autoincrement: /AUTOINCREMENT/i.test(t.sql ?? "") }));
}
