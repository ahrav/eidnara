// What the stores under a data root hold of each made-up word: bun scan.ts <dataRoot> <names,comma> <mark> [<mark> ...]
// For each mark: the Kernel's decisions whose payload holds it (id, kind, owner by scope, live or ended), the capture
// queue's rows of the store (queue key, harness, session, state), and the count of rows of every other table and column
// that holds the mark. Read-only: each file is opened for reading, and nothing is written.
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";

export function principalEntity(name: string): string {
    const bytes = Buffer.from(name, "utf8");
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(bytes.length));
    return `principal:${createHash("sha256").update(Buffer.concat([Buffer.from("eidnara.principal.v1", "ascii"), length, bytes])).digest("hex")}`;
}

export interface Held {
    mark: string;
    decisions: Array<{ id: string; kind: string; owner: string; live: boolean; summary: string }>;
    jobs: Array<{ queue: string; harness: string; session: string; role: string; state: string; textHolds: boolean; error: string | null }>;
    elsewhere: Record<string, number>;
}

export function scan(dataRoot: string, names: string[], marks: string[]): { held: Held[]; queues: Array<Record<string, unknown>> } {
    const owners = new Map(names.map((n) => [principalEntity(n), n] as const));
    const ownerOf = (scope: string | null): string => {
        if (!scope) return "(no scope)";
        const at = scope.indexOf(":principal:");
        if (at < 0) return scope.startsWith("project:") ? "project" : scope.slice(0, 24);
        const entity = scope.slice(at + 1);
        return owners.get(entity) ?? `unknown name ${entity.slice(10, 18)}`;
    };
    const queueOf = (key: string): string => {
        const at = key.indexOf(":");
        if (at < 0) return `${key.slice(0, 8)} project`;
        const term = key.slice(at + 1);
        for (const [entity, name] of owners) if (term === entity || term === entity.slice("principal:".length) || term.endsWith(entity.slice("principal:".length))) return `${key.slice(0, 8)} ${name}`;
        return `${key.slice(0, 8)} unknown name ${term.slice(0, 20)}`;
    };
    const held: Held[] = marks.map((mark) => ({ mark, decisions: [], jobs: [], elsewhere: {} }));
    const queues: Array<Record<string, unknown>> = [];
    const kernelFile = `${dataRoot}/eidnara/context/kernel/kernel.sqlite`;
    const storeFile = `${dataRoot}/eidnara/context/store.db`;
    for (const file of [kernelFile, storeFile]) {
        if (!existsSync(file)) continue;
        const db = new Database(file, { readonly: true });
        db.run("PRAGMA busy_timeout = 5000");
        const tables = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all().map((t) => t.name);
        for (const h of held) {
            const like = `%${h.mark}%`;
            for (const table of tables) {
                const columns = db.query<{ name: string }, []>(`PRAGMA table_info(${table})`).all().map((c) => c.name);
                if (file === kernelFile && table === "decisions") {
                    const rows = db
                        .query<{ object_id: string; decision_kind: string; scope_id: string | null; invalidated_commit_seq: number | null; payload: string }, [string]>(
                            "SELECT object_id, decision_kind, scope_id, invalidated_commit_seq, CAST(decision_payload AS TEXT) AS payload FROM decisions WHERE CAST(decision_payload AS TEXT) LIKE ? ORDER BY created_commit_seq",
                        )
                        .all(like);
                    for (const r of rows) {
                        let summary = r.payload.slice(0, 160);
                        try {
                            summary = String((JSON.parse(r.payload) as { summary?: string }).summary ?? summary).slice(0, 160);
                        } catch {
                            /* kept as it came */
                        }
                        h.decisions.push({ id: r.object_id, kind: r.decision_kind, owner: ownerOf(r.scope_id), live: r.invalidated_commit_seq === null, summary });
                    }
                    continue;
                }
                if (file === storeFile && table === "memory_capture_jobs") {
                    const rows = db
                        .query<{ project: string; harness: string; session_id: string; role: string; text: string; prepared_json: string | null; commit_seq: number | null; abandoned_at_ms: number | null; last_error: string | null }, [string, string]>(
                            "SELECT project, harness, session_id, role, text, prepared_json, commit_seq, abandoned_at_ms, last_error FROM memory_capture_jobs WHERE text LIKE ? OR COALESCE(prepared_json,'') LIKE ?",
                        )
                        .all(like, like);
                    for (const r of rows)
                        h.jobs.push({ queue: queueOf(r.project), harness: r.harness, session: r.session_id, role: r.role, state: r.commit_seq !== null ? "done" : r.abandoned_at_ms !== null ? "abandoned" : r.prepared_json !== null ? "prepared" : "waiting", textHolds: r.text.includes(h.mark), error: r.last_error });
                    continue;
                }
                const holds = columns.map((c) => `CAST("${c}" AS TEXT) LIKE ?1`);
                if (holds.length === 0) continue;
                const count = db.query<{ count: number }, [string]>(`SELECT count(*) AS count FROM "${table}" WHERE ${holds.join(" OR ")}`).get(like)?.count ?? 0;
                if (count > 0) h.elsewhere[`${file === kernelFile ? "kernel" : "store"}.${table}`] = count;
            }
        }
        if (file === storeFile && tables.includes("memory_capture_jobs"))
            for (const q of db
                .query<Record<string, unknown>, []>(
                    "SELECT project AS queue, harness, session_id AS session, sum(commit_seq IS NULL AND abandoned_at_ms IS NULL) AS waiting, sum(commit_seq IS NOT NULL) AS done, sum(abandoned_at_ms IS NOT NULL) AS abandoned, group_concat(DISTINCT last_error) AS errors FROM memory_capture_jobs GROUP BY project, harness, session_id",
                )
                .all())
                queues.push({ ...q, queue: queueOf(String(q.queue)) });
        db.close();
    }
    return { held, queues };
}

if (import.meta.main) {
    const [dataRoot, names, ...marks] = process.argv.slice(2) as [string, string, ...string[]];
    console.log(JSON.stringify(scan(dataRoot, names.split(",").filter(Boolean), marks), null, 1));
}
