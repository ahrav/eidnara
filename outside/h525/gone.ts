// Seat h525: the record that is gone for the reader. The index holds every record of the remote as handed in at the
// instant of the questions; then the reader's access to one record in ten ends (those whose number ends in 7: a rule
// of the seat's, on the repository's records). The tracker no longer gives them, and the host's fetch of one fails.
// For every question at `limit` 10 the host asks the Find of all three sources, fetches each reference among the
// results (here: looks the key up in the set), and goes on by one of three roads until no result is gone:
//   retire     the contract's words: it retires each such reference and, those writes settled, asks again;
//   tombstone  it asks again at once with a candidate of no field for each key its fetch found gone, and retires
//              them behind the answer (needs the prototype's gateway with EIDNARA_PROTOTYPE_SHADOW);
//   known      it knows the keys from the tracker ahead of the questions and sends a candidate of no field for each
//              with every Find, and retires nothing (needs the prototype's gateway too).
// Run: bun gone.ts <run name> <program> <principal> <road> [NAME=VALUE ...]
import { mkdirSync, writeFileSync } from "node:fs";
import { Gateway, HOME, type Copy, copyAt, count, docTerms, liveFields, questions, records } from "./lib";

const [run, program, principal, road, ...rest] = process.argv.slice(2);
if (!run || !program || !principal || !["retire", "tombstone", "known"].includes(road)) throw new Error("usage: bun gone.ts <run name> <program> <principal> <retire|tombstone|known> [NAME=VALUE ...]");
const extra = Object.fromEntries(rest.filter((word) => word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const T1 = Date.parse("2027-01-01T00:00:00Z") / 1000;
const LIMIT = 10, PAGE = 100, ROUNDS = 12;
const all: Copy[] = records.map((record) => copyAt(record, T1)).filter((copy): copy is Copy => copy !== null);
const gone = new Set(all.filter((copy) => copy.number % 10 === 7).map((copy) => copy.key));
const live = all.filter((copy) => !gone.has(copy.key));
const fields = live.map(liveFields);
const shipped = live.map((copy, at) => JSON.stringify({ source: "host_records", key: copy.key, revision: copy.revision, fields: fields[at] }));
const revisionOf = new Map(all.map((copy) => [copy.key, copy.revision]));
const tomb = (key: string) => JSON.stringify({ source: "host_records", key, revision: revisionOf.get(key), fields: [] });

const gateway = new Gateway(program, extra);
const bound = await gateway.bind(principal, `${principal}-${run}`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const handle: string = bound.handle;
let asked = 0, wrote = 0;
const lines: string[] = [JSON.stringify({ run, program, env: extra, road, principal, limit: LIMIT, page: PAGE, records: all.length, gone: gone.size })];
async function find(query: string, candidates: string[]): Promise<[any, number]> {
    const head = JSON.stringify({ request_id: `f${++asked}`, handle, query, sources: ["memory", "host_records", "host_references"], limit: LIMIT, deadline_ms: 5000 });
    const [text, ms] = await gateway.raw(`{"find":${head.slice(0, -1)},"candidates":[${candidates.join(",")}]}}\n`);
    const got = JSON.parse(text);
    if (!Array.isArray(got.results)) throw new Error(text.slice(0, 300));
    return [got, ms];
}
async function retire(key: string): Promise<number> {
    const [got, ms] = await gateway.send({ write: { request_id: `w${++wrote}`, handle, source: "host_references", write_id: `${principal}-retire-${key}`, deadline_ms: 5000, retire: { key, revision: revisionOf.get(key) } } });
    if (got.outcome !== "written") throw new Error(`${key}: ${JSON.stringify(got)}`);
    return ms;
}
const everyTomb = [...gone].map(tomb);
for (const question of questions) {
    const terms = docTerms(question.query);
    const page: string[] = [];
    for (let at = 0; at < live.length && page.length < PAGE; at++) if (count(fields[at], terms) > 0) page.push(shipped[at]);
    const found: string[] = [];
    let rounds = 0, findMs = 0, writeMs = 0, writes = 0, res: string[] = [], cov: string[] = [];
    for (;;) {
        const candidates = road === "known" ? [...page, ...everyTomb] : road === "tombstone" ? [...page, ...found.map(tomb)] : page;
        const [got, ms] = await find(question.query, candidates);
        rounds += 1;
        findMs += ms;
        res = got.results.map((result: any) => `${result.source === "memory" ? "m" : result.source === "host_records" ? "h" : "r"}:${result.key}@${result.revision}`);
        cov = got.sources.map((report: any) => `${report.source}:${report.outcome}:${report.gap ?? ""}:${report.freshness ?? ""}`);
        // The host's fetch of each reference among the results: the ones that are gone for this reader.
        const dead: string[] = got.results.filter((result: any) => result.source === "host_references" && gone.has(result.key)).map((result: any) => result.key);
        if (dead.length === 0 || rounds >= ROUNDS) break;
        found.push(...dead);
        if (road === "retire") for (const key of dead) { writeMs += await retire(key); writes += 1; }
    }
    lines.push(JSON.stringify({ q: question.id, rounds, found: found.length, writes, find_ms: Number(findMs.toFixed(3)), write_ms: Number(writeMs.toFixed(3)), res, cov }));
    // Behind the answer, off the question's path: the retires that the tombstones stood in for.
    if (road === "tombstone") for (const key of found) await retire(key);
}
const log = await gateway.end();
mkdirSync(`${HOME}/runs`, { recursive: true });
writeFileSync(`${HOME}/runs/${run}.jsonl`, `${lines.join("\n")}\n`);
writeFileSync(`${HOME}/runs/${run}.stderr`, log);
const rows = lines.slice(1).map((line) => JSON.parse(line));
const met = rows.filter((row) => row.rounds > 1);
const quantile = (values: number[], q: number) => { const sorted = [...values].sort((a, b) => a - b); return sorted.length === 0 ? 0 : sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))]; };
const path = met.map((row) => row.find_ms + row.write_ms);
console.log(`${run} (${road}): ${rows.length} questions, ${gone.size} of ${all.length} records gone; ${met.length} questions met a reference that was gone; ` +
    `Finds ${asked}, rounds at most ${Math.max(...rows.map((row) => row.rounds))}; writes on the question's path ${rows.reduce((sum, row) => sum + row.writes, 0)}, behind it ${wrote - rows.reduce((sum, row) => sum + row.writes, 0)}; ` +
    `a question that met one, from its first Find to its last answer: median ${quantile(path, 0.5).toFixed(1)} ms, 95th ${quantile(path, 0.95).toFixed(1)} ms; ` +
    `a question that met none: median ${quantile(rows.filter((row) => row.rounds === 1).map((row) => row.find_ms), 0.5).toFixed(1)} ms; ` +
    `results that are gone in the last answers: ${rows.reduce((sum, row) => sum + row.res.filter((tag: string) => tag.startsWith("r:") && gone.has(tag.slice(2, tag.lastIndexOf("@")))).length, 0)}`);
