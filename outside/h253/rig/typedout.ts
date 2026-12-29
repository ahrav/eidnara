// Seat h253: in which tables of Eidnara's store do the lines stand that were typed while Eidnara was out. bun typedout.ts <person>...
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, rmSync } from "node:fs";
const S = "/data/tsw/tmp/h253.cpI0yr";
const LINES = ["Let us go on with the shop importer.", "And now the next step of the importer.", "One step further."];
for (const p of process.argv.slice(2)) {
    const src = `${S}/${p}/.local/share/eidnara/context/store.db`; const dst = `${S}/out/typedout-${p}.db`;
    for (const s of ["", "-wal"]) { rmSync(dst + s, { force: true }); if (existsSync(src + s)) copyFileSync(src + s, dst + s); }
    const db = new Database(dst);
    for (const { name } of db.query("select name from sqlite_master where type='table'").all() as Array<{ name: string }>) {
        let rows: Array<Record<string, unknown>> = [];
        try { rows = db.query(`select * from "${name}"`).all() as Array<Record<string, unknown>>; } catch { continue; }
        const text = rows.map((r) => Object.values(r).map((v) => (v instanceof Uint8Array ? Buffer.from(v).toString("latin1") : String(v))).join(" ")).join("\n");
        const n = LINES.map((l) => text.split(l).length - 1);
        if (n.some((x) => x > 0)) console.log(p, name, `${rows.length} rows:`, LINES.map((l, i) => `"${l}" ${n[i]}`).join(", "));
    }
    db.close(); for (const s of ["", "-wal", "-shm"]) rmSync(dst + s, { force: true });
}
