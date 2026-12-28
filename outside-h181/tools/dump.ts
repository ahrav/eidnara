// dump.ts DATA_ROOT OUT.json: every memory record of the kernel store under DATA_ROOT with every field the store
// holds of it, read from kernel.sqlite with a read-only connection. The ground truth of seat h181's table.
import { Database } from "bun:sqlite";
import { writeFileSync } from "node:fs";
import { join } from "node:path";

const [root, out] = process.argv.slice(2) as [string, string];
const db = new Database(join(root, "eidnara/context/kernel/kernel.sqlite"), { readonly: true });
const text = (value: unknown): unknown => (value instanceof Uint8Array ? new TextDecoder().decode(value) : value);
const all = <T>(sql: string, ...params: unknown[]): T[] => db.query(sql).all(...(params as never[])) as T[];
const json = (value: unknown): unknown => {
    try {
        return JSON.parse(String(text(value)));
    } catch {
        return null;
    }
};

type Row = Record<string, unknown>;
const commits = new Map<number, Row>(all<Row>("select * from commit_log").map((row) => [row.commit_seq as number, row]));
const objects = new Map<string, Row>(all<Row>("select * from object_registry").map((row) => [row.object_id as string, row]));
const decisions = new Map<string, Row>(all<Row>("select * from decisions").map((row) => [row.object_id as string, row]));
// A correction names the one record it replaced in its own change event; a merge names several, and its survivor
// starts a chain of its own, so the survivor's key is its own id.
const replacedBy = new Map<string, string[]>();
for (const row of all<Row>("select object_id, payload from change_event where change_kind='decision_correct' order by commit_seq, ordinal")) {
    const replaced = (json(row.payload) as Row | null)?.replaced_object_id;
    if (typeof replaced === "string") replacedBy.set(row.object_id as string, [...(replacedBy.get(row.object_id as string) ?? []), replaced]);
}
const predecessorOf = new Map<string, string>();
const mergedInto = new Map<string, string[]>();
for (const [id, replaced] of replacedBy) {
    if (replaced.length === 1) predecessorOf.set(id, replaced[0] as string);
    else mergedInto.set(id, replaced);
}
const scopeProject = new Map<string, string>(all<Row>("select scope_id, exact_value from scope_term where dimension='project'").map((row) => [row.scope_id as string, row.exact_value as string]));

const records = [];
for (const object of objects.values()) {
    if (object.domain_id !== "memory" || object.object_kind !== "decision") continue;
    const id = object.object_id as string;
    const decision = decisions.get(id) as Row;
    const payload = json(decision.decision_payload) as { summary?: string; rationale?: string } | null;
    const rationaleRecord = payload?.rationale ? json(payload.rationale) : null;
    // the chain of what this record replaced, oldest first, and the key: the first id of the chain
    const earlier: string[] = [];
    for (let at = predecessorOf.get(id); at !== undefined; at = predecessorOf.get(at)) earlier.unshift(at);
    let head = id;
    while (objects.get(head)?.superseded_by) head = objects.get(head)?.superseded_by as string;
    const admissions = all<Row>("select * from admission_decisions where subject_object_id=? order by commit_seq", id).map((row) => ({
        event_kind: row.event_kind,
        disposition: row.disposition,
        maturity: row.maturity,
        effective_maturity: row.effective_maturity,
        visibility: row.visibility,
        outcome: row.outcome,
        source_class: row.source_class,
        taint_class: row.taint_class,
        approval_object_id: row.approval_object_id,
        reason: row.reason,
        decided_at: row.decided_at,
        commit_seq: row.commit_seq,
        actor: commits.get(row.commit_seq as number)?.actor,
        cause: commits.get(row.commit_seq as number)?.cause,
    }));
    const approvalId = id.replace(/^mem_/, "stm_");
    const approval = objects.get(approvalId);
    const changes = all<Row>("select commit_seq, change_kind, payload from change_event where object_id=? order by commit_seq, ordinal", id).map((row) => ({
        commit_seq: row.commit_seq,
        change_kind: row.change_kind,
        replaced_object_id: (json(row.payload) as Row | null)?.replaced_object_id ?? null,
        audit: (json(row.payload) as Row | null)?.audit ?? null,
    }));
    const created = commits.get(object.created_commit_seq as number) as Row;
    const invalidated = object.invalidated_commit_seq === null ? null : (commits.get(object.invalidated_commit_seq as number) as Row);
    records.push({
        object_id: id,
        key: earlier[0] ?? id,
        head_id: head,
        is_head: head === id,
        earlier,
        merged_from: mergedInto.get(id) ?? [],
        object,
        decision: { ...decision, decision_payload: undefined },
        summary: payload?.summary ?? null,
        rationale: payload?.rationale ?? null,
        rationale_record: rationaleRecord && typeof rationaleRecord === "object" ? rationaleRecord : null,
        project_digest: scopeProject.get(decision.scope_id as string) ?? null,
        created: { recorded_at: created.recorded_at, producer: created.producer, actor: created.actor, cause: created.cause, writer_epoch: created.writer_epoch },
        invalidated: invalidated && { recorded_at: invalidated.recorded_at, producer: invalidated.producer, actor: invalidated.actor, cause: invalidated.cause },
        admissions,
        approval: approval ? { object: approval, payload: json((decisions.get(approvalId) as Row).decision_payload) } : null,
        changes,
        served_to_sessions: all<Row>("select count(*) n from use_outcome_decisions where object_id=?", id)[0]?.n,
    });
}
writeFileSync(out, JSON.stringify({ root, tip_commit_seq: Math.max(...commits.keys()), records }, null, 1));
const live = records.filter((record) => record.object.invalidated_commit_seq === null);
console.log(`records ${records.length}, live ${live.length}, heads ${records.filter((record) => record.is_head).length}, projects ${new Set(records.map((record) => record.project_digest)).size}`);
