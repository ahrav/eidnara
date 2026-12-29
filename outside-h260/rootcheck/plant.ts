// plant.ts: one planted break for each rule of rootcheck.ts, to show that each rule can fail (seat h260).
//
//   bun plant.ts OUT.jsonl BASE_K BASE_H BASE_W [RULE,...]
//
// For each rule it copies a base root (the stores, the object files, the search families and the small files; not the
// installed payload), plants one break by a direct edit of the copy (SQL with the copy's triggers dropped, or a file
// written, changed or removed), runs the checker on the copy and compares the rule's count with the count on the
// untouched base. A plant passes where the count rose. Nothing of a base root is changed.
// BASE_K is a root of the kill runs behind a clean stop (search admitted, corrections, deleted sessions, waiting
// capture jobs); BASE_H a root with capture jobs that were stored through a model (receipts, statements, citations);
// BASE_W the scripted week's root.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [out, baseK, baseH, baseW, onlyArg] = process.argv.slice(2);
if (!out || !baseK || !baseH || !baseW) {
    console.error("usage: bun plant.ts OUT.jsonl BASE_K BASE_H BASE_W [RULE,...]");
    process.exit(2);
}
const only = onlyArg ? new Set(onlyArg.split(",")) : undefined;
const bases: Record<string, string> = { K: baseK, H: baseH, W: baseW };
const scratch = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "plant-"));
const checker = join(import.meta.dir, "rootcheck.ts");

interface Counts {
    [rule: string]: number;
}
function check(root: string): Counts {
    const run = spawnSync("bun", [checker, root, "--json"], { encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
    const line = run.stdout.trim().split("\n").pop() ?? "";
    const parsed = JSON.parse(line) as { results: { rule: string; bad: number }[] };
    return Object.fromEntries(parsed.results.map((result) => [result.rule, result.bad]));
}

/** A copy of what the checker reads of a base root. */
function copyBase(base: string, name: string): string {
    const target = join(scratch, name);
    mkdirSync(join(target, "eidnara", "lifecycle"), { recursive: true });
    spawnSync("cp", ["-a", join(base, "eidnara", "context"), join(target, "eidnara", "context")]);
    for (const file of ["search-profile.json"]) {
        if (existsSync(join(base, "eidnara", "lifecycle", file))) spawnSync("cp", ["-a", join(base, "eidnara", "lifecycle", file), join(target, "eidnara", "lifecycle", file)]);
    }
    if (existsSync(join(base, "search-families"))) spawnSync("cp", ["-a", join(base, "search-families"), join(target, "search-families")]);
    if (existsSync(join(base, "search-lifecycle"))) spawnSync("cp", ["-a", join(base, "search-lifecycle"), join(target, "search-lifecycle")]);
    return target;
}

interface Root {
    dir: string;
    context: string;
    kernelDir: string;
    kernel(): Database;
    store(): Database;
    search(): Database;
    searchDir(): string;
}
/** Opens a store of the copy for the edit, with foreign keys off and every trigger of the copy dropped. */
function open(path: string): Database {
    const db = new Database(path);
    db.run("PRAGMA foreign_keys=OFF");
    for (const { name } of db.query("SELECT name FROM sqlite_master WHERE type='trigger'").all() as { name: string }[]) db.run(`DROP TRIGGER "${name}"`);
    return db;
}
function rootOf(dir: string): Root {
    const context = join(dir, "eidnara", "context");
    const kernelDir = join(context, "kernel");
    const searchDir = (): string => {
        const profile = JSON.parse(readFileSync(join(dir, "eidnara", "lifecycle", "search-profile.json"), "utf8"));
        return join(dir, "search-families", profile.current, "search");
    };
    return {
        dir,
        context,
        kernelDir,
        kernel: () => open(join(kernelDir, "kernel.sqlite")),
        store: () => open(join(context, "store.db")),
        search: () => open(join(searchDir(), "search.sqlite")),
        searchDir,
    };
}
const get = <T = Record<string, unknown>>(db: Database, sql: string, ...params: unknown[]): T => {
    const row = db.query(sql).get(...(params as never[])) as T | null;
    if (row === null) throw new Error(`the base holds nothing for: ${sql.slice(0, 90)}`);
    return row;
};
const all = <T = Record<string, unknown>>(db: Database, sql: string, ...params: unknown[]): T[] => db.query(sql).all(...(params as never[])) as T[];
const tipOf = (db: Database): number => get<{ tip: number }>(db, "SELECT MAX(commit_seq) tip FROM commit_log").tip;
const objectPath = (root: Root, digest: string): string => join(root.kernelDir, "artifacts", "objects", digest.slice(0, 2), digest.slice(2));
/** Ends an object in the registry and in its kind's table at the tip. */
function end(db: Database, table: string, objectId: string): void {
    const tip = tipOf(db);
    db.run(`UPDATE ${table} SET invalidated_commit_seq=? WHERE object_id=?`, [tip, objectId]);
    db.run("UPDATE object_registry SET invalidated_commit_seq=? WHERE object_id=?", [tip, objectId]);
}
/** Makes an ended object live again in the registry and in its kind's table. */
function revive(db: Database, table: string, objectId: string): void {
    db.run(`UPDATE ${table} SET invalidated_commit_seq=NULL WHERE object_id=?`, [objectId]);
    db.run("UPDATE object_registry SET invalidated_commit_seq=NULL WHERE object_id=?", [objectId]);
}
interface Descriptor {
    object_id: string;
    class: string;
    memory: string | undefined;
    session: string | undefined;
    project: string | undefined;
    harness: string | undefined;
    occurrence: string | undefined;
    created: number;
    invalidated: number | null;
}
/** The source descriptors of the kernel copy, read from the observations' payloads. */
function descriptors(db: Database): Descriptor[] {
    const list: Descriptor[] = [];
    for (const row of all<{ object_id: string; payload: string; created: number; invalidated: number | null }>(
        db,
        "SELECT object_id, CAST(observation_payload AS TEXT) payload, created_commit_seq created, invalidated_commit_seq invalidated FROM observations",
    )) {
        try {
            const detail = JSON.parse(JSON.parse(row.payload).detail);
            const identity = new Map<string, string>(detail.identity);
            list.push({
                object_id: row.object_id,
                class: detail.class,
                memory: identity.get("decision_object_id") ?? identity.get("object_id"),
                session: identity.get("session_id"),
                project: identity.get("project_id"),
                harness: identity.get("harness"),
                occurrence: detail.occurrence_id,
                created: row.created,
                invalidated: row.invalidated,
            });
        } catch {
            // an observation that is no source descriptor
        }
    }
    return list;
}

interface Plant {
    rule: string;
    base: "K" | "H" | "W";
    what: string;
    apply(root: Root): void;
}
const ZEROS = "0".repeat(64);
const plants: Plant[] = [
    {
        rule: "K01", base: "K", what: "one commit taken out of the middle of the commit log",
        apply: (root) => { const db = root.kernel(); db.run("DELETE FROM commit_log WHERE commit_seq=(SELECT MAX(commit_seq)/2 FROM commit_log)"); db.close(); },
    },
    {
        rule: "K02", base: "K", what: "the record of acknowledged commits names the tip plus five in both slots",
        apply: (root) => {
            const db = root.kernel(); const tip = BigInt(tipOf(db) + 5); db.close();
            const bytes = Buffer.alloc(32);
            for (const slot of [0, 16]) { bytes.writeBigUInt64LE(tip, slot); bytes.writeBigUInt64LE(tip ^ 0xffff_ffff_ffff_ffffn, slot + 8); }
            writeFileSync(join(root.kernelDir, "acknowledged-commits"), bytes);
        },
    },
    {
        rule: "K03", base: "K", what: "a memory row names an evidence row that does not exist (a broken foreign key)",
        apply: (root) => { const db = root.kernel(); db.run("UPDATE decisions SET evidence_id='srcev:planted-missing' WHERE object_id=(SELECT object_id FROM decisions LIMIT 1)"); db.close(); },
    },
    {
        rule: "K04", base: "K", what: "a live memory's row removed from `decisions`, its registry row left",
        apply: (root) => { const db = root.kernel(); db.run("DELETE FROM decisions WHERE object_id=(SELECT object_id FROM decisions WHERE invalidated_commit_seq IS NULL LIMIT 1)"); db.close(); },
    },
    {
        rule: "K05", base: "K", what: "a live memory given a successor without its end (two live heads)",
        apply: (root) => {
            const db = root.kernel();
            const pair = all<{ object_id: string }>(db, "SELECT object_id FROM object_registry WHERE object_kind='decision' AND invalidated_commit_seq IS NULL AND superseded_by IS NULL ORDER BY object_id LIMIT 2");
            for (const table of ["object_registry", "decisions"]) db.run(`UPDATE ${table} SET superseded_by=? WHERE object_id=?`, [pair[1].object_id, pair[0].object_id]);
            db.close();
        },
    },
    {
        rule: "K06", base: "K", what: "the change event of one object's birth removed",
        apply: (root) => { const db = root.kernel(); db.run("DELETE FROM change_event WHERE rowid=(SELECT e.rowid FROM change_event e JOIN object_registry r ON r.object_id=e.object_id AND r.created_commit_seq=e.commit_seq LIMIT 1)"); db.close(); },
    },
    {
        rule: "K07", base: "K", what: "the object file of a live evidence row removed",
        apply: (root) => {
            const db = root.kernel();
            const digest = all<{ artifact_digest: string }>(db, "SELECT artifact_digest FROM evidence_meta WHERE invalidated_commit_seq IS NULL").map((row) => row.artifact_digest).find((value) => existsSync(objectPath(root, value)));
            db.close();
            if (!digest) throw new Error("no live evidence with a file");
            rmSync(objectPath(root, digest));
        },
    },
    {
        rule: "K08", base: "K", what: "one byte of an object file changed",
        apply: (root) => {
            const shard = join(root.kernelDir, "artifacts", "objects", readdirSync(join(root.kernelDir, "artifacts", "objects"))[0]);
            const file = join(shard, readdirSync(shard)[0]);
            const bytes = readFileSync(file); bytes[0] ^= 0x01; writeFileSync(file, bytes);
        },
    },
    {
        rule: "K09", base: "K", what: "an object file that no evidence row names, under its own digest",
        apply: (root) => {
            const bytes = Buffer.from("h260 planted object that no row names\n");
            const digest = createHash("sha256").update(bytes).digest("hex");
            mkdirSync(join(root.kernelDir, "artifacts", "objects", digest.slice(0, 2)), { recursive: true });
            writeFileSync(objectPath(root, digest), bytes);
        },
    },
    {
        rule: "K10", base: "K", what: "the store's newest commit stamped 40 days later, so that files of ended evidence are overdue for the collector",
        apply: (root) => { const db = root.kernel(); db.run("UPDATE commit_log SET recorded_at=recorded_at+40*86400000 WHERE commit_seq=(SELECT MAX(commit_seq) FROM commit_log)"); db.close(); },
    },
    {
        rule: "K11", base: "K", what: "a purge tombstone for a digest whose file and live evidence row stand",
        apply: (root) => {
            const db = root.kernel();
            const row = all<{ artifact_digest: string; artifact_reference: string }>(db, "SELECT artifact_digest, artifact_reference FROM evidence_meta WHERE invalidated_commit_seq IS NULL").find((candidate) => existsSync(objectPath(root, candidate.artifact_digest)));
            if (!row) throw new Error("no live evidence with a file");
            db.run("INSERT INTO artifact_purge_tombstones(artifact_digest,artifact_reference,operator_id,reason,purged_at,commit_seq) VALUES(?,?,'planted','planted',0,?)", [row.artifact_digest, row.artifact_reference, tipOf(db)]);
            db.close();
        },
    },
    {
        rule: "K12", base: "K", what: "a file left in `artifacts/tmp`",
        apply: (root) => { mkdirSync(join(root.kernelDir, "artifacts", "tmp"), { recursive: true }); writeFileSync(join(root.kernelDir, "artifacts", "tmp", "planted.tmp"), "x"); },
    },
    {
        rule: "K13", base: "K", what: "the one live descriptor of a never-expiring evidence row ended, the evidence row left live",
        apply: (root) => {
            const db = root.kernel();
            const tip = tipOf(db);
            const row = get<{ evidence_id: string }>(db,
                `SELECT e.evidence_id FROM evidence_meta e WHERE e.invalidated_commit_seq IS NULL AND e.retain_until IS NULL
                   AND (SELECT COUNT(*) FROM observations o WHERE o.evidence_id=e.evidence_id AND o.invalidated_commit_seq IS NULL AND o.created_commit_seq<?1)=1
                   AND NOT EXISTS(SELECT 1 FROM decisions d WHERE d.evidence_id=e.evidence_id)
                   AND NOT EXISTS(SELECT 1 FROM decision_events v WHERE v.evidence_id=e.evidence_id)
                   AND NOT EXISTS(SELECT 1 FROM admission_decisions a JOIN object_registry s ON s.object_id=a.subject_object_id
                                   WHERE a.evidence_id=e.evidence_id AND s.object_kind<>'observation')
                   AND NOT EXISTS(SELECT 1 FROM capture_pin_refs p WHERE p.evidence_id=e.evidence_id) LIMIT 1`, tip);
            for (const { object_id } of all<{ object_id: string }>(db, "SELECT object_id FROM observations WHERE evidence_id=? AND invalidated_commit_seq IS NULL", row.evidence_id)) end(db, "observations", object_id);
            db.close();
        },
    },
    {
        rule: "K14", base: "H", what: "the evidence that a live memory cites ended",
        apply: (root) => {
            const db = root.kernel();
            let cited: string | undefined;
            for (const row of all<{ payload: string }>(db, "SELECT CAST(decision_payload AS TEXT) payload FROM decisions WHERE invalidated_commit_seq IS NULL")) {
                try {
                    const rationale = JSON.parse(JSON.parse(row.payload).rationale);
                    if (Array.isArray(rationale.citation_evidence) && rationale.citation_evidence.length > 0) { cited = rationale.citation_evidence[0]; break; }
                } catch { /* a memory with a plain rationale */ }
            }
            if (!cited) throw new Error("no live memory cites evidence");
            const { object_id } = get<{ object_id: string }>(db, "SELECT object_id FROM evidence_meta WHERE evidence_id=?", cited);
            end(db, "evidence_meta", object_id);
            db.close();
        },
    },
    {
        rule: "K15", base: "K", what: "a descriptor of an ended memory made live again",
        apply: (root) => {
            const db = root.kernel();
            // Behind a clean stop the consumer is released; the memories that ended well before the tip are behind its position.
            const ended = new Set(all<{ object_id: string }>(db, "SELECT object_id FROM decisions WHERE invalidated_commit_seq<=(SELECT MAX(commit_seq)/2 FROM commit_log)").map((row) => row.object_id));
            const target = descriptors(db).find((descriptor) => descriptor.memory !== undefined && ended.has(descriptor.memory) && descriptor.invalidated !== null);
            if (!target) throw new Error("no ended descriptor of an ended memory");
            revive(db, "observations", target.object_id);
            db.close();
        },
    },
    {
        rule: "K16", base: "K", what: "a memory's descriptor renamed to a memory that does not exist",
        apply: (root) => {
            const db = root.kernel();
            const target = descriptors(db).find((descriptor) => descriptor.memory !== undefined);
            if (!target?.memory) throw new Error("no descriptor of a memory");
            db.run("UPDATE observations SET observation_payload=CAST(replace(CAST(observation_payload AS TEXT), ?, 'mem_00000000000000000000000000000000') AS BLOB) WHERE object_id=?", [target.memory, target.object_id]);
            db.close();
        },
    },
    {
        rule: "K17", base: "H", what: "every memory that one approval approves ended, the approval left live",
        apply: (root) => {
            const db = root.kernel();
            const approval = get<{ approval: string }>(db,
                `SELECT ad.approval_object_id approval FROM admission_decisions ad JOIN object_registry a ON a.object_id=ad.approval_object_id
                  JOIN object_registry s ON s.object_id=ad.subject_object_id WHERE a.invalidated_commit_seq IS NULL AND s.invalidated_commit_seq IS NULL LIMIT 1`).approval;
            for (const { subject } of all<{ subject: string }>(db, "SELECT DISTINCT subject_object_id subject FROM admission_decisions WHERE approval_object_id=? AND subject_object_id IS NOT NULL", approval)) end(db, "decisions", subject);
            db.close();
        },
    },
    {
        rule: "K18", base: "K", what: "a use record's count raised by one",
        apply: (root) => { const db = root.kernel(); db.run("UPDATE use_outcomes SET decision_count=decision_count+1 WHERE use_outcome_id=(SELECT use_outcome_id FROM use_outcomes LIMIT 1)"); db.close(); },
    },
    {
        rule: "K19", base: "K", what: "a consumer's checkpoint set ten commits beyond the tip",
        apply: (root) => { const db = root.kernel(); db.run("UPDATE outbox_consumers SET checkpoint_commit_seq=? WHERE consumer_id=(SELECT consumer_id FROM outbox_consumers LIMIT 1)", [tipOf(db) + 10]); db.close(); },
    },
    {
        rule: "K20", base: "K", what: "the kernel's lease file set back to epoch 0",
        apply: (root) => { const dir = join(root.kernelDir, "leases"); writeFileSync(join(dir, readdirSync(dir)[0]), "0".repeat(20)); },
    },
    {
        rule: "K21", base: "K", what: "one early commit stamped with a writer epoch a thousand above its neighbours",
        apply: (root) => { const db = root.kernel(); db.run("UPDATE commit_log SET writer_epoch=writer_epoch+1000 WHERE commit_seq=2"); db.close(); },
    },
    {
        rule: "K22", base: "K", what: "an open ingestion reservation",
        apply: (root) => { const db = root.kernel(); db.run("INSERT INTO artifact_ingestion_reservations(reservation_id,artifact_digest,artifact_reference,state,writer_epoch,created_at,heartbeat_at,lease_expires_at) VALUES('planted',?,?,'Live',1,0,0,1)", ["a".repeat(64), `objects/aa/${"a".repeat(62)}`]); db.close(); },
    },
    {
        rule: "K23", base: "H", what: "a memory's event renumbered from 1 to 6",
        apply: (root) => { const db = root.kernel(); db.run("UPDATE decision_events SET event_ordinal=event_ordinal+5 WHERE rowid=(SELECT rowid FROM decision_events LIMIT 1)"); db.close(); },
    },
    {
        rule: "K24", base: "K", what: "the receipt of one commit removed",
        apply: (root) => { const db = root.kernel(); db.run("DELETE FROM operation_receipts WHERE receipt_id=(SELECT r.receipt_id FROM operation_receipts r JOIN commit_log c ON c.producer=r.producer AND c.operation_key=r.operation_key AND c.commit_seq=r.commit_seq LIMIT 1)"); db.close(); },
    },
    {
        rule: "K25", base: "K", what: "every live descriptor of one live memory ended",
        apply: (root) => {
            const db = root.kernel();
            const tip = tipOf(db);
            const live = new Set(all<{ object_id: string }>(db, "SELECT object_id FROM decisions WHERE invalidated_commit_seq IS NULL AND scope_id IS NOT NULL AND object_id LIKE 'mem%'").map((row) => row.object_id));
            const list = descriptors(db).filter((descriptor) => descriptor.invalidated === null && descriptor.memory !== undefined && live.has(descriptor.memory) && descriptor.created < tip);
            const memory = list[0]?.memory;
            if (!memory) throw new Error("no live memory with a live descriptor");
            for (const descriptor of list.filter((candidate) => candidate.memory === memory)) end(db, "observations", descriptor.object_id);
            db.close();
        },
    },
    {
        rule: "E01", base: "K", what: "an erase recorded for a live memory and the evidence of its descriptors ended, their object files left",
        apply: (root) => {
            const db = root.kernel();
            const tip = tipOf(db);
            const live = new Set(all<{ object_id: string }>(db, "SELECT object_id FROM decisions WHERE invalidated_commit_seq IS NULL AND object_id LIKE 'mem%'").map((row) => row.object_id));
            const list = descriptors(db).filter((descriptor) => descriptor.invalidated === null && descriptor.memory !== undefined && live.has(descriptor.memory) && descriptor.created < tip);
            const memory = list.find((descriptor) => {
                const digest = get<{ artifact_digest: string }>(db, "SELECT e.artifact_digest FROM observations o JOIN evidence_meta e ON e.evidence_id=o.evidence_id WHERE o.object_id=?", descriptor.object_id).artifact_digest;
                return existsSync(objectPath(root, digest)) && get<{ n: number }>(db, "SELECT COUNT(*) n FROM evidence_meta WHERE artifact_digest=?", digest).n <= 2;
            })?.memory;
            if (!memory) throw new Error("no live memory whose descriptors' object file stands");
            db.run("INSERT INTO change_event(commit_seq,ordinal,object_id,change_kind,idempotency_key) VALUES(?,9999,?,'operator_remediation','planted')", [tip, memory]);
            for (const descriptor of list.filter((candidate) => candidate.memory === memory)) {
                const { object_id } = get<{ object_id: string }>(db, "SELECT e.object_id FROM observations o JOIN evidence_meta e ON e.evidence_id=o.evidence_id WHERE o.object_id=?", descriptor.object_id);
                end(db, "evidence_meta", object_id);
            }
            db.close();
        },
    },
    {
        rule: "M01", base: "W", what: "a workspace member row whose workspace does not exist (a broken foreign key)",
        apply: (root) => { const db = root.store(); db.run("INSERT INTO workspace_members(workspace_id,project_path,display_name,display_path,added_at) VALUES('planted-missing','/planted','planted','/planted',0)"); db.close(); },
    },
    {
        rule: "M02", base: "W", what: "the session record of a session that has tags removed",
        apply: (root) => { const db = root.store(); db.run("DELETE FROM cache_state WHERE session_id=(SELECT session_id FROM tags LIMIT 1)"); db.close(); },
    },
    {
        rule: "M03", base: "W", what: "the Memory Store's lease file set back to epoch 0",
        apply: (root) => { writeFileSync(join(root.context, readdirSync(root.context).find((name) => name.endsWith(".lease")) as string), "0".repeat(20)); },
    },
    {
        rule: "Q01", base: "W", what: "a stored capture job marked one commit before its receipt",
        apply: (root) => {
            const kernel = root.kernel(); const store = root.store();
            const job = all<{ job_id: string; project: string; commit_seq: number }>(store, "SELECT job_id, project, commit_seq FROM memory_capture_jobs WHERE commit_seq IS NOT NULL")
                .find((row) => all(kernel, "SELECT 1 FROM operation_receipts WHERE producer='memory_capture' AND operation_key=? AND commit_seq=?", `${row.project}:memory_capture:${row.job_id}`, row.commit_seq).length > 0);
            if (!job) throw new Error("no stored job with its receipt");
            store.run("UPDATE memory_capture_jobs SET commit_seq=commit_seq-1 WHERE job_id=?", [job.job_id]);
            kernel.close(); store.close();
        },
    },
    {
        rule: "Q02", base: "W", what: "a stored capture job set back to waiting, its receipt left in the kernel",
        apply: (root) => {
            const kernel = root.kernel(); const store = root.store();
            const job = all<{ job_id: string; project: string }>(store, "SELECT job_id, project FROM memory_capture_jobs WHERE commit_seq IS NOT NULL")
                .find((row) => all(kernel, "SELECT 1 FROM operation_receipts WHERE producer='memory_capture' AND operation_key=?", `${row.project}:memory_capture:${row.job_id}`).length > 0);
            if (!job) throw new Error("no stored job with its receipt");
            store.run("UPDATE memory_capture_jobs SET commit_seq=NULL WHERE job_id=?", [job.job_id]);
            kernel.close(); store.close();
        },
    },
    {
        rule: "Q03", base: "K", what: "a waiting capture job queued for a session whose use records all read deleted",
        apply: (root) => {
            const kernel = root.kernel(); const store = root.store();
            const session = get<{ project_digest: string; harness: string; session_id: string }>(kernel, "SELECT project_digest, harness, session_id FROM use_outcomes GROUP BY 1,2,3 HAVING SUM(deleted_at IS NULL)=0 LIMIT 1");
            store.run("INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms) VALUES('planted-job',?,?,?,'msg_planted','user','planted',0)", [session.project_digest, session.harness, session.session_id]);
            kernel.close(); store.close();
        },
    },
    {
        rule: "Q04", base: "K", what: "the session record of a session with a waiting capture job removed",
        apply: (root) => { const db = root.store(); db.run("DELETE FROM cache_state WHERE session_id=(SELECT j.session_id FROM memory_capture_jobs j JOIN cache_state c ON c.session_id=j.session_id WHERE j.commit_seq IS NULL AND j.abandoned_at_ms IS NULL LIMIT 1)"); db.close(); },
    },
    {
        rule: "Q05", base: "W", what: "the use records of a session with captured memories stamped deleted at the epoch's first millisecond",
        apply: (root) => {
            const db = root.kernel();
            const sessions = new Set(all<{ session_id: string }>(db, "SELECT DISTINCT session_id FROM use_outcomes").map((row) => row.session_id));
            let session: string | undefined;
            for (const row of all<{ payload: string }>(db, "SELECT CAST(decision_payload AS TEXT) payload FROM decisions WHERE invalidated_commit_seq IS NULL")) {
                try {
                    const rationale = JSON.parse(JSON.parse(row.payload).rationale);
                    if (typeof rationale.session === "string" && sessions.has(rationale.session)) { session = rationale.session; break; }
                } catch { /* a memory with a plain rationale */ }
            }
            if (!session) throw new Error("no captured memory of a session with use records");
            db.run("UPDATE use_outcomes SET deleted_at=1 WHERE session_id=?", [session]);
            db.close();
        },
    },
    {
        rule: "X01", base: "K", what: "a captured message of a deleted session, stored before the delete, made live again",
        apply: (root) => {
            const db = root.kernel();
            const deleted = all<{ project_digest: string; harness: string; session_id: string; deleted_at: number }>(db, "SELECT project_digest, harness, session_id, MAX(deleted_at) deleted_at FROM use_outcomes GROUP BY 1,2,3 HAVING SUM(deleted_at IS NULL)=0");
            const when = new Map(all<{ commit_seq: number; recorded_at: number }>(db, "SELECT commit_seq, recorded_at FROM commit_log").map((row) => [row.commit_seq, row.recorded_at]));
            const target = descriptors(db).find((descriptor) => descriptor.class === "messages" && descriptor.invalidated !== null
                && deleted.some((session) => session.session_id === descriptor.session && session.project_digest === descriptor.project && session.harness === descriptor.harness && (when.get(descriptor.created) ?? Infinity) <= session.deleted_at));
            if (!target) throw new Error("no ended message of a deleted session");
            revive(db, "observations", target.object_id);
            db.close();
        },
    },
    {
        rule: "X02", base: "K", what: "the session record and root of a session with a live captured message removed",
        apply: (root) => {
            const kernel = root.kernel(); const store = root.store();
            const recorded = new Set(all<{ session_id: string }>(store, "SELECT session_id FROM cache_state").map((row) => row.session_id));
            const target = descriptors(kernel).find((descriptor) => descriptor.class === "messages" && descriptor.invalidated === null && descriptor.session !== undefined && recorded.has(descriptor.session));
            if (!target?.session) throw new Error("no live message of a recorded session");
            store.run("DELETE FROM cache_state WHERE session_id=?", [target.session]);
            store.run("DELETE FROM transform_session_roots WHERE session_id=?", [target.session]);
            kernel.close(); store.close();
        },
    },
    {
        rule: "X03", base: "K", what: "the evidence row of a live descriptor given another digest",
        apply: (root) => { const db = root.kernel(); db.run("UPDATE evidence_meta SET artifact_digest=? WHERE evidence_id=(SELECT evidence_id FROM observations WHERE invalidated_commit_seq IS NULL AND evidence_id IS NOT NULL LIMIT 1)", [ZEROS]); db.close(); },
    },
    {
        rule: "X04", base: "K", what: "the use records of a session with live captured messages stamped deleted at the epoch's first millisecond",
        apply: (root) => {
            const db = root.kernel();
            const sessions = new Set(all<{ session_id: string }>(db, "SELECT session_id FROM use_outcomes GROUP BY project_digest, harness, session_id HAVING SUM(deleted_at IS NOT NULL)=0").map((row) => row.session_id));
            const target = descriptors(db).find((descriptor) => descriptor.class === "messages" && descriptor.invalidated === null && descriptor.session !== undefined && sessions.has(descriptor.session));
            if (!target?.session) throw new Error("no live message of a session with use records");
            db.run("UPDATE use_outcomes SET deleted_at=1 WHERE session_id=?", [target.session]);
            db.close();
        },
    },
    {
        rule: "U01", base: "K", what: "the use records of a session that has its session record stamped deleted in the far future",
        apply: (root) => {
            const kernel = root.kernel(); const store = root.store();
            const recorded = new Set(all<{ session_id: string }>(store, "SELECT session_id FROM cache_state").map((row) => row.session_id));
            const session = all<{ session_id: string }>(kernel, "SELECT session_id FROM use_outcomes GROUP BY project_digest, harness, session_id HAVING SUM(deleted_at IS NOT NULL)=0").find((row) => recorded.has(row.session_id));
            if (!session) throw new Error("no recorded session with live use records");
            kernel.run("UPDATE use_outcomes SET deleted_at=9000000000000000 WHERE session_id=?", [session.session_id]);
            kernel.close(); store.close();
        },
    },
    {
        rule: "U02", base: "K", what: "the session record of a session with a use record that is not deleted removed",
        apply: (root) => {
            const kernel = root.kernel(); const store = root.store();
            const recorded = new Set(all<{ session_id: string }>(store, "SELECT session_id FROM cache_state").map((row) => row.session_id));
            const session = all<{ session_id: string }>(kernel, "SELECT DISTINCT session_id FROM use_outcomes WHERE deleted_at IS NULL").find((row) => recorded.has(row.session_id));
            if (!session) throw new Error("no recorded session with a live use record");
            store.run("DELETE FROM cache_state WHERE session_id=?", [session.session_id]);
            kernel.close(); store.close();
        },
    },
    {
        rule: "D01", base: "K", what: "a noted deletion left under `context/deletions`",
        apply: (root) => { mkdirSync(join(root.context, "deletions"), { recursive: true }); writeFileSync(join(root.context, "deletions", "planted.json"), JSON.stringify({ sessionId: "ses_planted", projectRoot: "/planted", notedAt: 1 })); },
    },
    {
        rule: "S01", base: "K", what: "the search profile names a family that has no directory",
        apply: (root) => { writeFileSync(join(root.dir, "eidnara", "lifecycle", "search-profile.json"), JSON.stringify({ schema: 1, current: "f".repeat(64) })); },
    },
    {
        rule: "S02", base: "K", what: "a search row names a payload that does not exist (a broken foreign key)",
        apply: (root) => { const db = root.search(); db.run("UPDATE occurrences SET payload_id='planted-missing' WHERE occurrence_id=(SELECT occurrence_id FROM occurrences LIMIT 1)"); db.close(); },
    },
    {
        rule: "S03", base: "K", what: "the projection's kernel incarnation changed",
        apply: (root) => { const db = root.search(); db.run("UPDATE projection_identity SET kernel_incarnation_id=?", ["0".repeat(32)]); db.close(); },
    },
    {
        rule: "S04", base: "K", what: "the projection's checkpoint set seven commits beyond the kernel's tip",
        apply: (root) => { const kernel = root.kernel(); const tip = tipOf(kernel); kernel.close(); const db = root.search(); db.run("UPDATE projection_checkpoint SET checkpoint_commit_seq=?", [tip + 7]); db.close(); },
    },
    {
        rule: "S05", base: "H", what: "the end of a search row removed, its kernel object still ended",
        apply: (root) => {
            const kernel = root.kernel(); const db = root.search();
            const checkpoint = get<{ at: number }>(db, "SELECT checkpoint_commit_seq at FROM projection_checkpoint").at;
            const ended = new Set(all<{ object_id: string }>(kernel, "SELECT object_id FROM object_registry WHERE invalidated_commit_seq<=?", checkpoint).map((row) => row.object_id));
            const target = all<{ occurrence_id: string; source_object_id: string }>(db, "SELECT o.occurrence_id, o.source_object_id FROM occurrences o JOIN occurrence_tombstones t USING(occurrence_id)").find((row) => ended.has(row.source_object_id));
            if (!target) throw new Error("no ended search row of an ended object");
            db.run("DELETE FROM occurrence_tombstones WHERE occurrence_id=?", [target.occurrence_id]);
            kernel.close(); db.close();
        },
    },
    {
        rule: "S06", base: "K", what: "a live search row of a live descriptor marked ended in the search",
        apply: (root) => {
            const kernel = root.kernel(); const db = root.search();
            const checkpoint = get<{ at: number }>(db, "SELECT checkpoint_commit_seq at FROM projection_checkpoint").at;
            const live = new Set(all<{ occurrence_id: string }>(db, "SELECT occurrence_id FROM occurrences o WHERE NOT EXISTS(SELECT 1 FROM occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)").map((row) => row.occurrence_id));
            const target = descriptors(kernel).find((descriptor) => descriptor.invalidated === null && descriptor.created <= checkpoint && descriptor.occurrence !== undefined && live.has(descriptor.occurrence));
            if (!target?.occurrence) throw new Error("no live search row of a live descriptor");
            db.run("INSERT INTO occurrence_tombstones(occurrence_id,invalidated_commit_seq,reason,recorded_at) VALUES(?,1,'retired',0)", [target.occurrence]);
            kernel.close(); db.close();
        },
    },
    {
        rule: "S07", base: "K", what: "a search row's recorded digest changed",
        apply: (root) => { const db = root.search(); db.run("UPDATE occurrences SET source_artifact_digest=? WHERE occurrence_id=(SELECT occurrence_id FROM occurrences LIMIT 1)", [ZEROS]); db.close(); },
    },
    {
        rule: "S08", base: "K", what: "a payload that no search row uses",
        apply: (root) => { const db = root.search(); db.run("INSERT INTO payloads(payload_id,bytes,byte_length,created_at) VALUES('planted',x'70',1,0)"); db.close(); },
    },
    {
        rule: "S09", base: "K", what: "a live search row that the words index does not hold",
        apply: (root) => {
            const db = root.search();
            db.run(`INSERT INTO occurrences SELECT 'planted-occurrence', tuple, lineage_id, class, revision, representation, span_start, span_end, payload_id, domain_id, sensitivity,
                        source_object_id, source_evidence_id, source_artifact_digest, created_commit_seq, persisted_at
                      FROM occurrences o WHERE NOT EXISTS(SELECT 1 FROM occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id) LIMIT 1`);
            db.close();
        },
    },
    {
        rule: "S10", base: "K", what: "the vector and the jobs of a live search row removed",
        apply: (root) => {
            const kernel = root.kernel(); const db = root.search();
            const standing = new Set(all<{ object_id: string }>(kernel, "SELECT object_id FROM object_registry WHERE invalidated_commit_seq IS NULL").map((row) => row.object_id));
            const target = all<{ occurrence_id: string; source_object_id: string }>(db, "SELECT occurrence_id, source_object_id FROM occurrences o WHERE class NOT IN ('raw_tool_spans','repository_documents') AND NOT EXISTS(SELECT 1 FROM occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)").find((row) => standing.has(row.source_object_id));
            if (!target) throw new Error("no live search row of a standing object");
            db.run("DELETE FROM occurrence_vectors WHERE occurrence_id=?", [target.occurrence_id]);
            db.run("DELETE FROM embedding_jobs WHERE occurrence_id=?", [target.occurrence_id]);
            kernel.close(); db.close();
        },
    },
    {
        rule: "S11", base: "K", what: "a family directory that holds a lease file alone, beside the selected one",
        apply: (root) => { const dir = join(root.dir, "search-families", "e".repeat(64), "search"); mkdirSync(dir, { recursive: true }); writeFileSync(join(dir, "planted.lease"), "0".repeat(19) + "1"); },
    },
    {
        rule: "S12", base: "K", what: "the selected family's lease file set back to epoch 0",
        apply: (root) => { const dir = root.searchDir(); writeFileSync(join(dir, readdirSync(dir).find((name) => name.endsWith(".lease")) as string), "0".repeat(20)); },
    },
    {
        rule: "S13", base: "K", what: "the lifecycle's intent record names an attempt that the kernel never recorded",
        apply: (root) => {
            const path = join(root.dir, "search-lifecycle", "intent.json");
            const record = JSON.parse(readFileSync(path, "utf8"));
            (record.current ?? record).attempt_id = "rebuild-search-projection-planted";
            writeFileSync(path, JSON.stringify(record));
        },
    },
    {
        rule: "S14", base: "K", what: "the lifecycle's record of a rebuild in work has every episode of its allowance consumed",
        apply: (root) => {
            const path = join(root.dir, "search-lifecycle", "intent.json");
            const whole = JSON.parse(readFileSync(path, "utf8"));
            const record = whole.current ?? whole;
            record.episodes = { ...record.episodes, consumed: record.episodes.allowance };
            writeFileSync(path, JSON.stringify(record));
        },
    },
    {
        rule: "F01", base: "K", what: "a lifecycle record that says a daemon runs",
        apply: (root) => { mkdirSync(join(root.dir, "eidnara", "run"), { recursive: true }); writeFileSync(join(root.dir, "eidnara", "run", "host-lifecycle.json"), JSON.stringify({ phase: "running", pid: 1 })); },
    },
    {
        rule: "F02", base: "W", what: "a write-ahead log of 64 bytes beside the Memory Store",
        apply: (root) => { writeFileSync(join(root.context, "store.db-wal"), Buffer.alloc(64, 7)); },
    },
];

// ---- the run -------------------------------------------------------------------------------------------------------
writeFileSync(out, "");
const baseline: Record<string, Counts> = {};
for (const [name, base] of Object.entries(bases)) baseline[name] = check(copyBase(base, `base-${name}`));
let passed = 0;
let failed = 0;
for (const plant of plants) {
    if (only && !only.has(plant.rule)) continue;
    const dir = copyBase(bases[plant.base], `plant-${plant.rule}`);
    const row: Record<string, unknown> = { rule: plant.rule, base: plant.base, what: plant.what };
    try {
        plant.apply(rootOf(dir));
        const after = check(dir);
        const before = baseline[plant.base];
        row.before = before[plant.rule];
        row.after = after[plant.rule];
        row.named = after[plant.rule] > before[plant.rule];
        row.others = Object.keys(after).filter((rule) => rule !== plant.rule && after[rule] !== before[rule]).map((rule) => `${rule}:${before[rule]}>${after[rule]}`);
    } catch (error) {
        row.error = String(error).slice(0, 200);
        row.named = false;
    }
    if (row.named) passed += 1;
    else failed += 1;
    appendFileSync(out, `${JSON.stringify(row)}\n`);
    console.log(`${row.named ? "named " : "MISSED"} ${plant.rule} (base ${plant.base}): ${plant.what}: ${row.before} -> ${row.after}${row.error ? ` ERROR ${row.error}` : ""}${(row.others as string[] | undefined)?.length ? `; also ${(row.others as string[]).join(" ")}` : ""}`);
    rmSync(dir, { recursive: true, force: true });
}
rmSync(scratch, { recursive: true, force: true });
console.log(`${passed} plants named, ${failed} missed, of ${passed + failed}`);
process.exit(failed === 0 ? 0 : 1);
