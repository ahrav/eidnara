// Seat h253: where OpenCode's database holds the typed rules of person o3 once Eidnara and its store are gone. Works on copies.
// bun ocleft.ts <person>
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, readFileSync, rmSync } from "node:fs";
import { RULES, WAITING } from "./words";
const S = "/data/tsw/tmp/h253.cpI0yr";
const p = process.argv[2] as string;
const src = `${S}/${p}/.local/share/opencode/opencode.db`;
const dst = `${S}/out/ocleft-${p}.db`;
for (const s of ["", "-wal"]) { rmSync(dst + s, { force: true }); if (existsSync(src + s)) copyFileSync(src + s, dst + s); }
rmSync(`${dst}-shm`, { force: true });
const count = (f: string): number => { if (!existsSync(f)) return 0; const b = readFileSync(f); let n = 0; for (const s of [...RULES, WAITING]) { const q = Buffer.from(s); for (let at = b.indexOf(q); at >= 0; at = b.indexOf(q, at + q.length)) n++; } return n; };
console.log(`${p} files as they stand: opencode.db ${count(dst)} typed sentences whole, -wal ${count(`${dst}-wal`)}`);
const db = new Database(dst);
const tables = (db.query("select name from sqlite_master where type='table'").all() as Array<{ name: string }>).map((t) => t.name);
let rows = 0;
for (const t of tables) {
    let n = 0; let extraction = 0;
    for (const row of db.query(`select * from "${t}"`).all() as Array<Record<string, unknown>>) {
        const text = JSON.stringify(row);
        for (const s of [...RULES, WAITING]) n += text.split(s).length - 1;
        if (/existing_memories|Extract durable project memory/.test(text)) extraction++;
    }
    rows += n;
    if (n > 0 || extraction > 0) console.log(`  rows of table ${t}: ${n} typed sentences whole; rows with an extraction prompt: ${extraction}`);
}
console.log(`  in rows that a reader of the database gets: ${rows}`);
db.exec("pragma wal_checkpoint(truncate)");
console.log(`  behind a checkpoint: opencode.db ${count(dst)}, -wal ${count(`${dst}-wal`)}`);
db.exec("vacuum"); db.exec("pragma wal_checkpoint(truncate)"); db.close();
console.log(`  behind VACUUM and a checkpoint: opencode.db ${count(dst)}, -wal ${count(`${dst}-wal`)}`);
for (const s of ["", "-wal", "-shm"]) rmSync(dst + s, { force: true });
