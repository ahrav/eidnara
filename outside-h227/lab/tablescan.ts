// tablescan.ts DB NEEDLE: the tables of a copied database whose live rows hold NEEDLE in a cell, with the row count
// (after seat h187's tool). The database is opened in a copy of its own, so that the evidence copy keeps its bytes.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { basename, join } from "node:path";
const [path, needle] = process.argv.slice(2) as [string, string];
const dir = mkdtempSync("/data/tsw/tmp/h227.VVhLF8/t/scan-");
for (const suffix of ["", "-wal", "-shm"]) if (existsSync(path + suffix)) spawnSync("cp", ["-a", path + suffix, join(dir, basename(path) + suffix)]);
const db = new Database(join(dir, basename(path)));
const found: string[] = [];
for (const { name } of db.query("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'").all() as { name: string }[]) {
    let count = 0;
    try {
        for (const row of db.query(`SELECT * FROM "${name}"`).iterate() as Iterable<Record<string, unknown>>) {
            if (Object.values(row).some((v) => (typeof v === "string" ? v.includes(needle) : v instanceof Uint8Array ? Buffer.from(v).includes(needle) : false))) count += 1;
        }
    } catch (error) {
        found.push(`${name}:unreadable(${String(error).slice(0, 40)})`);
        continue;
    }
    if (count > 0) found.push(`${name}:${count}`);
}
db.close();
rmSync(dir, { recursive: true, force: true });
console.log(found.length === 0 ? "no live row holds it" : found.join(", "));
