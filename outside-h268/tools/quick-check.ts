// quick-check.ts FILE...: SQLite's own `PRAGMA quick_check` and `PRAGMA integrity_check` on a copy of each file (a
// copy, so that no log is left beside a stopped store), with the time each takes: what a look at the store at its
// open would cost and what it would find.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdtempSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";

const scratch = mkdtempSync("/data/tsw/tmp/h268.CwYOBU/qc-");
for (const file of process.argv.slice(2)) {
    const copy = join(scratch, "db.sqlite");
    copyFileSync(file, copy);
    if (existsSync(`${file}-wal`)) copyFileSync(`${file}-wal`, `${copy}-wal`);
    const out: string[] = [`${file.replace("/data/tsw/tmp/h268.CwYOBU/", "")} (${statSync(file).size} bytes)`];
    for (const pragma of ["quick_check", "integrity_check", "quick_check", "integrity_check"]) {
        const started = performance.now();
        let answer: string;
        try {
            const db = new Database(copy, { readonly: true });
            const rows = db.query(`PRAGMA ${pragma}`).all() as Array<Record<string, unknown>>;
            answer = rows.map((row) => String(Object.values(row)[0])).join(" | ").slice(0, 160);
            db.close();
        } catch (error) {
            answer = `error: ${String(error).slice(0, 160)}`;
        }
        out.push(`${pragma}: ${(performance.now() - started).toFixed(1)} ms: ${answer}`);
    }
    console.log(out.join("\n  "));
    for (const suffix of ["", "-wal", "-shm"]) rmSync(`${copy}${suffix}`, { force: true });
}
rmSync(scratch, { recursive: true, force: true });
