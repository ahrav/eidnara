// evidence.ts <data home> <digest>...: the Kernel's rows of evidence for each artifact digest, read on a copy of the
// store's file and its log (the daemon may run): evidence id, retention class, whether it is ended (the commit that
// invalidated it), its retain_until, and the pins that name it with their release times.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";

const [home, ...digests] = process.argv.slice(2) as string[];
const from = join(home, "eidnara/context/kernel");
const to = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "h573-kernel-"));
for (const name of ["kernel.sqlite", "kernel.sqlite-wal"]) if (existsSync(join(from, name))) copyFileSync(join(from, name), join(to, name));
const db = new Database(join(to, "kernel.sqlite"), { readonly: true });
const day = (ms: number | null): string => (ms === null ? "-" : new Date(ms).toISOString().slice(0, 16));
for (const digest of digests) {
    const rows = db
        .query(
            "SELECT e.evidence_id AS id, e.retention_class AS class, e.invalidated_commit_seq AS ended, c.recorded_at AS ended_at, e.retain_until AS retain_until, (SELECT COUNT(*) FROM capture_pin_refs r WHERE r.evidence_id=e.evidence_id) AS pins, (SELECT COUNT(*) FROM capture_pin_refs r LEFT JOIN capture_pins p ON p.capture_pin_id=r.capture_pin_id WHERE r.evidence_id=e.evidence_id AND COALESCE(r.released_at,p.released_at) IS NULL) AS pins_held, (SELECT MAX(COALESCE(r.released_at,p.released_at)) FROM capture_pin_refs r LEFT JOIN capture_pins p ON p.capture_pin_id=r.capture_pin_id WHERE r.evidence_id=e.evidence_id) AS last_release FROM evidence_meta e LEFT JOIN commit_log c ON c.commit_seq=e.invalidated_commit_seq WHERE e.artifact_digest=?1 ORDER BY e.rowid",
        )
        .all(digest) as Array<{ id: string; class: string; ended: number | null; ended_at: number | null; retain_until: number | null; pins: number; pins_held: number; last_release: number | null }>;
    console.log(`${digest.slice(0, 8)}: ${rows.length} evidence rows`);
    for (const row of rows) console.log(`  ${row.id.slice(0, 14)} class=${row.class} ended=${row.ended ?? "live"} at=${day(row.ended_at)} retain_until=${day(row.retain_until)} pins=${row.pins} held=${row.pins_held} last_release=${day(row.last_release)}`);
}
db.close();
rmSync(to, { recursive: true, force: true });
