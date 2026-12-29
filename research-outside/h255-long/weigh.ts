// Seat h255: bun weigh.ts STORE.db OUTDIR: what a store weighs packed, and packed without its folded text and without
// receipts that the ideas of seat h203 leave out. It works on copies; the store itself is opened to read alone.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
const [store, out] = process.argv.slice(2) as [string, string];
mkdirSync(out, { recursive: true });
const at = (name: string): string => join(out, `${name}.db`);
for (const name of ["packed", "text", "ideas", "all"]) if (existsSync(at(name))) rmSync(at(name));
const source = new Database(store, { readonly: true });
source.run("PRAGMA busy_timeout = 20000");
source.run(`VACUUM INTO '${at("packed")}'`);
source.close();
const mega = (name: string): string => `${(statSync(at(name)).size / 1e6).toFixed(2)} MB`;
const work = (name: string, statements: string[]): void => {
    copyFileSync(at("packed"), at(name));
    const db = new Database(at(name));
    db.run("PRAGMA foreign_keys = OFF");
    for (const statement of statements) db.run(statement);
    db.run("VACUUM");
    db.close();
};
const packed = new Database(at("packed"), { readonly: true });
const one = (sql: string): Record<string, number> => packed.query<Record<string, number>, []>(sql).get() ?? {};
const tags = one("SELECT count(*) AS n, sum(length(source_bytes)) AS bytes, max(tag_number) AS last FROM tags");
const first = Number(tags.last) - 200;
console.log(`file ${(statSync(store).size / 1e6).toFixed(2)} MB; packed ${mega("packed")}; ${tags.n} numbered blocks with ${(Number(tags.bytes) / 1e6).toFixed(2)} MB of text; receipts ${one("SELECT count(*) AS n FROM field_scans").n}`);
packed.close();
const unowned = ["DELETE FROM field_scans WHERE scan_id NOT IN (SELECT scan_id FROM scan_owner_copies)", "DELETE FROM scan_batches WHERE scan_batch_id NOT IN (SELECT scan_batch_id FROM field_scans)"];
const text = `UPDATE tags SET source_bytes = X'' WHERE tag_number < ${first} AND token_count > 0`;
work("text", [text]);
console.log(`without the text of all but the newest 200 blocks: ${mega("text")}`);
const settled = "DELETE FROM scan_owner_copies WHERE owner_kind = 'transform_diagnostics' AND field_id = 'session_id'";
work("ideas", [settled, "DELETE FROM scan_owner_copies WHERE field_id = 'tag_kind'", ...unowned]);
console.log(`without the receipts of a settled pass and of a block's kind (h203): ${mega("ideas")}`);
work("all", [text, settled, "DELETE FROM scan_owner_copies WHERE field_id IN ('tag_kind', 'tag_block_id', 'tag_source_bytes')", ...unowned]);
console.log(`without that text, those receipts and every receipt of a numbered block: ${mega("all")}`);
