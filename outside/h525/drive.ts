// Seat h525's driver: one `eidnara-host gateway`, one version 2 binding over `memory`, `host_records` and
// `host_references` under the principal of one index, and for every question of the corpus the roads by which a host
// that keeps a local index of its remote system and fetches a live page for the question brings both to one Find.
// The remote is this program's own: the corpus's records as they stand at the instant of the questions (T1). The index
// is what handin.ts handed in under the principal, as of an earlier instant or of the same one.
// Run: bun drive.ts <run name> <program> <index: level|day|week> <roads, comma separated>
//          [--limits=5,10,16,32] [--every=N] [--page=100] [--families=w1,w2,..] [--v1] [NAME=VALUE ...]
// Writes runs/<run name>.jsonl (one line a Find, short: its question, road, limit, the limit asked, the count and the
// bytes sent, its time, its results as `m:`, `h:` (a live candidate) or `r:` (a reference) key@revision, the reports)
// and runs/<run name>.stderr (the gateway's own log).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway, HOME, type Copy, copyAt, count, docTerms, liveFields, questions, records } from "./lib";

const [run, program, index, roadList, ...rest] = process.argv.slice(2);
if (!run || !program || !index || !roadList) throw new Error("usage: bun drive.ts <run name> <program> <index> <roads> [options] [NAME=VALUE ...]");
const option = (name: string) => rest.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const LIMITS = (option("limits") ?? "5,10,16,32").split(",").map(Number);
const every = Number(option("every") ?? "1");
const PAGE = Number(option("page") ?? "100");
// The deadline of each Find in milliseconds.
const DEADLINE = Number(option("deadline") ?? "5000");
const families = option("families")?.split(",");
const roads = roadList.split(",");
const extra = Object.fromEntries(rest.filter((word) => !word.startsWith("--") && word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const T1 = Date.parse("2027-01-01T00:00:00Z") / 1000;
const principal = `h525-${index}`;
const ledger: Record<string, { revision: number; order: number; fields: string[] }> = JSON.parse(readFileSync(`${HOME}/ledger-${index}.json`, "utf8")).ledger;

// The remote at T1, the newest record first, as a tracker lists them, each with its live fields and their lowered text.
const live: Copy[] = records.map((record) => copyAt(record, T1)).filter((copy): copy is Copy => copy !== null);
const fields = live.map(liveFields);
const shipped = live.map((copy, at) => JSON.stringify({ source: "host_records", key: copy.key, revision: copy.revision, fields: fields[at] }));
// The live page of a question: what the host's tracker answers for the question's words, the records that hold one
// of them, the newest first, cut at the tracker's page.
function page(terms: string[]): number[] {
    const held: number[] = [];
    for (let at = 0; at < live.length && held.length < PAGE; at++) if (count(fields[at], terms) > 0) held.push(at);
    return held;
}
// Whether the host's own list of hand-ins holds this record with the metadata the remote has now.
const level = (copy: Copy) => {
    const held = ledger[copy.key];
    return held !== undefined && held.fields.length === copy.meta.length && held.fields.every((field, at) => field === copy.meta[at]);
};

// Arguments of the gateway itself, as --gateway-args=--scan-bound,170.
const gatewayArgs = option("gateway-args")?.split(",") ?? [];
const gateway = new Gateway(program, extra, gatewayArgs);
const v1 = rest.includes("--v1");
const SOURCES = v1 ? ["memory", "host_records"] : ["memory", "host_records", "host_references"];
const bound = await gateway.bind(principal, `${principal}-${run}`, SOURCES, ["find", "read"], v1 ? [1] : [2]);
const handle: string = bound.handle;
const lines: string[] = [JSON.stringify({ run, program, env: extra, gateway_args: gatewayArgs, index, order: option("order") ?? "mhr", roads, limits: LIMITS, every, page: PAGE, live: live.length, references: Object.keys(ledger).length, bound: { ...bound, handle: "(left out)" } })];
let asked = 0;
const letter: Record<string, string> = { memory: "m", host_records: "h", host_references: "r" };
async function find(q: string, road: string, query: string, sources: string[], limit: number, ask: number, candidates: number[] | null): Promise<any> {
    const head = JSON.stringify({ request_id: `f${++asked}`, handle, query, sources, limit: ask, deadline_ms: DEADLINE });
    const line = candidates === null ? `{"find":${head}}\n` : `{"find":${head.slice(0, -1)},"candidates":[${candidates.map((at) => shipped[at]).join(",")}]}}\n`;
    const [text, ms] = await gateway.raw(line);
    const got = JSON.parse(text);
    if (!Array.isArray(got.results)) throw new Error(`${q} ${road}: ${text.slice(0, 300)}`);
    const res = got.results.map((result: any) => `${letter[result.source]}:${result.key}@${result.revision}`);
    const cov = got.sources.map((report: any) => `${report.source}:${report.outcome}:${report.gap ?? ""}:${report.freshness ?? ""}`);
    lines.push(JSON.stringify({ q, road, limit, asked: ask, sent: candidates === null ? -1 : candidates.length, bytes: line.length, ms: Number(ms.toFixed(3)), res, cov }));
    return got;
}
// The order of the sources in a Find of all three: the live source ahead of the index, or with --order=mrh behind it.
const ORDER = option("order") ?? "mhr";
const ALL = ORDER === "mrh" ? ["memory", "host_references", "host_records"] : ["memory", "host_records", "host_references"];
const ROADS: Record<string, (q: string, query: string, limit: number, sent: number[]) => Promise<void>> = {
    // No index: the memory and the live page.
    live: async (q, query, limit, sent) => void (await find(q, "live", query, ["memory", "host_records"], limit, limit, sent)),
    // No live page: the memory and the index.
    index: async (q, query, limit) => void (await find(q, "index", query, ["memory", "host_references"], limit, limit, null)),
    // Both in one Find, as the contract's forms allow: the live page as candidates beside the index.
    naive: async (q, query, limit, sent) => void (await find(q, "naive", query, ALL, limit, limit, sent)),
    // The same Find asked for twice the limit, at most 32; analyze.ts drops the references whose key was sent and cuts.
    overask: async (q, query, limit, sent) => void (await find(q, "overask", query, ALL, limit, Math.min(32, 2 * limit), sent)),
    // The live records that the host's list of hand-ins does not hold level, and the index for the rest.
    ledger: async (q, query, limit, sent) => void (await find(q, "ledger", query, ALL, limit, limit, sent.filter((at) => !level(live[at])))),
};
const started = performance.now();
let count_ = 0;
for (let at = 0; at < questions.length; at += every) {
    const question = questions[at];
    if (families && !families.includes(question.family)) continue;
    const sent = page(docTerms(question.query));
    for (const limit of LIMITS) for (const road of roads) await ROADS[road](question.id, question.query, limit, sent);
    count_ += 1;
}
const log = await gateway.end();
mkdirSync(`${HOME}/runs`, { recursive: true });
writeFileSync(`${HOME}/runs/${run}.jsonl`, `${lines.join("\n")}\n`);
writeFileSync(`${HOME}/runs/${run}.stderr`, log);
console.log(`${run}: ${count_} questions, ${asked} Finds in ${((performance.now() - started) / 1000).toFixed(1)} s on ${program} ${JSON.stringify(extra)}`);
