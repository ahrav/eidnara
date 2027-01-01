// Seat h525: the road "hand in ahead of the Find". A host that keeps its index level by what its live fetch shows: for
// every question, ahead of its Find, it hands in each record of the live page that its own list of hand-ins lacks or
// holds with other metadata (a `refer` at the next order), then asks. This program counts those writes and their time,
// question by question in the corpus's order, under a principal whose index starts as the index of a day before.
// Run: bun repair.ts <program> <principal> <ledger in> <ledger out> <out file> [--page=100]
import { readFileSync, writeFileSync } from "node:fs";
import { Gateway, type Copy, copyAt, count, docTerms, liveFields, questions, records } from "./lib";

const [program, principal, ledgerIn, ledgerOut, out, ...rest] = process.argv.slice(2);
if (!program || !principal || !ledgerIn || !ledgerOut || !out) throw new Error("usage: bun repair.ts <program> <principal> <ledger in> <ledger out> <out file>");
const PAGE = Number(rest.find((word) => word.startsWith("--page="))?.slice(7) ?? "100");
const T1 = Date.parse("2027-01-01T00:00:00Z") / 1000;
const held: { principal: string; instant: string; ledger: Record<string, { revision: number; order: number; fields: string[] }> } = JSON.parse(readFileSync(ledgerIn, "utf8"));
const ledger = held.ledger;
const live: Copy[] = records.map((record) => copyAt(record, T1)).filter((copy): copy is Copy => copy !== null);
const fields = live.map(liveFields);
const gateway = new Gateway(program);
const bound = await gateway.bind(principal, `${principal}-repair`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const rows: string[] = [];
const writeMs: number[] = [];
const freshMs: number[] = [];
const changedMs: number[] = [];
const questionMs: number[] = [];
let writes = 0, withWrites = 0, fresh = 0, changed = 0, asked = 0;
const outcomes: Record<string, number> = {};
for (const question of questions) {
    const terms = docTerms(question.query);
    const page: number[] = [];
    for (let at = 0; at < live.length && page.length < PAGE; at++) if (count(fields[at], terms) > 0) page.push(at);
    let mine = 0, ms = 0;
    for (const at of page) {
        const copy = live[at];
        const had = ledger[copy.key];
        if (had && had.fields.length === copy.meta.length && had.fields.every((field, i) => field === copy.meta[i])) continue;
        const order = (had?.order ?? 0) + 1;
        const [got, took] = await gateway.send({ write: { request_id: `w-${++writes}`, handle: bound.handle, source: "host_references", write_id: `${principal}-${copy.key}-${order}`, deadline_ms: 5000, refer: { key: copy.key, revision: copy.revision, order, fields: copy.meta } } });
        const word = got.outcome ?? got.refusal;
        outcomes[word] = (outcomes[word] ?? 0) + 1;
        if (word !== "written" && word !== "unavailable") throw new Error(`${copy.key}: ${JSON.stringify(got)}`);
        if (had) changed += 1; else fresh += 1;
        (had ? changedMs : freshMs).push(took);
        ledger[copy.key] = { revision: copy.revision, order, fields: copy.meta };
        writeMs.push(took);
        mine += 1;
        ms += took;
    }
    // The Find that follows, over the memory and the index alone: every record of the page now stands in the index.
    const [got, took] = await gateway.send({ find: { request_id: `f-${++asked}`, handle: bound.handle, query: question.query, sources: ["memory", "host_references"], limit: 10, deadline_ms: 5000 } });
    if (!Array.isArray(got.results)) throw new Error(JSON.stringify(got).slice(0, 300));
    if (mine > 0) withWrites += 1;
    questionMs.push(ms);
    rows.push(JSON.stringify({ q: question.id, page: page.length, writes: mine, write_ms: Number(ms.toFixed(3)), find_ms: Number(took.toFixed(3)), cov: got.sources.map((report: any) => `${report.source}:${report.outcome}:${report.gap ?? ""}:${report.freshness ?? ""}`) }));
}
await gateway.end();
writeFileSync(ledgerOut, `${JSON.stringify({ principal, instant: `${held.instant}, then repaired by the live pages of ${questions.length} questions`, ledger })}\n`);
writeFileSync(out, `${rows.join("\n")}\n`);
const sorted = [...writeMs].sort((a, b) => a - b);
const perQuestion = questionMs.filter((ms) => ms > 0).sort((a, b) => a - b);
const first100 = rows.slice(0, 100).map((row) => JSON.parse(row).writes as number).reduce((sum, n) => sum + n, 0);
const mid = (values: number[]) => [...values].sort((a, b) => a - b)[values.length >> 1]?.toFixed(2);
console.log(`a write of a record the index lacked: median ${mid(freshMs)} ms over ${freshMs.length}; of one it held with other metadata: median ${mid(changedMs)} ms over ${changedMs.length}`);
console.log(`${principal}: ${questions.length} questions; ${writes} writes ahead of their Finds (${fresh} records the index lacked, ${changed} it held with other metadata), outcomes ${JSON.stringify(outcomes)}; ` +
    `${withWrites} questions needed a write, ${first100} of the writes in the first 100 questions; a write: median ${sorted[sorted.length >> 1].toFixed(2)} ms, 95th ${sorted[Math.floor(sorted.length * 0.95)].toFixed(2)} ms; ` +
    `the writes of one question that needed any: median ${perQuestion[perQuestion.length >> 1].toFixed(1)} ms, 95th ${perQuestion[Math.floor(perQuestion.length * 0.95)].toFixed(1)} ms, most ${perQuestion[perQuestion.length - 1].toFixed(1)} ms`);
