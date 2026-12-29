// Seat h253: Eidnara's extraction prompts in OpenCode's database, counted by bytes on a copy: as it stands, and behind VACUUM. bun ocprompts.ts <person>...
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, readFileSync, rmSync } from "node:fs";
const S = "/data/tsw/tmp/h253.cpI0yr";
const MARKS = ["Extract durable project memory", "existing_memories", "zarquon"];
const c = (f: string): string => { if (!existsSync(f)) return "none"; const b = readFileSync(f); return MARKS.map((m) => { let n = 0; const q = Buffer.from(m); for (let at = b.indexOf(q); at >= 0; at = b.indexOf(q, at + q.length)) n++; return `${m}: ${n}`; }).join(", ") + ` (${b.length} bytes)`; };
for (const p of process.argv.slice(2)) {
    const src = `${S}/${p}/.local/share/opencode/opencode.db`; const dst = `${S}/out/ocp-${p}.db`;
    for (const s of ["", "-wal", "-shm"]) { rmSync(dst + s, { force: true }); if (s !== "-shm" && existsSync(src + s)) copyFileSync(src + s, dst + s); }
    console.log(p, "db ", c(dst)); console.log(p, "wal", c(`${dst}-wal`));
    const db = new Database(dst);
    const rows = (db.query("select name from sqlite_master where type='table'").all() as Array<{ name: string }>).map(({ name }) => ({ name, n: (db.query(`select * from "${name}"`).all() as unknown[]).filter((r) => MARKS.slice(0, 2).some((m) => JSON.stringify(r).includes(m))).length })).filter((x) => x.n > 0);
    console.log(p, "rows that hold a prompt:", JSON.stringify(rows), "sessions:", JSON.stringify(db.query("select count(*) n from session").get()));
    db.exec("vacuum"); db.exec("pragma wal_checkpoint(truncate)"); db.close();
    console.log(p, "behind VACUUM:", c(dst));
    for (const s of ["", "-wal", "-shm"]) rmSync(dst + s, { force: true });
}
