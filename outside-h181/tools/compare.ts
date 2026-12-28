// compare.ts DUMP.json READOUT.json [VERSION_TAG]: the table of seat h181. One row a stored field of a memory record;
// for the records that the walk read under the bindings whose name holds VERSION_TAG (default ".v1.p-one"), the count
// for which the Read answer carries the stored value whole, changed, or not at all, and the count that hold no value.
const [dumpPath, readoutPath, tag = ".v1.p-one"] = process.argv.slice(2) as [string, string, string?];
const dump = JSON.parse(await Bun.file(dumpPath).text());
const readout = JSON.parse(await Bun.file(readoutPath).text());

type Stored = any;
type Read = { key: string; revision: number; find_label?: string; raw: string; read: any };
const byKey = new Map<string, Stored>();
for (const record of dump.records) if (record.is_head) byKey.set(record.key, record);
const reads: Read[] = [];
for (const [name, binding] of Object.entries<any>(readout.bindings)) if (name.includes(tag)) reads.push(...binding.records.filter((r: any) => r.outcome === "content"));

type Verdict = "whole" | "changed" | "absent" | "none";
interface Field {
    name: string;
    stored: string;
    member: string;
    judge(s: Stored, r: Read): Verdict;
}
const inRaw = (r: Read, value: unknown): boolean => value !== null && value !== undefined && r.raw.includes(JSON.stringify(String(value)).slice(1, -1));
const absentUnlessRaw = (value: (s: Stored) => unknown) => (s: Stored, r: Read): Verdict => {
    const v = value(s);
    if (v === null || v === undefined || v === "") return "none";
    return inRaw(r, v) ? "whole" : "absent";
};
const same = (stored: (s: Stored) => unknown, answered: (r: Read) => unknown) => (s: Stored, r: Read): Verdict => {
    const v = stored(s);
    if (v === null || v === undefined) return "none";
    const a = answered(r);
    return a === undefined ? "absent" : a === v ? "whole" : "changed";
};
const last = (s: Stored) => s.admissions.at(-1) ?? {};
const mark = (s: Stored) => s.admissions.filter((a: any) => a.event_kind === "mark_stale" || a.event_kind === "explicit_reject").at(-1);

const FIELDS: Field[] = [
    { name: "text: summary", stored: "decisions.decision_payload.summary", member: "content.summary", judge: same((s) => s.summary, (r) => r.read.content.summary) },
    { name: "text: rationale (as stored)", stored: "decisions.decision_payload.rationale", member: "content.rationale", judge: (s, r) => (s.rationale === "" ? "none" : r.read.content.rationale === s.rationale ? "whole" : "changed") },
    { name: "capture record: quote", stored: "rationale JSON `quote`", member: "content.rationale (the quote alone)", judge: (s, r) => (!s.rationale_record ? "none" : r.read.content.rationale === s.rationale_record.quote ? "whole" : r.read.content.rationale.includes(s.rationale_record.quote) ? "changed" : "absent") },
    { name: "capture record: speaker (whose words)", stored: "rationale JSON `speaker`", member: "none", judge: (s, r) => (!s.rationale_record?.speaker ? "none" : /"speaker"/.test(r.raw) ? "whole" : "absent") },
    { name: "capture record: session id", stored: "rationale JSON `session`", member: "none", judge: absentUnlessRaw((s) => s.rationale_record?.session) },
    { name: "capture record: message id (source identifier)", stored: "rationale JSON `message`", member: "none", judge: absentUnlessRaw((s) => s.rationale_record?.message) },
    { name: "capture record: extracting model", stored: "rationale JSON `model`", member: "none", judge: absentUnlessRaw((s) => s.rationale_record?.model) },
    { name: "capture record: anchor and citation (evidence state)", stored: "rationale JSON `anchor`, `citation`", member: "none", judge: absentUnlessRaw((s) => s.rationale_record?.citation) },
    { name: "capture record: lifetime (open work)", stored: "rationale JSON `lifetime`", member: "none", judge: absentUnlessRaw((s) => s.rationale_record?.lifetime) },
    { name: "kind", stored: "decisions.decision_kind", member: "content.category", judge: same((s) => s.decision.decision_kind, (r) => r.read.content.category) },
    { name: "author: source kind", stored: "object_registry.source_kind", member: "provenance.source_kind", judge: same((s) => s.object.source_kind, (r) => r.read.provenance.source_kind) },
    { name: "lineage", stored: "object_registry.source_id", member: "provenance.lineage", judge: same((s) => s.object.source_id, (r) => r.read.provenance.lineage) },
    { name: "author: the writer of the commit (agent:pi, agent:opencode, ...)", stored: "commit_log.actor", member: "none", judge: absentUnlessRaw((s) => s.created.actor) },
    { name: "author: producer and cause of the commit (tool call id)", stored: "commit_log.producer, cause", member: "none", judge: absentUnlessRaw((s) => s.created.cause) },
    { name: "the user's approval of the record", stored: "object `stm_...` in domain user-statements, source_kind `user`", member: "none (shown only by a label left out)", judge: (s, r) => (!s.approval ? "none" : inRaw(r, s.approval.object.object_id) || inRaw(r, s.approval.object.source_id) ? "whole" : "absent") },
    { name: "standing: maturity, disposition, visibility", stored: "admission_decisions (latest)", member: "provenance.label (one of three words, or left out)", judge: (s, r) => {
        const a = last(s);
        if (!a.disposition) return "none";
        const expected = a.disposition === "stale" ? "outdated" : a.disposition !== "active" ? "disputed" : a.effective_maturity === "approved" ? undefined : "inferred";
        return r.read.provenance.label === expected ? "changed" : "absent";
    } },
    { name: "stale mark: who set it, by which command, when", stored: "admission_decisions + commit_log of the mark", member: "none", judge: (s, r) => (!mark(s) ? "none" : inRaw(r, mark(s).cause) || inRaw(r, mark(s).decided_at) ? "whole" : "absent") },
    { name: "taint and source class (user_explicit, model_inference)", stored: "admission_decisions.source_class, taint_class", member: "none", judge: absentUnlessRaw((s) => last(s).taint_class) },
    { name: "the reader it applies to: scope", stored: "decisions.scope_id", member: "provenance.scope (the word `workspace`)", judge: (s, r) => (inRaw(r, s.decision.scope_id) ? "whole" : r.read.provenance.scope === "workspace" ? "changed" : "absent") },
    { name: "project", stored: "scope_term.exact_value (digest of the root)", member: "none (the binding names it)", judge: absentUnlessRaw((s) => s.project_digest) },
    { name: "time: when written", stored: "commit_log.recorded_at", member: "none", judge: absentUnlessRaw((s) => s.created.recorded_at) },
    { name: "order among records", stored: "object_registry.created_commit_seq", member: "none (Find's order among ties alone)", judge: () => "absent" },
    { name: "revision", stored: "object_registry.source_revision", member: "revision", judge: same((s) => s.object.source_revision, (r) => r.read.revision) },
    { name: "key (first id of the chain)", stored: "object_registry.object_id of the first record", member: "Find's key", judge: (s, r) => (r.key === s.key ? "whole" : "changed") },
    { name: "the head's own object id", stored: "object_registry.object_id", member: "none", judge: (s, r) => (s.object_id === s.key ? "none" : inRaw(r, s.object_id) ? "whole" : "absent") },
    { name: "what it replaced: the earlier texts", stored: "earlier decisions of the chain", member: "none (the revision's number tells how many)", judge: (s, r) => (s.earlier.length === 0 ? "none" : s.earlier.some((id: string) => inRaw(r, id)) ? "whole" : "absent") },
    { name: "what was merged into it", stored: "object_registry.superseded_by of the merged", member: "none", judge: (s, r) => (s.merged_from.length === 0 ? "none" : s.merged_from.some((id: string) => inRaw(r, id)) ? "whole" : "absent") },
    { name: "sensitivity class", stored: "object_registry.sensitivity_class", member: "none", judge: () => "absent" },
    { name: "sessions it was served to", stored: "use_outcome_decisions", member: "none", judge: (s) => (s.served_to_sessions > 0 ? "absent" : "none") },
    { name: "evidence id and retention class", stored: "decisions.evidence_id -> evidence_meta.retention_class", member: "none", judge: (s) => (s.decision.evidence_id ? "absent" : "none") },
];

const rows: string[] = [];
const totals: Record<string, Record<Verdict, number>> = {};
let unmatched = 0;
for (const r of reads) {
    const s = byKey.get(r.key);
    if (!s) {
        unmatched += 1;
        continue;
    }
    for (const field of FIELDS) {
        const slot = (totals[field.name] ??= { whole: 0, changed: 0, absent: 0, none: 0 });
        slot[field.judge(s, r)] += 1;
    }
}
rows.push(`records read with content under ${tag}: ${reads.length} (no stored head for ${unmatched})`);
rows.push("");
rows.push("| Field | Stored in | Member of the Read answer | whole | changed | not at all | holds none |");
rows.push("|---|---|---|---|---|---|---|");
for (const field of FIELDS) {
    const slot = totals[field.name] ?? { whole: 0, changed: 0, absent: 0, none: 0 };
    rows.push(`| ${field.name} | ${field.stored} | ${field.member} | ${slot.whole} | ${slot.changed} | ${slot.absent} | ${slot.none} |`);
}
const read = new Set(reads.map((r) => r.key));
const live = dump.records.filter((s: Stored) => s.object.invalidated_commit_seq === null);
rows.push("");
rows.push(`stored: ${dump.records.length} memory records, ${live.length} live; read: ${read.size}`);
for (const s of live) if (!read.has(s.key)) rows.push(`- live and reached by no Find: ${s.key} ${JSON.stringify(s.summary).slice(0, 100)} (disposition ${last(s).disposition}, visibility ${last(s).visibility})`);
const gone: Record<string, number> = {};
for (const s of dump.records) {
    if (s.object.invalidated_commit_seq === null) continue;
    const why = s.changes.some((c: any) => c.change_kind === "operator_remediation") ? "erased" : s.object.superseded_by ? "superseded (an earlier text of a correction or a merge)" : "retired";
    gone[why] = (gone[why] ?? 0) + 1;
}
rows.push(`- not live, and in no answer: ${JSON.stringify(gone)}`);
console.log(rows.join("\n"));
