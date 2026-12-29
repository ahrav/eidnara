// watch-captures.ts DATA_ROOT SECONDS: every 15 s, through a read-only connection, how many captured sources of the
// Kernel store are due, how many the sweep has retired, and how many a live hold pins.
import { Database } from "bun:sqlite";
import { join } from "node:path";
const [root, seconds] = [process.argv[2] as string, Number(process.argv[3])];
const started = Date.now();
while (Date.now() - started <= seconds * 1000) {
    const db = new Database(join(root, "eidnara/context/kernel/kernel.sqlite"), { readonly: true });
    const now = Date.now();
    const row = db
        .query(
            `select count(*) captures, sum(e.retain_until <= ${now}) due, sum(r.invalidated_commit_seq is not null) retired,
             (select count(*) from capture_pins where released_at is null and purge_degraded_at is null and (expires_at is null or expires_at > ${now})) live_holds,
             (select count(distinct f.evidence_id) from capture_pin_refs f join capture_pins p on p.capture_pin_id = f.capture_pin_id
               where f.released_at is null and p.released_at is null and p.purge_degraded_at is null and (p.expires_at is null or p.expires_at > ${now})) pinned
             from evidence_meta e join object_registry r on r.object_id = e.object_id where e.retention_class = 'harness_capture'`,
        )
        .get();
    db.close();
    console.log(`${Math.round((Date.now() - started) / 1000)}s ${JSON.stringify(row)}`);
    await Bun.sleep(15_000);
}
