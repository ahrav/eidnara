// ended-at.ts <data home> <digest>: the wall time (UTC, to the millisecond) of the commit that ended each evidence row of a digest, with the commit's producer and the kind that leads its operation key.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
const [home, digest] = process.argv.slice(2) as string[];
const from = join(home, "eidnara/context/kernel");
const to = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "h573-ended-"));
for (const name of ["kernel.sqlite", "kernel.sqlite-wal"]) if (existsSync(join(from, name))) copyFileSync(join(from, name), join(to, name));
const db = new Database(join(to, "kernel.sqlite"), { readonly: true });
const columns = (db.query("PRAGMA table_info(commit_log)").all() as Array<{ name: string }>).map((c) => c.name);
const rows = db.query("SELECT e.evidence_id AS id, c.* FROM evidence_meta e JOIN commit_log c ON c.commit_seq=e.invalidated_commit_seq WHERE e.artifact_digest=?1").all(digest) as Array<Record<string, unknown>>;
for (const row of rows) console.log(`${String(row.id).slice(0, 14)} ended by commit ${row.commit_seq} at ${new Date(Number(row.recorded_at)).toISOString().slice(11, 23)} ${columns.filter((c) => /producer|operation|cause|actor/.test(c)).map((c) => `${c}=${String(row[c]).slice(0, 48)}`).join(" ")}`);
db.close();
rmSync(to, { recursive: true, force: true });
