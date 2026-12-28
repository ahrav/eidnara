// moved.ts DUMP_SRC DUMP_DST MOVE_REPORT...: for the records that move.ts wrote, each stored field in the first root
// beside the same field of the record it became in the second root.
const [srcPath, dstPath, ...reports] = process.argv.slice(2) as string[];
const src = JSON.parse(await Bun.file(srcPath as string).text());
const dst = JSON.parse(await Bun.file(dstPath as string).text());
const srcByKey = new Map<string, any>(src.records.filter((r: any) => r.is_head).map((r: any) => [r.key, r]));
const dstById = new Map<string, any>(dst.records.map((r: any) => [r.object_id, r]));
const pairs: Array<[any, any]> = [];
for (const path of reports) for (const m of JSON.parse(await Bun.file(path).text()).moved) if (m.to && srcByKey.get(m.from) && dstById.get(m.to)) pairs.push([srcByKey.get(m.from), dstById.get(m.to)]);
const standing = (r: any) => {
    const a = r.admissions.at(-1) ?? {};
    return `${a.effective_maturity}/${a.disposition}/${a.visibility}`;
};
const fields: Array<[string, (r: any) => unknown]> = [
    ["summary", (r) => r.summary],
    ["rationale as stored", (r) => r.rationale],
    ["kind", (r) => r.decision.decision_kind],
    ["source kind", (r) => r.object.source_kind],
    ["lineage", (r) => r.object.source_id],
    ["revision", (r) => r.object.source_revision],
    ["standing (maturity/disposition/visibility)", standing],
    ["approval record of the user", (r) => (r.approval ? "a user-statement approves it" : "none")],
    ["writer of the commit", (r) => r.created.actor],
    ["earlier texts of the chain", (r) => r.earlier.length],
    ["merged records", (r) => r.merged_from.length],
    ["capture record members (speaker, session, message, model)", (r) => (r.rationale_record ? Object.keys(r.rationale_record).sort().join(",") : "none")],
];
console.log(`pairs ${pairs.length}`);
console.log("| Field | same | changed | the changes, with their counts |");
console.log("|---|---|---|---|");
for (const [name, get] of fields) {
    let same = 0;
    const changes: Record<string, number> = {};
    for (const [s, d] of pairs) {
        const a = get(s);
        const b = get(d);
        if (a === b) same += 1;
        else {
            const shape = name === "summary" || name === "rationale as stored" ? (name === "rationale as stored" && s.rationale_record ? "a capture record -> its quote alone" : "text differs") : `${a} -> ${b}`;
            changes[shape] = (changes[shape] ?? 0) + 1;
        }
    }
    console.log(`| ${name} | ${same} | ${pairs.length - same} | ${Object.entries(changes).map(([shape, n]) => `${n}: ${shape}`).join("; ")} |`);
}
// the order of writing: pairs of records of one project whose order in the second root is the reverse of the first
let concordant = 0;
let discordant = 0;
for (let i = 0; i < pairs.length; i++)
    for (let j = i + 1; j < pairs.length; j++) {
        const [si, di] = pairs[i] as [any, any];
        const [sj, dj] = pairs[j] as [any, any];
        if (si.project_digest !== sj.project_digest) continue;
        const a = Math.sign(si.object.created_commit_seq - sj.object.created_commit_seq);
        const b = Math.sign(di.object.created_commit_seq - dj.object.created_commit_seq);
        if (a === b) concordant += 1;
        else discordant += 1;
    }
console.log(`order of writing, pairs of one project: ${concordant} in the same order, ${discordant} reversed`);
const span = (records: any[]) => {
    const times = records.map((r) => r.created.recorded_at as number);
    return `${new Date(Math.min(...times)).toISOString()} .. ${new Date(Math.max(...times)).toISOString()}`;
};
console.log(`times of writing: first root ${span(pairs.map(([s]) => s))}; second root ${span(pairs.map(([, d]) => d))}`);
