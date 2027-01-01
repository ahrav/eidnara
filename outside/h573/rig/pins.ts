// pins.ts <data home> <digest>: the capture pins of the evidence rows of an artifact digest, read on a copy of the Kernel's file and log.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
const [home, digest] = process.argv.slice(2) as string[];
const from = join(home, "eidnara/context/kernel");
const to = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "h573-pins-"));
for (const name of ["kernel.sqlite", "kernel.sqlite-wal"]) if (existsSync(join(from, name))) copyFileSync(join(from, name), join(to, name));
const db = new Database(join(to, "kernel.sqlite"), { readonly: true });
console.log((db.query("SELECT sql FROM sqlite_master WHERE name IN ('capture_pins','capture_pin_refs')").all() as Array<{ sql: string }>).map((r) => r.sql.replace(/\s+/g, " ").slice(0, 600)).join("\n"));
const rows = db.query("SELECT p.* FROM capture_pin_refs r JOIN capture_pins p ON p.capture_pin_id=r.capture_pin_id JOIN evidence_meta e ON e.evidence_id=r.evidence_id WHERE e.artifact_digest=?1").all(digest);
for (const row of rows) console.log(JSON.stringify(row).slice(0, 600));
db.close();
rmSync(to, { recursive: true, force: true });
