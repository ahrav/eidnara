// rootcheck.ts: an offline, read-only checker for one Eidnara data root (seat h260, outside, explore/fields).
//
//   bun rootcheck.ts ROOT [--json] [--no-hash] [--only RULE,...]
//
// ROOT is the directory that XDG_DATA_HOME named (it holds `eidnara/` and, where search was admitted,
// `search-families/`). The daemon must be stopped, or ROOT must be a copy. The checker opens no file of ROOT for
// writing: each SQLite file is copied with its `-wal` and `-shm` into a private scratch directory and the copy is
// opened, so a write-ahead log left by a kill is read as the next start would read it, and ROOT keeps its bytes.
// It reports by rule: how many things it checked, how many break the rule, and up to three examples. An example is
// an identifier, a digest, a commit sequence or a file name; no text of a stored statement is printed.
//
// The rules join the kernel store, the Memory Store, the search projection, the evidence objects, the capture queue,
// the session records and the lease files. RULES.md beside this file gives for each rule the line of the product that
// makes it true, the order of writes that can break it, and where the daemon itself checks it.
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { closeSync, existsSync, mkdtempSync, openSync, readdirSync, readFileSync, readSync, rmSync, statSync, writeSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

type Kind = "break" | "residue" | "info";
interface Result {
    rule: string;
    kind: Kind;
    title: string;
    checked: number;
    bad: number;
    examples: string[];
    note?: string;
    ms?: number;
}
interface Outcome {
    checked: number;
    bad: number;
    examples?: unknown[];
    note?: string;
}

const args = process.argv.slice(2);
const root = args.find((arg) => !arg.startsWith("--"));
if (!root) {
    console.error("usage: bun rootcheck.ts ROOT [--json] [--no-hash] [--only RULE,...]");
    process.exit(2);
}
const asJson = args.includes("--json");
const hashObjects = !args.includes("--no-hash");
const onlyArg = args.find((arg) => arg.startsWith("--only="));
const only = onlyArg ? new Set(onlyArg.slice("--only=".length).split(",")) : undefined;

const started = performance.now();
/** Milliseconds of each phase: the copy of the stores, the derived tables, the walk of the object files, the rules. */
const phases: Record<string, number> = {};
let phaseStarted = started;
const endPhase = (name: string): void => {
    const now = performance.now();
    phases[name] = Math.round(now - phaseStarted);
    phaseStarted = now;
};
const context = join(root, "eidnara", "context");
const kernelDir = join(context, "kernel");
const scratch = mkdtempSync(join(process.env.TMPDIR ?? tmpdir(), "rootcheck-"));
process.on("exit", () => rmSync(scratch, { recursive: true, force: true }));

/**
 * Copies a file by reading and writing its bytes in order. A copy by reference (a reflink, which `copyFileSync` takes
 * on XFS) leaves the copy's pages out of the page cache, and SQLite then reads them one page a read at scattered
 * offsets from the device: 9 s for a 37 MB kernel store on this host's volume against 40 ms from the cache.
 */
function copyBytes(source: string, target: string): void {
    const input = openSync(source, "r");
    const output = openSync(target, "wx", 0o600);
    const buffer = Buffer.allocUnsafe(4 * 1024 * 1024);
    try {
        for (;;) {
            const read = readSync(input, buffer, 0, buffer.length, null);
            if (read === 0) break;
            writeSync(output, buffer, 0, read);
        }
    } finally {
        closeSync(input);
        closeSync(output);
    }
}

/** Copies one SQLite file with its log and index into the scratch directory and returns the copy's path, or undefined where the file is absent. */
function copyStore(path: string, name: string): string | undefined {
    if (!existsSync(path)) return undefined;
    const target = join(scratch, name);
    copyBytes(path, target);
    for (const suffix of ["-wal", "-shm"]) {
        if (existsSync(path + suffix)) copyBytes(path + suffix, target + suffix);
    }
    return target;
}

const kernelPath = copyStore(join(kernelDir, "kernel.sqlite"), "kernel.sqlite");
const storePath = copyStore(join(context, "store.db"), "store.db");

/** The search family that `eidnara/lifecycle/search-profile.json` selects, and every family directory that stands. */
const familiesDir = join(root, "search-families");
const families = existsSync(familiesDir) ? readdirSync(familiesDir).sort() : [];
let selectedFamily: string | undefined;
let profileProblem: string | undefined;
const profilePath = join(root, "eidnara", "lifecycle", "search-profile.json");
if (existsSync(profilePath)) {
    try {
        const profile = JSON.parse(readFileSync(profilePath, "utf8"));
        if (typeof profile.current === "string") selectedFamily = profile.current;
        else profileProblem = "no member `current`";
    } catch (error) {
        profileProblem = `unreadable: ${String(error).slice(0, 80)}`;
    }
}
const searchSource = selectedFamily ? join(familiesDir, selectedFamily, "search", "search.sqlite") : undefined;
const searchPath = searchSource ? copyStore(searchSource, "search.sqlite") : undefined;

endPhase("copy_stores");
const db = new Database(kernelPath ?? ":memory:");
const has = { kernel: kernelPath !== undefined, store: storePath !== undefined, search: searchPath !== undefined };
if (storePath) db.run(`ATTACH DATABASE '${storePath}' AS m`);
if (searchPath) db.run(`ATTACH DATABASE '${searchPath}' AS s`);

const rows = <T = Record<string, unknown>>(sql: string, ...params: unknown[]): T[] => db.query(sql).all(...(params as never[])) as T[];
const one = (sql: string, ...params: unknown[]): number => {
    const row = db.query(sql).get(...(params as never[])) as Record<string, unknown> | null;
    const value = row ? Object.values(row)[0] : 0;
    return typeof value === "number" ? value : Number(value ?? 0);
};
const tableExists = (schema: string, table: string): boolean =>
    one(`SELECT COUNT(*) FROM ${schema}.sqlite_master WHERE type IN ('table','view') AND name=?`, table) > 0;
const ids = (list: Record<string, unknown>[]): string[] => list.slice(0, 3).map((row) => Object.values(row).map((value) => String(value)).join(" "));

// ---- what the checker derives once ---------------------------------------------------------------------------------
const tip = has.kernel ? one("SELECT COALESCE(MAX(commit_seq),0) FROM main.commit_log") : 0;

if (has.kernel) {
    // A source descriptor (an observation's payload) names what it describes: a typed message of a session, or a memory.
    db.run(`CREATE TEMP TABLE obs_desc AS
        SELECT o.object_id AS object_id, r.source_kind AS source_kind, o.evidence_id AS evidence_id,
               o.created_commit_seq AS created, o.invalidated_commit_seq AS invalidated,
               json_extract(d.detail,'$.class') AS class,
               json_extract(d.detail,'$.occurrence_id') AS occurrence_id,
               json_extract(d.detail,'$.artifact_digest') AS artifact_digest,
               json_extract(d.detail,'$.evidence_id') AS descriptor_evidence_id,
               (SELECT json_extract(j.value,'$[1]') FROM json_each(json_extract(d.detail,'$.identity')) j
                 WHERE json_extract(j.value,'$[0]') IN ('decision_object_id','object_id')) AS decision_object_id,
               (SELECT json_extract(j.value,'$[1]') FROM json_each(json_extract(d.detail,'$.identity')) j
                 WHERE json_extract(j.value,'$[0]')='session_id') AS session_id,
               (SELECT json_extract(j.value,'$[1]') FROM json_each(json_extract(d.detail,'$.identity')) j
                 WHERE json_extract(j.value,'$[0]')='project_id') AS project_id,
               (SELECT json_extract(j.value,'$[1]') FROM json_each(json_extract(d.detail,'$.identity')) j
                 WHERE json_extract(j.value,'$[0]')='harness') AS harness
          FROM main.observations o
          JOIN main.object_registry r USING(object_id)
          JOIN (SELECT object_id,
                       CASE WHEN json_valid(CAST(observation_payload AS TEXT))
                            THEN json_extract(CAST(observation_payload AS TEXT),'$.detail') END AS detail
                  FROM main.observations) d USING(object_id)
         WHERE d.detail IS NOT NULL AND json_valid(d.detail)`);
    db.run("CREATE INDEX temp.obs_desc_decision ON obs_desc(decision_object_id)");
    db.run("CREATE INDEX temp.obs_desc_session ON obs_desc(session_id)");
    db.run("CREATE INDEX temp.obs_desc_occurrence ON obs_desc(occurrence_id)");
    // A memory's provenance stands in its payload's `rationale`, itself a JSON text where capture wrote it.
    db.run(`CREATE TEMP TABLE dec_prov AS
        SELECT d.object_id AS object_id, d.decision_kind AS decision_kind, d.created_commit_seq AS created,
               d.invalidated_commit_seq AS invalidated, d.superseded_by AS superseded_by, d.scope_id AS scope_id,
               CASE WHEN json_valid(CAST(d.decision_payload AS TEXT))
                    THEN json_extract(CAST(d.decision_payload AS TEXT),'$.rationale') END AS rationale
          FROM main.decisions d`);
    db.run(`CREATE TEMP TABLE dec_cites AS
        SELECT p.object_id AS object_id, j.value AS evidence_id
          FROM dec_prov p, json_each(json_extract(p.rationale,'$.citation_evidence')) j
         WHERE p.rationale IS NOT NULL AND json_valid(p.rationale) AND json_type(p.rationale)='object'`);
    db.run("CREATE INDEX temp.dec_cites_evidence ON dec_cites(evidence_id)");
    // A deleted session: every use record of it carries its delete's time.
    db.run(`CREATE TEMP TABLE deleted_sessions AS
        SELECT project_digest, harness, session_id, MAX(deleted_at) AS deleted_at
          FROM main.use_outcomes GROUP BY project_digest, harness, session_id HAVING SUM(deleted_at IS NULL)=0`);
}

endPhase("derive_tables");
/**
 * How far the consumer `claim-sources` has read the commit log: its checkpoint while it is registered, and behind a
 * clean stop, which releases it, the position its release names (`deregister:claim-sources@N`), unless it registered
 * again later.
 */
function claimConsumer(): { at: number; released: boolean } | undefined {
    const row = rows<{ at: number }>("SELECT checkpoint_commit_seq at FROM main.outbox_consumers WHERE consumer_id='claim-sources'")[0];
    if (row) return { at: row.at, released: false };
    const last = rows<{ operation_key: string }>(
        "SELECT operation_key FROM main.commit_log WHERE producer='eidnara-daemon/claim-sources' AND (operation_key LIKE 'deregister:claim-sources@%' OR operation_key LIKE 'register:claim-sources@%') ORDER BY commit_seq DESC LIMIT 1",
    )[0];
    const match = last ? /^deregister:claim-sources@(\d+)$/.exec(last.operation_key) : null;
    return match ? { at: Number(match[1]), released: true } : undefined;
}

/** Every file under `artifacts/objects`, by the digest its path spells, with its size and, unless `--no-hash`, the SHA-256 of its bytes. */
interface ObjectFile {
    digest: string;
    size: number;
    sha256?: string;
}
const objectFiles: ObjectFile[] = [];
const strayObjectEntries: string[] = [];
const objectsDir = join(kernelDir, "artifacts", "objects");
if (existsSync(objectsDir)) {
    for (const shard of readdirSync(objectsDir)) {
        const shardDir = join(objectsDir, shard);
        if (!statSync(shardDir).isDirectory()) {
            strayObjectEntries.push(shard);
            continue;
        }
        for (const name of readdirSync(shardDir)) {
            const path = join(shardDir, name);
            const stat = statSync(path);
            if (!stat.isFile() || !/^[0-9a-f]{2}$/.test(shard) || !/^[0-9a-f]{62}$/.test(name)) {
                strayObjectEntries.push(`${shard}/${name}`);
                continue;
            }
            const file: ObjectFile = { digest: shard + name, size: stat.size };
            if (hashObjects) file.sha256 = createHash("sha256").update(readFileSync(path)).digest("hex");
            objectFiles.push(file);
        }
    }
}
if (has.kernel) {
    db.run("CREATE TEMP TABLE object_files(digest TEXT PRIMARY KEY, size INTEGER NOT NULL, sha256 TEXT)");
    const insert = db.prepare("INSERT INTO temp.object_files(digest,size,sha256) VALUES(?,?,?)");
    db.transaction(() => {
        for (const file of objectFiles) insert.run(file.digest, file.size, file.sha256 ?? null);
    })();
}
const tmpObjects = existsSync(join(kernelDir, "artifacts", "tmp")) ? readdirSync(join(kernelDir, "artifacts", "tmp")) : [];

/** A lease file's epoch: one to twenty ASCII digits (this build writes twenty). */
function leaseEpochs(dir: string): { name: string; epoch: number | undefined }[] {
    if (!existsSync(dir)) return [];
    return readdirSync(dir)
        .filter((name) => name.endsWith(".lease"))
        .map((name) => {
            const text = readFileSync(join(dir, name), "latin1");
            return { name, epoch: /^[0-9]{1,20}$/.test(text) ? Number(text) : undefined };
        });
}

/** The record of acknowledged commits: 16-byte slots, each a little-endian commit sequence and its bitwise complement. */
function acknowledged(): { slots: number; valid: bigint[]; invalid: number } | undefined {
    const path = join(kernelDir, "acknowledged-commits");
    if (!existsSync(path)) return undefined;
    const bytes = readFileSync(path);
    const valid: bigint[] = [];
    let invalid = 0;
    const slots = Math.floor(bytes.length / 16);
    for (let slot = 0; slot < slots; slot += 1) {
        const value = bytes.readBigUInt64LE(slot * 16);
        const complement = bytes.readBigUInt64LE(slot * 16 + 8);
        if ((value ^ complement) === 0xffff_ffff_ffff_ffffn) valid.push(value);
        else invalid += 1;
    }
    if (bytes.length % 16 !== 0) invalid += 1;
    return { slots, valid, invalid };
}

endPhase("read_objects");
// ---- the rules -----------------------------------------------------------------------------------------------------
interface Rule {
    id: string;
    kind: Kind;
    title: string;
    needs: ("kernel" | "store" | "search")[];
    run(): Outcome;
}
const KIND_TABLES: Record<string, string> = {
    decision: "decisions",
    evidence: "evidence_meta",
    observation: "observations",
    domain: "domains",
    scope: "scopes",
    entity: "entities",
    proposition: "propositions",
    anchor: "anchors",
    predicate_schema: "predicate_schemas",
    relation: "relation_registry",
    edge: "asserted_edges",
};
const sqlCheck = (schema: string): Outcome => {
    const quick = rows<{ quick_check: string }>(`PRAGMA ${schema}.quick_check(5)`).map((row) => row.quick_check);
    const foreign = rows(`PRAGMA ${schema}.foreign_key_check`);
    const bad = (quick.length === 1 && quick[0] === "ok" ? 0 : quick.length) + foreign.length;
    const examples = [...(quick[0] === "ok" ? [] : quick.map((line) => `quick_check: ${line.slice(0, 80)}`)), ...ids(foreign).map((line) => `foreign key: ${line}`)];
    return { checked: one(`SELECT COUNT(*) FROM ${schema}.sqlite_master WHERE type='table'`), bad, examples };
};

const rules: Rule[] = [
    {
        id: "K01",
        kind: "break",
        title: "kernel: the commit log runs from 1 to its tip with no gap",
        needs: ["kernel"],
        run: () => {
            const row = rows<{ n: number; lo: number | null; hi: number | null }>("SELECT COUNT(*) n, MIN(commit_seq) lo, MAX(commit_seq) hi FROM main.commit_log")[0];
            const bad = row.n === 0 || (row.lo === 1 && row.hi === row.n) ? 0 : 1;
            return { checked: row.n, bad, examples: bad ? [`count ${row.n} min ${row.lo} max ${row.hi}`] : [] };
        },
    },
    {
        id: "K02",
        kind: "break",
        title: "kernel: the record of acknowledged commits is whole and names no commit beyond the log's tip",
        needs: ["kernel"],
        run: () => {
            const record = acknowledged();
            if (!record) return { checked: 0, bad: tip > 0 ? 1 : 0, examples: tip > 0 ? ["acknowledged-commits is absent beside a log with commits"] : [] };
            const examples: string[] = [];
            if (record.valid.length === 0 && record.slots > 0) examples.push(`no valid slot of ${record.slots}`);
            for (const value of record.valid) if (value > BigInt(tip)) examples.push(`acknowledged ${value} beyond tip ${tip}`);
            return { checked: record.slots, bad: examples.length, examples, note: `acknowledged ${record.valid.join(",")} tip ${tip}; invalid slots ${record.invalid}` };
        },
    },
    {
        id: "K03",
        kind: "break",
        title: "kernel: SQLite's own check of the file and of every declared foreign key passes",
        needs: ["kernel"],
        run: () => sqlCheck("main"),
    },
    {
        id: "K04",
        kind: "break",
        title: "kernel: each registry object has exactly one row in its kind's table, with the same birth, end and successor",
        needs: ["kernel"],
        run: () => {
            let checked = 0;
            const examples: Record<string, unknown>[] = [];
            let bad = 0;
            for (const { object_kind: kind, n } of rows<{ object_kind: string; n: number }>("SELECT object_kind, COUNT(*) n FROM main.object_registry GROUP BY 1")) {
                checked += n;
                const table = KIND_TABLES[kind];
                if (!table) {
                    bad += n;
                    examples.push({ unknown_kind: kind, n });
                    continue;
                }
                const missing = rows(
                    `SELECT r.object_id, 'no ${table} row' why FROM main.object_registry r LEFT JOIN main.${table} k USING(object_id)
                      WHERE r.object_kind=? AND k.object_id IS NULL`,
                    kind,
                );
                const differing = rows(
                    `SELECT r.object_id, 'registry and ${table} differ' why FROM main.object_registry r JOIN main.${table} k USING(object_id)
                      WHERE r.object_kind=? AND (r.created_commit_seq IS NOT k.created_commit_seq
                         OR r.invalidated_commit_seq IS NOT k.invalidated_commit_seq OR r.superseded_by IS NOT k.superseded_by)`,
                    kind,
                );
                bad += missing.length + differing.length;
                examples.push(...missing, ...differing);
            }
            return { checked, bad, examples: ids(examples) };
        },
    },
    {
        id: "K05",
        kind: "break",
        title: "kernel: a replaced object has ended and its successor stands in the registry, of the same kind, born no later than that end",
        needs: ["kernel"],
        run: () => {
            // Two objects replaced by one are no break: a correction that names a live memory folds the old one into it.
            const checked = one("SELECT COUNT(*) FROM main.object_registry WHERE superseded_by IS NOT NULL");
            const bad = rows(
                `SELECT r.object_id, CASE WHEN r.invalidated_commit_seq IS NULL THEN 'replaced but still live (two live heads)'
                        WHEN n.object_id IS NULL THEN 'successor missing' WHEN n.object_kind IS NOT r.object_kind THEN 'successor of another kind'
                        ELSE 'successor born after the end' END why
                   FROM main.object_registry r LEFT JOIN main.object_registry n ON n.object_id=r.superseded_by
                  WHERE r.superseded_by IS NOT NULL AND (r.invalidated_commit_seq IS NULL OR n.object_id IS NULL
                     OR n.object_kind IS NOT r.object_kind OR n.created_commit_seq>r.invalidated_commit_seq)`,
            );
            const folds = one("SELECT COUNT(*) FROM (SELECT superseded_by FROM main.object_registry WHERE superseded_by IS NOT NULL GROUP BY 1 HAVING COUNT(*)>1)");
            return { checked, bad: bad.length, examples: ids(bad), note: `${folds} successors that took more than one object` };
        },
    },
    {
        id: "K06",
        kind: "break",
        title: "kernel: each object's birth and end stand in the change log at their commits",
        needs: ["kernel"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM main.object_registry");
            const unborn = rows(
                `SELECT r.object_id, r.created_commit_seq, 'no change event at its birth' why FROM main.object_registry r
                  WHERE NOT EXISTS(SELECT 1 FROM main.change_event e WHERE e.object_id=r.object_id AND e.commit_seq=r.created_commit_seq)`,
            );
            // An end is logged under the object's own id, under its successor's (a correction), or, for evidence that an
            // artifact's deletion ended, under the artifact's digest.
            const unended = rows(
                `SELECT r.object_id, r.invalidated_commit_seq, 'no change event at its end' why FROM main.object_registry r
                  WHERE r.invalidated_commit_seq IS NOT NULL
                    AND NOT EXISTS(SELECT 1 FROM main.change_event e WHERE e.commit_seq=r.invalidated_commit_seq
                                     AND (e.object_id=r.object_id OR e.object_id=r.superseded_by
                                          OR e.object_id=(SELECT m.artifact_digest FROM main.evidence_meta m WHERE m.object_id=r.object_id)))`,
            );
            return { checked, bad: unborn.length + unended.length, examples: ids([...unborn, ...unended]) };
        },
    },
    {
        id: "K07",
        kind: "break",
        title: "evidence: each live evidence row has its object file, of the recorded length",
        needs: ["kernel"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM main.evidence_meta WHERE invalidated_commit_seq IS NULL");
            const bad = rows(
                `SELECT e.evidence_id, e.artifact_digest, CASE WHEN f.digest IS NULL THEN 'object file absent' ELSE 'length '||f.size||' recorded '||e.byte_length END why
                   FROM main.evidence_meta e LEFT JOIN temp.object_files f ON f.digest=e.artifact_digest
                  WHERE e.invalidated_commit_seq IS NULL
                    AND NOT EXISTS(SELECT 1 FROM main.artifact_purge_tombstones t WHERE t.artifact_digest=e.artifact_digest)
                    AND (f.digest IS NULL OR f.size IS NOT e.byte_length)`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "K08",
        kind: "break",
        title: "evidence: each object file's bytes hash to the digest its path spells",
        needs: ["kernel"],
        run: () => {
            if (!hashObjects) return { checked: 0, bad: 0, note: "skipped (--no-hash)" };
            const bad = rows("SELECT digest, 'bytes hash to '||sha256 why FROM temp.object_files WHERE sha256 IS NOT digest");
            return { checked: objectFiles.length, bad: bad.length + strayObjectEntries.length, examples: [...ids(bad), ...strayObjectEntries.slice(0, 3).map((name) => `stray entry ${name}`)].slice(0, 3) };
        },
    },
    {
        id: "K09",
        kind: "residue",
        title: "evidence: each object file is named by an evidence row or a live reservation (the collector takes an unnamed file once it is an hour old)",
        needs: ["kernel"],
        run: () => {
            const bad = rows(
                `SELECT f.digest, f.size FROM temp.object_files f
                  WHERE NOT EXISTS(SELECT 1 FROM main.evidence_meta e WHERE e.artifact_digest=f.digest)
                    AND NOT EXISTS(SELECT 1 FROM main.artifact_ingestion_reservations r WHERE r.artifact_digest=f.digest)`,
            );
            return { checked: objectFiles.length, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "K10",
        kind: "residue",
        title: "evidence: an object file whose every evidence row ended more than 14 days before the store's newest commit is gone",
        needs: ["kernel"],
        run: () => {
            // The collector keeps such a file for 14 days behind the last end (and under a later retain_until, a pin or a
            // consumer that has not passed it); the store's own newest commit is the clock here, not this host's.
            const newest = one("SELECT COALESCE(MAX(recorded_at),0) FROM main.commit_log");
            const ended = rows<{ digest: string; size: number; ended_at: number; retain_until: number | null }>(
                `SELECT f.digest, f.size,
                        (SELECT MAX(c.recorded_at) FROM main.evidence_meta e JOIN main.commit_log c ON c.commit_seq=e.invalidated_commit_seq WHERE e.artifact_digest=f.digest) ended_at,
                        (SELECT MAX(e.retain_until) FROM main.evidence_meta e WHERE e.artifact_digest=f.digest) retain_until
                   FROM temp.object_files f
                  WHERE EXISTS(SELECT 1 FROM main.evidence_meta e WHERE e.artifact_digest=f.digest)
                    AND NOT EXISTS(SELECT 1 FROM main.evidence_meta e WHERE e.artifact_digest=f.digest AND e.invalidated_commit_seq IS NULL)
                    AND NOT EXISTS(SELECT 1 FROM main.artifact_ingestion_reservations r WHERE r.artifact_digest=f.digest)`,
            );
            const grace = 14 * 24 * 60 * 60 * 1000;
            const overdue = ended.filter((file) => file.ended_at + grace < newest && (file.retain_until ?? 0) < newest);
            return {
                checked: objectFiles.length,
                bad: overdue.length,
                examples: overdue.slice(0, 3).map((file) => `${file.digest} ${file.size} bytes`),
                note: `${ended.length} files of ended evidence stand, ${ended.reduce((sum, file) => sum + file.size, 0)} bytes, inside the collector's 14 days`,
            };
        },
    },
    {
        id: "K11",
        kind: "break",
        title: "evidence: a purged digest has no object file (unless its unlink is recorded as pending) and no live evidence row",
        needs: ["kernel"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM main.artifact_purge_tombstones");
            const files = rows(
                `SELECT t.artifact_digest, 'object file stands' why FROM main.artifact_purge_tombstones t JOIN temp.object_files f ON f.digest=t.artifact_digest
                  WHERE NOT EXISTS(SELECT 1 FROM main.artifact_pending_unlinks p WHERE p.artifact_digest=t.artifact_digest)`,
            );
            const live = rows(
                `SELECT t.artifact_digest, 'live evidence row '||e.evidence_id why FROM main.artifact_purge_tombstones t
                   JOIN main.evidence_meta e ON e.artifact_digest=t.artifact_digest WHERE e.invalidated_commit_seq IS NULL`,
            );
            return { checked, bad: files.length + live.length, examples: ids([...files, ...live]) };
        },
    },
    {
        id: "K12",
        kind: "residue",
        title: "evidence: the staging directory `artifacts/tmp` is empty on a stopped root",
        needs: ["kernel"],
        run: () => ({ checked: 1, bad: tmpObjects.length, examples: tmpObjects.slice(0, 3) }),
    },
    {
        id: "K13",
        kind: "residue",
        title: "evidence: each live evidence row that never expires is named by a live row (a memory, its event, a descriptor, an admission, an edge, a hold or a citation)",
        needs: ["kernel"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM main.evidence_meta WHERE invalidated_commit_seq IS NULL AND retain_until IS NULL");
            const bad = rows(
                `SELECT e.evidence_id, e.retention_class FROM main.evidence_meta e
                  WHERE e.invalidated_commit_seq IS NULL AND e.retain_until IS NULL
                    AND NOT EXISTS(SELECT 1 FROM main.decisions d WHERE d.evidence_id=e.evidence_id AND d.invalidated_commit_seq IS NULL)
                    AND NOT EXISTS(SELECT 1 FROM main.decision_events v JOIN main.decisions d ON d.decision_id=v.decision_id
                                    WHERE v.evidence_id=e.evidence_id AND d.invalidated_commit_seq IS NULL)
                    AND NOT EXISTS(SELECT 1 FROM main.admission_decisions a JOIN main.object_registry s ON s.object_id=a.subject_object_id
                                    WHERE a.evidence_id=e.evidence_id AND s.invalidated_commit_seq IS NULL)
                    AND NOT EXISTS(SELECT 1 FROM main.observations o WHERE o.evidence_id=e.evidence_id AND o.invalidated_commit_seq IS NULL)
                    AND NOT EXISTS(SELECT 1 FROM main.asserted_edges a WHERE a.evidence_id=e.evidence_id AND a.invalidated_commit_seq IS NULL)
                    AND NOT EXISTS(SELECT 1 FROM main.capture_pin_refs p WHERE p.evidence_id=e.evidence_id AND p.released_at IS NULL)
                    AND NOT EXISTS(SELECT 1 FROM temp.dec_cites c JOIN temp.dec_prov p USING(object_id) WHERE c.evidence_id=e.evidence_id AND p.invalidated IS NULL)`,
            );
            const bytes = one(
                `SELECT COALESCE(SUM(size),0) FROM temp.object_files f WHERE NOT EXISTS(
                    SELECT 1 FROM main.evidence_meta e WHERE e.artifact_digest=f.digest AND (e.invalidated_commit_seq IS NOT NULL OR e.retain_until IS NOT NULL
                       OR EXISTS(SELECT 1 FROM main.observations o WHERE o.evidence_id=e.evidence_id AND o.invalidated_commit_seq IS NULL)
                       OR EXISTS(SELECT 1 FROM main.decisions d WHERE d.evidence_id=e.evidence_id AND d.invalidated_commit_seq IS NULL)))
                   AND EXISTS(SELECT 1 FROM main.evidence_meta e WHERE e.artifact_digest=f.digest)`,
            );
            return { checked, bad: bad.length, examples: ids(bad), note: `${bytes} bytes of object files behind such rows alone` };
        },
    },
    {
        id: "K14",
        kind: "break",
        title: "memory: each evidence a live memory cites exists and has not ended (else the memory's evidence is gone)",
        needs: ["kernel"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM temp.dec_cites c JOIN temp.dec_prov p USING(object_id) WHERE p.invalidated IS NULL");
            const bad = rows(
                `SELECT c.object_id, c.evidence_id, CASE WHEN e.evidence_id IS NULL THEN 'no such evidence row' ELSE 'evidence ended at commit '||e.invalidated_commit_seq END why
                   FROM temp.dec_cites c JOIN temp.dec_prov p USING(object_id) LEFT JOIN main.evidence_meta e ON e.evidence_id=c.evidence_id
                  WHERE p.invalidated IS NULL AND (e.evidence_id IS NULL OR e.invalidated_commit_seq IS NOT NULL)`,
            );
            const filesGone = rows(
                `SELECT c.object_id, c.evidence_id, 'cited object file absent' why
                   FROM temp.dec_cites c JOIN temp.dec_prov p USING(object_id) JOIN main.evidence_meta e ON e.evidence_id=c.evidence_id
                  WHERE p.invalidated IS NULL AND e.invalidated_commit_seq IS NULL
                    AND NOT EXISTS(SELECT 1 FROM temp.object_files f WHERE f.digest=e.artifact_digest)`,
            );
            return { checked, bad: bad.length + filesGone.length, examples: ids([...bad, ...filesGone]) };
        },
    },
    {
        id: "K15",
        kind: "break",
        title: "memory: a memory that ended at or before the claim consumer's checkpoint has no live descriptor",
        needs: ["kernel"],
        run: () => {
            // The descriptors are written and ended by the consumer `claim-sources` behind the outbox, up to its checkpoint.
            const consumer = claimConsumer();
            if (!consumer) return { checked: 0, bad: 0, note: "not applicable: no claim-sources consumer (no search route)" };
            const checked = one("SELECT COUNT(*) FROM main.decisions WHERE invalidated_commit_seq<=?1", consumer.at);
            const bad = rows(
                `SELECT d.object_id, COUNT(*) live_descriptors, d.invalidated_commit_seq ended FROM main.decisions d
                   JOIN temp.obs_desc o ON o.decision_object_id=d.object_id AND o.invalidated IS NULL
                  WHERE d.invalidated_commit_seq<=?1 GROUP BY 1`,
                consumer.at,
            );
            return { checked, bad: bad.length, examples: ids(bad), note: `claim-sources ${consumer.released ? "released" : "registered"} at commit ${consumer.at}, tip ${tip}` };
        },
    },
    {
        id: "K25",
        kind: "info",
        title: "memory: each live memory with a scope and a summary, born at or before the claim consumer's checkpoint and never erased, has a live descriptor",
        needs: ["kernel"],
        run: () => {
            // Not a rule at every moment: behind a registration the consumer walks the standing memories in slices, and its
            // checkpoint can stand beyond a memory whose descriptors that walk has not written yet.
            const consumer = claimConsumer();
            if (!consumer) return { checked: 0, bad: 0, note: "not applicable: no claim-sources consumer (no search route)" };
            const where = `d.object_id LIKE 'mem\\_%' ESCAPE '\\' AND d.invalidated_commit_seq IS NULL AND d.created_commit_seq<=?1 AND d.scope_id IS NOT NULL
                    AND COALESCE(json_extract(CAST(d.decision_payload AS TEXT),'$.summary'),'')<>''
                    AND NOT EXISTS(SELECT 1 FROM main.change_event e WHERE e.object_id=d.object_id AND e.change_kind='operator_remediation')`;
            const checked = one(`SELECT COUNT(*) FROM main.decisions d WHERE ${where}`, consumer.at);
            const bad = rows(
                `SELECT d.object_id, d.created_commit_seq born FROM main.decisions d WHERE ${where}
                    AND NOT EXISTS(SELECT 1 FROM temp.obs_desc o WHERE o.decision_object_id=d.object_id AND o.invalidated IS NULL)`,
                consumer.at,
            );
            return { checked, bad: bad.length, examples: ids(bad), note: `claim-sources ${consumer.released ? "released" : "registered"} at commit ${consumer.at}, tip ${tip}` };
        },
    },
    {
        id: "K16",
        kind: "break",
        title: "memory: a descriptor of a memory names a memory that exists",
        needs: ["kernel"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM temp.obs_desc WHERE decision_object_id IS NOT NULL");
            const bad = rows(
                `SELECT o.object_id, o.decision_object_id FROM temp.obs_desc o
                  WHERE o.decision_object_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM main.decisions d WHERE d.object_id=o.decision_object_id)`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "K17",
        kind: "residue",
        title: "approval: each live approval approves at least one live memory (else an approval stands for revisions that are gone)",
        needs: ["kernel"],
        run: () => {
            // The kernel ends no approval with its memory: a retirement or a correction ends the memory alone.
            const checked = one("SELECT COUNT(DISTINCT approval_object_id) FROM main.admission_decisions WHERE approval_object_id IS NOT NULL");
            const bad = rows(
                `SELECT a.object_id, COUNT(DISTINCT ad.subject_object_id) ended_subjects FROM main.object_registry a
                   JOIN main.admission_decisions ad ON ad.approval_object_id=a.object_id AND ad.subject_object_id IS NOT NULL
                  WHERE a.invalidated_commit_seq IS NULL
                    AND NOT EXISTS(SELECT 1 FROM main.admission_decisions x JOIN main.object_registry s ON s.object_id=x.subject_object_id
                                    WHERE x.approval_object_id=a.object_id AND s.invalidated_commit_seq IS NULL) GROUP BY 1`,
            );
            const revoked = one(
                `SELECT COUNT(DISTINCT ad.subject_object_id) FROM main.admission_decisions ad JOIN main.object_registry s ON s.object_id=ad.subject_object_id
                   JOIN main.object_registry a ON a.object_id=ad.approval_object_id
                  WHERE s.invalidated_commit_seq IS NULL AND a.invalidated_commit_seq IS NOT NULL`,
            );
            return { checked, bad: bad.length, examples: ids(bad), note: `${revoked} live memories whose approval has ended` };
        },
    },
    {
        id: "K18",
        kind: "break",
        title: "use record: a record's count of served memories equals its rows",
        needs: ["kernel"],
        run: () => {
            const bad = rows(
                `SELECT u.use_outcome_id, u.decision_count, (SELECT COUNT(*) FROM main.use_outcome_decisions d WHERE d.use_outcome_id=u.use_outcome_id) rows_found
                   FROM main.use_outcomes u WHERE u.decision_count<>rows_found`,
            );
            return { checked: one("SELECT COUNT(*) FROM main.use_outcomes"), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "K19",
        kind: "break",
        title: "kernel: no consumer's checkpoint, and no projection inside the kernel, stands beyond the log's tip",
        needs: ["kernel"],
        run: () => {
            const bad = rows(
                `SELECT consumer_id who, checkpoint_commit_seq at FROM main.outbox_consumers WHERE checkpoint_commit_seq>?1
                 UNION ALL SELECT 'alignment_projection_state', built_through_commit_seq FROM main.alignment_projection_state WHERE built_through_commit_seq>?1`,
                tip,
            );
            return { checked: one("SELECT COUNT(*) FROM main.outbox_consumers") + 1, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "K20",
        kind: "break",
        title: "lease: the kernel's lease file holds an epoch, and the store's writer fence is not beyond it",
        needs: ["kernel"],
        run: () => {
            const leases = leaseEpochs(join(kernelDir, "leases"));
            const fence = one("SELECT COALESCE(MAX(writer_epoch),-1) FROM main.writer_fence");
            const examples: string[] = [];
            for (const lease of leases) {
                if (lease.epoch === undefined) examples.push(`${lease.name}: not twenty digits`);
                else if (fence > lease.epoch) examples.push(`${lease.name}: lease ${lease.epoch} behind fence ${fence}`);
            }
            if (leases.length === 0 && fence >= 0) examples.push(`no lease file beside fence ${fence}`);
            if (leases.length > 1) examples.push(`${leases.length} lease files`);
            return { checked: Math.max(leases.length, 1), bad: examples.length, examples, note: `fence ${fence}, lease ${leases.map((lease) => lease.epoch).join(",")}` };
        },
    },
    {
        id: "K21",
        kind: "break",
        title: "fence: the writer epochs of the commit log never fall, and none is beyond the writer fence",
        needs: ["kernel"],
        run: () => {
            const fence = one("SELECT COALESCE(MAX(writer_epoch),-1) FROM main.writer_fence");
            const falls = rows(
                `SELECT c.commit_seq, c.writer_epoch, 'epoch fell from '||p.writer_epoch why FROM main.commit_log c JOIN main.commit_log p ON p.commit_seq=c.commit_seq-1
                  WHERE c.writer_epoch<p.writer_epoch`,
            );
            const beyond = rows("SELECT commit_seq, writer_epoch, 'beyond the fence' why FROM main.commit_log WHERE writer_epoch>?1", fence);
            return { checked: tip, bad: falls.length + beyond.length, examples: ids([...falls, ...beyond]), note: `fence ${fence}` };
        },
    },
    {
        id: "K22",
        kind: "residue",
        title: "evidence: no ingestion reservation is open on a stopped root",
        needs: ["kernel"],
        run: () => {
            const bad = rows("SELECT reservation_id, artifact_digest, state FROM main.artifact_ingestion_reservations");
            return { checked: 1, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "K23",
        kind: "break",
        title: "memory: a memory's events are numbered from 1 with no gap",
        needs: ["kernel"],
        run: () => {
            const bad = rows("SELECT decision_id, COUNT(*) n, MIN(event_ordinal) lo, MAX(event_ordinal) hi FROM main.decision_events GROUP BY 1 HAVING lo<>1 OR hi<>n");
            return { checked: one("SELECT COUNT(DISTINCT decision_id) FROM main.decision_events"), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "K24",
        kind: "break",
        title: "kernel: each commit has the receipt of its own operation at that commit",
        needs: ["kernel"],
        run: () => {
            const bad = rows(
                `SELECT c.commit_seq, c.producer FROM main.commit_log c
                  WHERE NOT EXISTS(SELECT 1 FROM main.operation_receipts r WHERE r.producer=c.producer AND r.operation_key=c.operation_key AND r.commit_seq=c.commit_seq)`,
            );
            return { checked: tip, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "E01",
        kind: "break",
        title: "erase: of a memory whose text was erased, no object file of its descriptors' evidence stands, and no payload of its search rows",
        needs: ["kernel"],
        run: () => {
            // An erase writes an `operator_remediation` event for the memory; its later steps take the object files and the
            // search's payloads, and where they did not run nothing durable says that they are owed.
            const erasedMemories = "SELECT object_id FROM main.change_event WHERE change_kind='operator_remediation'";
            const checked = one(`SELECT COUNT(*) FROM main.decisions WHERE object_id IN (${erasedMemories})`);
            const files = rows(
                `SELECT DISTINCT d.decision_object_id memory, e.artifact_digest, 'object file stands' why
                   FROM temp.obs_desc d JOIN main.evidence_meta e ON e.evidence_id=d.evidence_id JOIN temp.object_files f ON f.digest=e.artifact_digest
                  WHERE d.decision_object_id IN (${erasedMemories})
                    AND NOT EXISTS(SELECT 1 FROM main.evidence_meta x WHERE x.artifact_digest=e.artifact_digest AND x.invalidated_commit_seq IS NULL)`,
            );
            const payloads = has.search
                ? rows(
                      `SELECT DISTINCT d.decision_object_id memory, o.payload_id, 'search payload stands' why
                         FROM temp.obs_desc d JOIN s.occurrences o ON o.occurrence_id=d.occurrence_id JOIN s.payloads p ON p.payload_id=o.payload_id
                        WHERE d.decision_object_id IN (${erasedMemories})
                          AND NOT EXISTS(SELECT 1 FROM s.occurrences o2 JOIN temp.obs_desc d2 ON d2.occurrence_id=o2.occurrence_id
                                          WHERE o2.payload_id=o.payload_id AND d2.decision_object_id NOT IN (${erasedMemories}))`,
                  )
                : [];
            return { checked, bad: files.length + payloads.length, examples: ids([...files, ...payloads]) };
        },
    },
    {
        id: "M01",
        kind: "break",
        title: "memory store: SQLite's own check of the file and of every declared foreign key passes",
        needs: ["store"],
        run: () => sqlCheck("m"),
    },
    {
        id: "M02",
        kind: "residue",
        title: "session: each row of a session's own tables has that session's record (`cache_state`)",
        needs: ["store"],
        run: () => {
            // `pass_trace` and `transform_session_roots` are left out: a pass that was received and never committed writes them alone.
            let checked = 0;
            let bad = 0;
            const examples: string[] = [];
            for (const table of ["tags", "block_identities", "temporal_marks", "overlay_frontiers", "history_segments", "chunk_transcripts", "covered_system_messages"]) {
                if (!tableExists("m", table)) continue;
                const columns = rows<{ name: string }>(`SELECT name FROM m.pragma_table_info('${table}')`).map((row) => row.name);
                if (!columns.includes("session_id")) continue;
                checked += one(`SELECT COUNT(DISTINCT session_id) FROM m.${table}`);
                const orphans = rows<{ session_id: string; n: number }>(
                    `SELECT t.session_id, COUNT(*) n FROM m.${table} t WHERE NOT EXISTS(SELECT 1 FROM m.cache_state c WHERE c.session_id=t.session_id) GROUP BY 1`,
                );
                bad += orphans.length;
                for (const orphan of orphans.slice(0, 3)) examples.push(`${table} ${orphan.session_id} rows ${orphan.n}`);
            }
            return { checked, bad, examples: examples.slice(0, 3) };
        },
    },
    {
        id: "M03",
        kind: "break",
        title: "lease: the Memory Store's lease file holds an epoch, and the store's fence is not beyond it",
        needs: ["store"],
        run: () => {
            const leases = leaseEpochs(context);
            const fence = tableExists("m", "fence") ? one("SELECT COALESCE(MAX(epoch),-1) FROM m.fence") : -1;
            const examples: string[] = [];
            for (const lease of leases) {
                if (lease.epoch === undefined) examples.push(`${lease.name}: not twenty digits`);
                else if (fence > lease.epoch) examples.push(`${lease.name}: lease ${lease.epoch} behind fence ${fence}`);
            }
            if (leases.length === 0 && fence >= 0) examples.push(`no lease file beside fence ${fence}`);
            if (leases.length > 1) examples.push(`${leases.length} lease files`);
            return { checked: Math.max(leases.length, 1), bad: examples.length, examples, note: `fence ${fence}, lease ${leases.map((lease) => lease.epoch).join(",")}` };
        },
    },
    {
        id: "Q01",
        kind: "break",
        title: "queue: each capture job marked stored has the kernel's receipt for it, at the job's commit or before it, and no job names a commit beyond the kernel's tip",
        needs: ["kernel", "store"],
        run: () => {
            // A job whose receipt the kernel already held is marked with the tip of that moment, which is later than the receipt's commit.
            const checked = one("SELECT COUNT(*) FROM m.memory_capture_jobs WHERE commit_seq IS NOT NULL");
            const bad = rows(
                `SELECT j.job_id, j.commit_seq, CASE WHEN j.commit_seq>?1 THEN 'beyond the kernel tip '||?1 WHEN r.receipt_id IS NULL THEN 'no receipt' ELSE 'receipt at the later commit '||COALESCE(r.commit_seq,'none') END why
                   FROM m.memory_capture_jobs j
                   LEFT JOIN main.operation_receipts r ON r.producer='memory_capture' AND r.operation_key=j.project||':memory_capture:'||j.job_id
                  WHERE j.commit_seq IS NOT NULL AND (j.commit_seq>?1 OR r.receipt_id IS NULL OR r.commit_seq IS NULL OR r.commit_seq>j.commit_seq)`,
                tip,
            );
            const later = one(
                `SELECT COUNT(*) FROM m.memory_capture_jobs j JOIN main.operation_receipts r ON r.producer='memory_capture' AND r.operation_key=j.project||':memory_capture:'||j.job_id
                  WHERE j.commit_seq>r.commit_seq`,
            );
            return { checked, bad: bad.length, examples: ids(bad), note: `${later} jobs marked at a commit behind their receipt's` };
        },
    },
    {
        id: "Q02",
        kind: "break",
        title: "queue: each capture job the kernel holds a receipt for is marked stored (a waiting job with a receipt will be read and stored again, or waits for nothing)",
        needs: ["kernel", "store"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM main.operation_receipts WHERE producer='memory_capture'");
            const bad = rows(
                `SELECT j.job_id, r.commit_seq receipt_commit, CASE WHEN j.abandoned_at_ms IS NOT NULL THEN 'given up' ELSE 'waiting' END state
                   FROM main.operation_receipts r JOIN m.memory_capture_jobs j ON r.operation_key=j.project||':memory_capture:'||j.job_id
                  WHERE r.producer='memory_capture' AND j.commit_seq IS NULL`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "Q03",
        kind: "residue",
        title: "queue: no waiting capture job belongs to a session that was deleted",
        needs: ["kernel", "store"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM m.memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL");
            const bad = rows(
                `SELECT j.job_id, j.session_id, j.role FROM m.memory_capture_jobs j
                  WHERE j.commit_seq IS NULL AND j.abandoned_at_ms IS NULL
                    AND EXISTS(SELECT 1 FROM main.use_outcomes u WHERE u.session_id=j.session_id AND u.harness=j.harness AND u.project_digest=substr(j.project,1,64) AND u.deleted_at IS NOT NULL)
                    AND NOT EXISTS(SELECT 1 FROM main.use_outcomes u WHERE u.session_id=j.session_id AND u.harness=j.harness AND u.project_digest=substr(j.project,1,64) AND u.deleted_at IS NULL)`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "Q04",
        kind: "info",
        title: "queue: each waiting capture job belongs to a session the Memory Store has a record of",
        needs: ["store"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM m.memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL");
            const bad = rows(
                `SELECT j.session_id, COUNT(*) jobs FROM m.memory_capture_jobs j
                  WHERE j.commit_seq IS NULL AND j.abandoned_at_ms IS NULL
                    AND NOT EXISTS(SELECT 1 FROM m.cache_state c WHERE c.session_id=j.session_id) GROUP BY 1`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "Q05",
        kind: "break",
        title: "queue: no live memory was stored from a message of a session behind that session's delete (else a deleted session's words came back as a memory)",
        needs: ["kernel"],
        run: () => {
            // Capture writes the session and the message of its source into the memory's provenance.
            const checked = one("SELECT COUNT(*) FROM temp.dec_prov p WHERE p.invalidated IS NULL AND p.rationale IS NOT NULL AND json_valid(p.rationale) AND json_type(p.rationale)='object' AND json_extract(p.rationale,'$.session') IS NOT NULL");
            const bad = rows(
                `SELECT p.object_id, s.session_id, c.recorded_at-s.deleted_at ms_behind_the_delete FROM temp.dec_prov p
                   JOIN temp.deleted_sessions s ON s.session_id=json_extract(p.rationale,'$.session') AND p.scope_id='project:'||s.project_digest
                   JOIN main.commit_log c ON c.commit_seq=p.created
                  WHERE p.invalidated IS NULL AND p.rationale IS NOT NULL AND json_valid(p.rationale) AND json_type(p.rationale)='object'
                    AND c.recorded_at>s.deleted_at`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "X01",
        kind: "break",
        title: "session delete: a session whose use records are all deleted has no live captured message that was stored before the delete",
        needs: ["kernel"],
        run: () => {
            const bad = rows(
                `SELECT o.session_id, COUNT(*) live_messages_from_before_the_delete FROM temp.obs_desc o
                   JOIN temp.deleted_sessions s ON s.session_id=o.session_id AND s.project_digest=o.project_id AND s.harness=o.harness
                   JOIN main.commit_log c ON c.commit_seq=o.created
                  WHERE o.class='messages' AND o.invalidated IS NULL AND c.recorded_at<=s.deleted_at GROUP BY 1`,
            );
            return { checked: one("SELECT COUNT(*) FROM temp.deleted_sessions"), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "X04",
        kind: "info",
        title: "session delete: a deleted session has no captured message stored after its delete (else the session went on, and its use records still read deleted)",
        needs: ["kernel"],
        run: () => {
            const bad = rows(
                `SELECT o.session_id, COUNT(*) live_messages_from_after_the_delete FROM temp.obs_desc o
                   JOIN temp.deleted_sessions s ON s.session_id=o.session_id AND s.project_digest=o.project_id AND s.harness=o.harness
                   JOIN main.commit_log c ON c.commit_seq=o.created
                  WHERE o.class='messages' AND o.invalidated IS NULL AND c.recorded_at>s.deleted_at GROUP BY 1`,
            );
            return { checked: one("SELECT COUNT(*) FROM temp.deleted_sessions"), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "X02",
        kind: "residue",
        title: "session: each session with a live captured message in the kernel has a session record in the Memory Store",
        needs: ["kernel", "store"],
        run: () => {
            const checked = one("SELECT COUNT(DISTINCT session_id) FROM temp.obs_desc WHERE class='messages' AND invalidated IS NULL AND session_id IS NOT NULL");
            const bad = rows(
                `SELECT o.session_id, COUNT(*) live_messages FROM temp.obs_desc o
                  WHERE o.class='messages' AND o.invalidated IS NULL AND o.session_id IS NOT NULL
                    AND NOT EXISTS(SELECT 1 FROM m.cache_state c WHERE c.session_id=o.session_id)
                    AND NOT EXISTS(SELECT 1 FROM m.transform_session_roots t WHERE t.session_id=o.session_id) GROUP BY 1`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "U01",
        kind: "break",
        title: "session delete: a session whose use records are all deleted has no session record in the Memory Store from before the delete",
        needs: ["kernel", "store"],
        run: () => {
            const bad = rows(
                `SELECT s.session_id, c.last_activity_at, s.deleted_at FROM temp.deleted_sessions s JOIN m.cache_state c ON c.session_id=s.session_id
                  WHERE c.last_activity_at IS NULL OR c.last_activity_at<=s.deleted_at`,
            );
            return { checked: one("SELECT COUNT(*) FROM temp.deleted_sessions"), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "U02",
        kind: "info",
        title: "use record: each session with a use record that is not deleted has a session record in the Memory Store",
        needs: ["kernel", "store"],
        run: () => {
            const bad = rows(
                `SELECT u.session_id, COUNT(*) use_records FROM main.use_outcomes u
                  WHERE u.deleted_at IS NULL AND NOT EXISTS(SELECT 1 FROM m.cache_state c WHERE c.session_id=u.session_id) GROUP BY 1`,
            );
            return { checked: one("SELECT COUNT(DISTINCT session_id) FROM main.use_outcomes WHERE deleted_at IS NULL"), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "D01",
        kind: "residue",
        title: "session delete: no noted deletion of a session waits under `context/deletions`",
        needs: [],
        run: () => {
            const dir = join(context, "deletions");
            const notes = existsSync(dir) ? readdirSync(dir).filter((name) => name.endsWith(".json")) : [];
            const examples: string[] = [];
            for (const name of notes.slice(0, 3)) {
                let session = "?";
                try {
                    session = String(JSON.parse(readFileSync(join(dir, name), "utf8")).sessionId);
                } catch {
                    session = "unreadable";
                }
                const standing = has.store && session !== "?" ? one("SELECT COUNT(*) FROM m.cache_state WHERE session_id=?", session) : 0;
                examples.push(`${name} session ${session} ${standing > 0 ? "still has its record" : "has no record left"}`);
            }
            return { checked: 1, bad: notes.length, examples };
        },
    },
    {
        id: "X03",
        kind: "break",
        title: "descriptor: a live descriptor's evidence row is live and holds the digest the descriptor names",
        needs: ["kernel"],
        run: () => {
            const checked = one("SELECT COUNT(*) FROM temp.obs_desc WHERE invalidated IS NULL");
            const bad = rows(
                `SELECT o.object_id, CASE WHEN e.evidence_id IS NULL THEN 'no evidence row' WHEN e.invalidated_commit_seq IS NOT NULL THEN 'evidence ended at '||e.invalidated_commit_seq ELSE 'digest differs' END why
                   FROM temp.obs_desc o LEFT JOIN main.evidence_meta e ON e.evidence_id=o.evidence_id
                  WHERE o.invalidated IS NULL AND (e.evidence_id IS NULL OR e.invalidated_commit_seq IS NOT NULL
                     OR (o.artifact_digest IS NOT NULL AND e.artifact_digest IS NOT o.artifact_digest))`,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "S01",
        kind: "break",
        title: "search: the selected family stands and holds a projection file",
        needs: [],
        run: () => {
            if (!existsSync(profilePath)) return { checked: 0, bad: 0, note: `no search profile; ${families.length} family directories` };
            const examples: string[] = [];
            if (profileProblem) examples.push(`search-profile.json ${profileProblem}`);
            else if (!selectedFamily || !families.includes(selectedFamily)) examples.push(`selected family ${selectedFamily} has no directory`);
            else if (!searchPath) examples.push(`selected family ${selectedFamily} holds no search.sqlite`);
            return { checked: 1, bad: examples.length, examples };
        },
    },
    {
        id: "S02",
        kind: "break",
        title: "search: SQLite's own check of the projection file and of every declared foreign key passes",
        needs: ["search"],
        run: () => sqlCheck("s"),
    },
    {
        id: "S03",
        kind: "break",
        title: "search: the projection was built from this kernel store (the same incarnation)",
        needs: ["kernel", "search"],
        run: () => {
            const bad = rows(
                `SELECT p.kernel_incarnation_id projection, k.database_incarnation_id kernel FROM s.projection_identity p, main.kernel_format_marker k
                  WHERE p.kernel_incarnation_id IS NOT k.database_incarnation_id`,
            );
            return { checked: 1, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "S04",
        kind: "break",
        title: "search: the projection's checkpoint is not beyond the kernel's tip, and its snapshot not beyond its checkpoint",
        needs: ["kernel", "search"],
        run: () => {
            const row = rows<{ snapshot_commit_seq: number; checkpoint_commit_seq: number }>("SELECT snapshot_commit_seq, checkpoint_commit_seq FROM s.projection_checkpoint")[0];
            if (!row) return { checked: 0, bad: 1, examples: ["no checkpoint row"] };
            const examples: string[] = [];
            if (row.checkpoint_commit_seq > tip) examples.push(`checkpoint ${row.checkpoint_commit_seq} beyond tip ${tip}`);
            if (row.snapshot_commit_seq > row.checkpoint_commit_seq) examples.push(`snapshot ${row.snapshot_commit_seq} beyond checkpoint ${row.checkpoint_commit_seq}`);
            return { checked: 1, bad: examples.length, examples, note: `checkpoint ${row.checkpoint_commit_seq}, tip ${tip}, behind by ${tip - row.checkpoint_commit_seq}` };
        },
    },
    {
        id: "S05",
        kind: "break",
        title: "search: each live row of the search names a kernel object that still stood at the projection's checkpoint (else a row for a memory that no longer stands)",
        needs: ["kernel", "search"],
        run: () => {
            const checkpoint = one("SELECT COALESCE(MAX(checkpoint_commit_seq),0) FROM s.projection_checkpoint");
            const checked = one("SELECT COUNT(*) FROM s.occurrences o WHERE NOT EXISTS(SELECT 1 FROM s.occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)");
            const bad = rows(
                `SELECT o.occurrence_id, o.class, CASE WHEN r.object_id IS NULL THEN 'no kernel object' ELSE 'object ended at commit '||r.invalidated_commit_seq END why
                   FROM s.occurrences o LEFT JOIN main.object_registry r ON r.object_id=o.source_object_id
                  WHERE NOT EXISTS(SELECT 1 FROM s.occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)
                    AND (r.object_id IS NULL OR (r.invalidated_commit_seq IS NOT NULL AND r.invalidated_commit_seq<=?1))`,
                checkpoint,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "S06",
        kind: "break",
        title: "search: each kernel descriptor that stood at the projection's checkpoint has its live row in the search (else a memory the search cannot find)",
        needs: ["kernel", "search"],
        run: () => {
            const checkpoint = one("SELECT COALESCE(MAX(checkpoint_commit_seq),0) FROM s.projection_checkpoint");
            const checked = one("SELECT COUNT(*) FROM temp.obs_desc WHERE occurrence_id IS NOT NULL AND created<=?1 AND (invalidated IS NULL OR invalidated>?1)", checkpoint);
            const bad = rows(
                `SELECT d.object_id, d.class, CASE WHEN o.occurrence_id IS NULL THEN 'no row' ELSE 'row is ended in the search' END why
                   FROM temp.obs_desc d LEFT JOIN s.occurrences o ON o.occurrence_id=d.occurrence_id
                  WHERE d.occurrence_id IS NOT NULL AND d.created<=?1 AND (d.invalidated IS NULL OR d.invalidated>?1)
                    AND (o.occurrence_id IS NULL OR EXISTS(SELECT 1 FROM s.occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id))`,
                checkpoint,
            );
            return { checked, bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "S07",
        kind: "break",
        title: "search: each row's evidence exists in the kernel with the digest the row records",
        needs: ["kernel", "search"],
        run: () => {
            const bad = rows(
                `SELECT o.occurrence_id, CASE WHEN e.evidence_id IS NULL THEN 'no evidence row' ELSE 'digest differs' END why
                   FROM s.occurrences o LEFT JOIN main.evidence_meta e ON e.evidence_id=o.source_evidence_id
                  WHERE e.evidence_id IS NULL OR e.artifact_digest IS NOT o.source_artifact_digest`,
            );
            return { checked: one("SELECT COUNT(*) FROM s.occurrences"), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "S08",
        kind: "residue",
        title: "search: each stored payload is used by a live row (else the search file keeps the text of what ended)",
        needs: ["search"],
        run: () => {
            // The product reclaims the payload of an ended `messages` row in a later pass; an ended row of another class keeps its payload until the family is rebuilt.
            const bad = rows<{ payload_id: string; byte_length: number; why: string; classes: string | null }>(
                `SELECT p.payload_id, p.byte_length, CASE WHEN EXISTS(SELECT 1 FROM s.occurrences o WHERE o.payload_id=p.payload_id) THEN 'used by ended rows alone' ELSE 'used by no row' END why,
                        (SELECT group_concat(DISTINCT o.class) FROM s.occurrences o WHERE o.payload_id=p.payload_id) classes
                   FROM s.payloads p WHERE NOT EXISTS(SELECT 1 FROM s.occurrences o WHERE o.payload_id=p.payload_id
                        AND NOT EXISTS(SELECT 1 FROM s.occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id))`,
            );
            const messagesOnly = bad.filter((row) => row.classes === "messages").length;
            const bytes = bad.reduce((sum, row) => sum + row.byte_length, 0);
            return { checked: one("SELECT COUNT(*) FROM s.payloads"), bad: bad.length, examples: ids(bad), note: `${bytes} bytes; ${messagesOnly} of typed messages (a later pass takes them), ${bad.length - messagesOnly} of other classes (kept until a rebuild)` };
        },
    },
    {
        id: "S09",
        kind: "break",
        title: "search: the words index holds exactly the live rows",
        needs: ["search"],
        run: () => {
            if (!tableExists("s", "lexical_content")) return { checked: 0, bad: 0, note: "no lexical_content table" };
            const extra = rows(
                `SELECT l.c2 occurrence_id, 'indexed but not a live row' why FROM s.lexical_content l
                  WHERE NOT EXISTS(SELECT 1 FROM s.occurrences o WHERE o.occurrence_id=l.c2)
                     OR EXISTS(SELECT 1 FROM s.occurrence_tombstones t WHERE t.occurrence_id=l.c2)`,
            );
            const missing = rows(
                `SELECT o.occurrence_id, 'live row not indexed' why FROM s.occurrences o
                  WHERE NOT EXISTS(SELECT 1 FROM s.occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)
                    AND NOT EXISTS(SELECT 1 FROM s.lexical_content l WHERE l.c2=o.occurrence_id)`,
            );
            const twice = rows("SELECT c2 occurrence_id, 'indexed '||COUNT(*)||' times' why FROM s.lexical_content GROUP BY 1 HAVING COUNT(*)>1");
            return { checked: one("SELECT COUNT(*) FROM s.lexical_content"), bad: extra.length + missing.length + twice.length, examples: ids([...extra, ...missing, ...twice]) };
        },
    },
    {
        id: "S10",
        kind: "break",
        title: "search: each live row of a class that takes a vector, whose kernel object stands at the tip, has a vector or a job that will make one",
        needs: ["kernel", "search"],
        run: () => {
            // `raw_tool_spans` and `repository_documents` are found by words alone, and a projection with no vector generation queues no job.
            if (one("SELECT COUNT(*) FROM s.vector_generations") === 0) return { checked: 0, bad: 0, note: "not applicable: no vector generation" };
            // A row whose object ended behind the projection's checkpoint has its job made obsolete ahead of its own end in the search.
            const where = `o.class NOT IN ('raw_tool_spans','repository_documents') AND r.invalidated_commit_seq IS NULL
                    AND NOT EXISTS(SELECT 1 FROM s.occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)`;
            const bad = rows(
                `SELECT o.occurrence_id, o.class FROM s.occurrences o JOIN main.object_registry r ON r.object_id=o.source_object_id
                  WHERE ${where}
                    AND NOT EXISTS(SELECT 1 FROM s.occurrence_vectors v WHERE v.occurrence_id=o.occurrence_id)
                    AND NOT EXISTS(SELECT 1 FROM s.embedding_jobs j WHERE j.occurrence_id=o.occurrence_id AND j.state NOT IN ('obsolete'))`,
            );
            return { checked: one(`SELECT COUNT(*) FROM s.occurrences o JOIN main.object_registry r ON r.object_id=o.source_object_id WHERE ${where}`), bad: bad.length, examples: ids(bad) };
        },
    },
    {
        id: "S11",
        kind: "residue",
        title: "search: no family directory stands beside the selected one",
        needs: [],
        run: () => {
            const others = families.filter((family) => family !== selectedFamily);
            const withFile = others.filter((family) => existsSync(join(familiesDir, family, "search", "search.sqlite")));
            return { checked: families.length, bad: others.length, examples: others.slice(0, 3), note: `${others.length} other families, ${withFile.length} of them with a projection file` };
        },
    },
    {
        id: "S12",
        kind: "break",
        title: "lease: the selected family's lease file holds an epoch, and the projection's fence is not beyond it",
        needs: ["search"],
        run: () => {
            const leases = leaseEpochs(join(familiesDir, selectedFamily as string, "search"));
            const fence = tableExists("s", "fence") ? one("SELECT COALESCE(MAX(epoch),-1) FROM s.fence") : -1;
            const examples: string[] = [];
            for (const lease of leases) {
                if (lease.epoch === undefined) examples.push(`${lease.name}: not twenty digits`);
                else if (fence > lease.epoch) examples.push(`${lease.name}: lease ${lease.epoch} behind fence ${fence}`);
            }
            if (leases.length === 0 && fence >= 0) examples.push(`no lease file beside fence ${fence}`);
            return { checked: Math.max(leases.length, 1), bad: examples.length, examples, note: `fence ${fence}, lease ${leases.map((lease) => lease.epoch).join(",")}` };
        },
    },
    {
        id: "S13",
        kind: "break",
        title: "search: the lifecycle's intent record names this kernel store, an attempt whose receipt the kernel holds, and a consumer that the kernel knows",
        needs: ["kernel"],
        run: () => {
            // `search-lifecycle/intent.json` stands beside `eidnara` in the data root; a copy of `eidnara` that is put back alone leaves it ahead of the kernel.
            const path = join(root, "search-lifecycle", "intent.json");
            if (!existsSync(path)) return { checked: 0, bad: 0, note: "no lifecycle intent record" };
            let intent: Record<string, unknown> | undefined;
            try {
                // The record stands bare while a replacement is in work, and under `current` in the other roots read.
                const record = JSON.parse(readFileSync(path, "utf8"));
                intent = record.current ?? (typeof record.attempt_id === "string" ? record : undefined);
            } catch (error) {
                return { checked: 1, bad: 1, examples: [`unreadable: ${String(error).slice(0, 60)}`] };
            }
            if (!intent || typeof intent !== "object") return { checked: 1, bad: 0, note: "a record with no current intent" };
            const examples: string[] = [];
            const incarnation = rows<{ id: string }>("SELECT database_incarnation_id id FROM main.kernel_format_marker")[0]?.id;
            if (typeof intent.kernel_incarnation_id === "string" && intent.kernel_incarnation_id !== incarnation) examples.push(`the intent names the kernel ${intent.kernel_incarnation_id}, this one is ${incarnation}`);
            if (typeof intent.attempt_id === "string" && one("SELECT COUNT(*) FROM main.operation_receipts WHERE operation_key=?", intent.attempt_id) === 0) examples.push(`the kernel holds no receipt of the attempt ${intent.attempt_id}`);
            const consumer = (intent.consumer as { consumer_id?: unknown } | undefined)?.consumer_id;
            if (typeof consumer === "string" && one("SELECT COUNT(*) FROM main.outbox_consumers WHERE consumer_id=?", consumer) === 0 && one("SELECT COUNT(*) FROM main.commit_log WHERE operation_key LIKE ?", `%:${consumer}@%`) === 0)
                examples.push(`the kernel knows no consumer ${consumer}`);
            return { checked: 1, bad: examples.length, examples, note: `attempt ${String(intent.attempt_id)}, transition ${String(intent.transition)}` };
        },
    },
    {
        id: "S14",
        kind: "break",
        title: "search: a rebuild that the lifecycle's record holds in work has an episode of its allowance left",
        needs: [],
        run: () => {
            // A record in work stands bare in `search-lifecycle/intent.json`; a completed one stands under `current`.
            const path = join(root, "search-lifecycle", "intent.json");
            if (!existsSync(path)) return { checked: 0, bad: 0, note: "no lifecycle intent record" };
            let record: Record<string, unknown>;
            try {
                record = JSON.parse(readFileSync(path, "utf8"));
            } catch (error) {
                return { checked: 1, bad: 1, examples: [`unreadable: ${String(error).slice(0, 60)}`] };
            }
            if (record.current !== undefined || typeof record.attempt_id !== "string") return { checked: 1, bad: 0, note: "no rebuild in work" };
            const episodes = record.episodes as { allowance?: number; consumed?: number; deadline?: number } | undefined;
            const spent = typeof episodes?.allowance === "number" && typeof episodes?.consumed === "number" && episodes.consumed >= episodes.allowance;
            const staged = typeof record.staged_seed_digest === "string";
            return {
                checked: 1,
                bad: spent ? 1 : 0,
                examples: spent ? [`attempt ${record.attempt_id}: ${episodes?.consumed} of ${episodes?.allowance} episodes consumed, ${staged ? "a staged seed (left for the operator)" : "no staged seed (renewed at its deadline)"}, deadline ${new Date(episodes?.deadline ?? 0).toISOString()}`] : [],
                note: `in work: attempt ${record.attempt_id}, ${episodes?.consumed} of ${episodes?.allowance} episodes consumed`,
            };
        },
    },
    {
        id: "F01",
        kind: "residue",
        title: "run record: a stopped root's lifecycle record does not say that a daemon runs",
        needs: [],
        run: () => {
            const path = join(root, "eidnara", "run", "host-lifecycle.json");
            if (!existsSync(path)) return { checked: 0, bad: 0, note: "no lifecycle record" };
            try {
                const record = JSON.parse(readFileSync(path, "utf8"));
                const running = record.phase === "running";
                return { checked: 1, bad: running ? 1 : 0, examples: running ? [`phase running, pid ${record.pid}`] : [], note: `phase ${record.phase}` };
            } catch (error) {
                return { checked: 1, bad: 1, examples: [`unreadable: ${String(error).slice(0, 60)}`] };
            }
        },
    },
    {
        id: "F02",
        kind: "info",
        title: "logs: no store of a stopped root holds an unapplied write-ahead log",
        needs: [],
        run: () => {
            const candidates = [join(kernelDir, "kernel.sqlite-wal"), join(context, "store.db-wal"), ...(searchSource ? [`${searchSource}-wal`] : [])];
            const nonEmpty = candidates.filter((path) => existsSync(path) && statSync(path).size > 0);
            return { checked: candidates.length, bad: nonEmpty.length, examples: nonEmpty.map((path) => `${path.slice(root.length + 1)} ${statSync(path).size} bytes`).slice(0, 3) };
        },
    },
];

// ---- the run -------------------------------------------------------------------------------------------------------
const results: Result[] = [];
for (const rule of rules) {
    if (only && !only.has(rule.id)) continue;
    const missing = rule.needs.filter((store) => !has[store]);
    if (missing.length > 0) {
        results.push({ rule: rule.id, kind: rule.kind, title: rule.title, checked: 0, bad: 0, examples: [], note: `not applicable: no ${missing.join(", ")} store` });
        continue;
    }
    try {
        const ruleStarted = performance.now();
        const outcome = rule.run();
        results.push({
            ms: Math.round(performance.now() - ruleStarted),
            rule: rule.id,
            kind: rule.kind,
            title: rule.title,
            checked: outcome.checked,
            bad: outcome.bad,
            examples: (outcome.examples ?? []).slice(0, 3).map((example) => (typeof example === "string" ? example : Object.values(example as Record<string, unknown>).join(" "))),
            note: outcome.note,
        });
    } catch (error) {
        results.push({ rule: rule.id, kind: rule.kind, title: rule.title, checked: 0, bad: 1, examples: [`the check itself failed: ${String(error).slice(0, 160)}`] });
    }
}
endPhase("rules");
const sizes = {
    commits: tip,
    memories: has.kernel ? one("SELECT COUNT(*) FROM main.decisions WHERE object_id LIKE 'mem\\_%' ESCAPE '\\'") : 0,
    live_memories: has.kernel ? one("SELECT COUNT(*) FROM main.decisions WHERE object_id LIKE 'mem\\_%' ESCAPE '\\' AND invalidated_commit_seq IS NULL") : 0,
    objects: has.kernel ? one("SELECT COUNT(*) FROM main.object_registry") : 0,
    evidence_rows: has.kernel ? one("SELECT COUNT(*) FROM main.evidence_meta") : 0,
    object_files: objectFiles.length,
    sessions: has.store ? one("SELECT COUNT(*) FROM m.cache_state") : 0,
    capture_jobs: has.store ? one("SELECT COUNT(*) FROM m.memory_capture_jobs") : 0,
    search_rows: has.search ? one("SELECT COUNT(*) FROM s.occurrences") : 0,
    families: families.length,
};
const elapsedMs = Math.round(performance.now() - started);
const peakRssMb = Math.round(process.resourceUsage().maxRSS / 1024);
const summary = {
    root,
    stores: has,
    sizes,
    rules: results.length,
    broken: results.filter((result) => result.bad > 0 && result.kind === "break").map((result) => result.rule),
    residue: results.filter((result) => result.bad > 0 && result.kind === "residue").map((result) => result.rule),
    info: results.filter((result) => result.bad > 0 && result.kind === "info").map((result) => result.rule),
    elapsed_ms: elapsedMs,
    phases_ms: phases,
    peak_rss_mb: peakRssMb,
};
if (asJson) {
    console.log(JSON.stringify({ summary, results }));
} else {
    console.log(`rootcheck ${root}`);
    console.log(`  stores: kernel ${has.kernel ? "yes" : "no"}, memory store ${has.store ? "yes" : "no"}, search ${has.search ? "yes" : "no"}; ${JSON.stringify(sizes)}`);
    for (const result of results) {
        const mark = result.bad === 0 ? "ok  " : result.kind === "break" ? "BAD " : result.kind === "residue" ? "LEFT" : "note";
        console.log(`  ${mark} ${result.rule} ${result.title}: checked ${result.checked}, breaks ${result.bad}${result.note ? ` (${result.note})` : ""}`);
        for (const example of result.examples) console.log(`         e.g. ${example}`);
    }
    console.log(`  ${summary.broken.length} rules broken, ${summary.residue.length} with residue, ${summary.info.length} notes; ${elapsedMs} ms, peak ${peakRssMb} MB`);
}
db.close();
process.exit(summary.broken.length > 0 ? 1 : 0);
