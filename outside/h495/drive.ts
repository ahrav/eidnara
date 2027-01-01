// Seat h495's driver: one `eidnara-host gateway`, one version 2 binding over `memory` and `host_records`, and for every
// question of the corpus the roads of the bet by which a host brings a remote system of more than 1,024 records to a
// spanning Find. The remote system is this program's own: the corpus's records held in memory, with the three ways of
// access that a service of a host's own could give (all of them, a page of the newest, the best by a count of terms).
// Run: bun drive.ts <run name> <program> <roads, comma separated> [--limits=1,2,5,10,32] [--every=N] [NAME=VALUE ...]
// Writes runs/<run name>.jsonl (one line a Find, short: its question, road, step, limit, the count and the bytes sent,
// its time, its results as `m:`/`h:` key@revision, the reports, the terms where the answer names them) and
// runs/<run name>.stderr (the gateway's own log).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { count, docTerms, refTerms } from "./terms";

const [run, program, roadList, ...rest] = process.argv.slice(2);
if (!run || !program || !roadList) throw new Error("usage: bun drive.ts <run name> <program> <roads> [--limits=..] [--every=N] [NAME=VALUE ...]");
const option = (name: string) => rest.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const LIMITS = (option("limits") ?? "1,2,5,10,32").split(",").map(Number);
const every = Number(option("every") ?? "1");
const roads = roadList.split(",");
const extra = Object.fromEntries(rest.filter((word) => !word.startsWith("--") && word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const home = "/home/tsw/research/outside";
const scratch = readFileSync(`${home}/scratch-path`, "utf8").trim();
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: `${scratch}/d1`, ...extra };
const corpusName = process.env.H495_CORPUS ?? "corpus";
// Every corpus of this seat has the memories of the one workspace; a corpus names the remote alone.
const workspace = "ws-h495";
const records: { key: string; text: string }[] = JSON.parse(readFileSync(`${home}/${corpusName}/records.json`, "utf8"));
const queries: { id: string; family: string; query: string }[] = JSON.parse(readFileSync(`${home}/${corpusName}/queries.json`, "utf8"));
const lowered = records.map((record) => record.text.toLowerCase());
const PAGE = 1024;
// The most records of one Find of the tournament: the most a Find takes, or fewer where a run holds the tournament
// against one Find of a whole remote that fits a Find.
const CHUNK = Number(option("chunk") ?? PAGE);

// A record as a candidate, as JSON, made once: a road that ships a record ships these bytes.
const shipped = records.map((record) => JSON.stringify({ source: "host_records", key: record.key, revision: 1, fields: [record.text] }));
// The chunks of the whole remote, each the most one Find takes, in the tracker's order (the newest merge first).
const chunks: string[] = [];
for (let at = 0; at < records.length; at += CHUNK) chunks.push(shipped.slice(at, at + CHUNK).join(","));
const firstPage = shipped.slice(0, PAGE).join(",");
const byKey = new Map(records.map((record, at) => [record.key, at]));

// The service's best records for `terms`: those that hold one, by the count of distinct terms, then by the key in byte
// order (the keys are ASCII), which is the order the contract's document gives for this build's candidates.
function best(terms: string[], most: number): number[] {
    const counted: [number, number][] = [];
    for (let at = 0; at < records.length; at++) {
        const held = count(lowered[at], terms);
        if (held > 0) counted.push([held, at]);
    }
    counted.sort((a, b) => b[0] - a[0] || (records[a[1]].key < records[b[1]].key ? -1 : 1));
    return counted.slice(0, most).map(([, at]) => at);
}

// The service's newest records that hold one of `terms`, at most `most`, in the tracker's order.
function newest(terms: string[], most: number): number[] {
    const held: number[] = [];
    for (let at = 0; at < records.length && held.length < most; at++) if (count(lowered[at], terms) > 0) held.push(at);
    return held;
}

// A service of the host's own that is a database: the records in a SQLite table (Bun's own binding, in memory), and
// its best `limit` for the terms by one statement: the count of the terms that the lowered text holds (`instr`), then
// the key in byte order (the column's binary collation). Made only where a road asks for it.
let sql: Database | undefined;
let sqlDiffers = 0;
function bestBySql(terms: string[], most: number): number[] {
    if (terms.length === 0) return [];
    if (!sql) {
        sql = new Database(":memory:");
        sql.run("CREATE TABLE records (at INTEGER PRIMARY KEY, key TEXT NOT NULL, lowered TEXT NOT NULL)");
        const insert = sql.prepare("INSERT INTO records VALUES (?, ?, ?)");
        sql.transaction(() => records.forEach((record, at) => insert.run(at, record.key, lowered[at])))();
    }
    const held = terms.map(() => "(instr(lowered, ?) > 0)").join(" + ");
    const rows = sql.query(`SELECT at FROM (SELECT at, key, ${held} AS held FROM records) WHERE held > 0 ORDER BY held DESC, key ASC LIMIT ?`).all(...terms, most) as { at: number }[];
    return rows.map((row) => row.at);
}

const child = Bun.spawn([program, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const errors = new Response(child.stderr).text();
const decoder = new TextDecoder();
const reader = child.stdout.getReader();
let pending = "";
async function answer(): Promise<string> {
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const line = pending.slice(0, at);
            pending = pending.slice(at + 1);
            return line;
        }
        const got = await reader.read();
        if (got.done) throw new Error(`the gateway's output ended; pending ${pending.length} bytes`);
        pending += decoder.decode(got.value, { stream: true });
    }
}
async function send(line: string): Promise<[any, number]> {
    const sent = performance.now();
    child.stdin.write(line);
    await child.stdin.flush();
    const got = await answer();
    return [JSON.parse(got), performance.now() - sent];
}

const [bound] = await send(`${JSON.stringify({ bind: { request_id: "b1", versions: rest.includes("--v1") ? [1] : [2], workspace, principal: "h495", host_session: `h495-${run}`, sources: ["memory", "host_records"], operations: ["find", "read"] } })}\n`);
if (typeof bound.handle !== "string") throw new Error(`no binding: ${JSON.stringify(bound)}`);
const handle: string = bound.handle;
const lines: string[] = [JSON.stringify({ run, program, env: extra, roads, limits: LIMITS, every, records: records.length, bound: { ...bound, handle: "(left out)" } })];
let asked = 0;
// The limit of the road under way.
let roadLimit = 0;
// The time of the service's selection in the road under way, where the road measures it.
let selectMs = -1;
// One Find: `sources`, and the candidates whose JSON `candidates` holds, joined by commas, or no member where it is null.
async function find(q: string, road: string, step: string, query: string, sources: string[], limit: number, candidates: string | null, sent: number): Promise<any> {
    const head = JSON.stringify({ request_id: `f${++asked}`, handle, query, sources, limit, deadline_ms: 5000 });
    const line = candidates === null ? `{"find":${head}}\n` : `{"find":${head.slice(0, -1)},"candidates":[${candidates}]}}\n`;
    const [got, ms] = await send(line);
    if (!Array.isArray(got.results)) throw new Error(`${q} ${road} ${step}: ${JSON.stringify(got).slice(0, 300)}`);
    const res = got.results.map((result: any) => `${result.source === "host_records" ? "h" : "m"}:${result.key}@${result.revision}`);
    const cov = got.sources.map((report: any) => `${report.source}:${report.outcome}:${report.gap ?? ""}:${report.freshness ?? ""}`);
    const named = got.terms === undefined ? {} : { terms: got.terms, matched: got.results.map((result: any) => result.matched) };
    // A line is filed under its road's limit; `asked` is the limit of this Find, which a probe sets itself.
    lines.push(JSON.stringify({ q, road, step, limit: roadLimit, asked: limit, sent, bytes: line.length, ms: Number(ms.toFixed(3)), res, cov, ...named }));
    return got;
}
const BOTH = ["memory", "host_records"];
const pick = (picked: number[]) => picked.map((at) => shipped[at]).join(",");
const sameTerms = (a: string[], b: string[]) => a.length === b.length && a.every((term) => b.includes(term));
// The keys of the live records among an answer's results, as positions in the corpus.
const winners = (got: any): number[] => got.results.filter((result: any) => result.source === "host_records").map((result: any) => byKey.get(result.key)!);

const ROADS: Record<string, (q: string, query: string, limit: number) => Promise<void>> = {
    // One Find with the newest page of the tracker, the most one Find takes.
    page: async (q, query, limit) => {
        await find(q, "page", "final", query, BOTH, limit, firstPage, Math.min(PAGE, records.length));
    },
    // Every record, each chunk in a Find of its own, and the live records among their results in a last one.
    tournament: async (q, query, limit) => {
        const won: number[] = [];
        for (let at = 0; at < chunks.length; at++) {
            const sent = Math.min(CHUNK, records.length - at * CHUNK);
            won.push(...winners(await find(q, "tournament", `chunk${at}`, query, BOTH, limit, chunks[at], sent)));
        }
        await find(q, "tournament", "final", query, BOTH, limit, pick(won), won.length);
    },
    // What a host does that asks its tracker with the question's words: the records that hold one of the terms it
    // believes (the reference function's), in the tracker's order, the newest first, cut at the tracker's page of 100
    // or at the most a Find takes.
    words100: async (q, query, limit) => {
        const picked = newest(refTerms(query), 100);
        await find(q, "words100", "final", query, BOTH, limit, pick(picked), picked.length);
    },
    words1024: async (q, query, limit) => {
        const picked = newest(refTerms(query), PAGE);
        await find(q, "words1024", "final", query, BOTH, limit, pick(picked), picked.length);
    },
    // The service's best `limit` by the reference function's terms, which the contract crate publishes.
    ref: async (q, query, limit) => {
        const picked = best(refTerms(query), limit);
        await find(q, "ref", "final", query, BOTH, limit, pick(picked), picked.length);
    },
    // The service's best `limit` by the terms that the contract's document states for this build.
    doc: async (q, query, limit) => {
        const from = performance.now();
        const picked = best(docTerms(query), limit);
        selectMs = performance.now() - from;
        await find(q, "doc", "final", query, BOTH, limit, pick(picked), picked.length);
    },
    // As `doc`, with the service a SQLite table: its statement's best `limit`, held against the driver's own scan.
    sqldoc: async (q, query, limit) => {
        const terms = docTerms(query);
        const from = performance.now();
        const picked = bestBySql(terms, limit);
        selectMs = performance.now() - from;
        await find(q, "sqldoc", "final", query, BOTH, limit, pick(picked), picked.length);
    },
    // Today's contract alone: a Find of `host_records` alone, which reaches no store, whose candidates are the terms
    // the host believes, one a candidate. A candidate is a result exactly where its text holds a term of the
    // provider's, so the results tell which of the believed terms the provider took, up to a term that stands inside
    // another. The host then selects by those and asks once. The probe ships no record; its bytes are counted.
    sentinel: async (q, query, limit) => {
        const believed = refTerms(query);
        const taken: string[] = [];
        for (let at = 0; at < believed.length; at += 32) {
            const part = believed.slice(at, at + 32);
            const asTerms = part.map((term, place) => JSON.stringify({ source: "host_records", key: `t/${at + place}`, revision: 0, fields: [term] })).join(",");
            const probed = await find(q, "sentinel", `probe${at / 32}`, query, ["host_records"], 32, asTerms, 0);
            for (const result of probed.results) taken.push(believed[Number(result.key.slice(2))]);
        }
        const picked = best(taken, limit);
        await find(q, "sentinel", "final", query, BOTH, limit, pick(picked), picked.length);
    },
    // The prototype: the host selects by the terms it believes (the reference function's), and the answer names the
    // terms the provider took. Where they differ it selects again by the answer's and asks once more.
    checked: async (q, query, limit) => {
        const believed = refTerms(query);
        const picked = best(believed, limit);
        const first = await find(q, "checked", "first", query, BOTH, limit, pick(picked), picked.length);
        if (first.terms === undefined) throw new Error("the answer names no terms: the gateway is not the prototype's, or lacks its variable");
        if (sameTerms(first.terms, believed)) return;
        const again = best(first.terms, limit);
        await find(q, "checked", "again", query, BOTH, limit, pick(again), again.length);
    },
    // The prototype: a Find of `host_records` alone with an empty list, which reaches no store, names the terms; the
    // host selects by them and asks once.
    probe: async (q, query, limit) => {
        const probed = await find(q, "probe", "probe", query, ["host_records"], 1, "", 0);
        if (probed.terms === undefined) throw new Error("the answer names no terms: the gateway is not the prototype's, or lacks its variable");
        const picked = best(probed.terms, limit);
        await find(q, "probe", "final", query, BOTH, limit, pick(picked), picked.length);
    },
    // The prototype, with no text shipped: the probe names the terms; the service answers its best `limit` as a key, a
    // revision and the terms the record holds, and those terms, joined by spaces, are the candidate's one field. The
    // provider counts in that field what it would count in the text: a term that the field holds is one the text
    // holds, since a term stands in the field only as a held term or inside one.
    signature: async (q, query, limit) => {
        const probed = await find(q, "signature", "probe", query, ["host_records"], 1, "", 0);
        if (probed.terms === undefined) throw new Error("the answer names no terms: the gateway is not the prototype's, or lacks its variable");
        const terms: string[] = probed.terms;
        const picked = best(terms, limit);
        const asTerms = picked.map((at) => JSON.stringify({ source: "host_records", key: records[at].key, revision: 1, fields: [terms.filter((term) => lowered[at].includes(term)).join(" ")] })).join(",");
        await find(q, "signature", "final", query, BOTH, limit, asTerms, picked.length);
    },
};
for (const road of roads) if (!(road in ROADS)) throw new Error(`no road ${road}`);

const started = Date.now();
let turn = 0;
for (let at = 0; at < queries.length; at += every) {
    const query = queries[at];
    for (const limit of LIMITS) {
        // Each road stands in each place of the round equally often, so no road is always first behind another's Find.
        for (let place = 0; place < roads.length; place++) {
            const road = roads[(place + turn) % roads.length];
            roadLimit = limit;
            selectMs = -1;
            const from = performance.now();
            await ROADS[road](query.id, query.query, limit);
            lines.push(JSON.stringify({ q: query.id, road, step: "road", limit, ms: Number((performance.now() - from).toFixed(3)), ...(selectMs < 0 ? {} : { sel: Number(selectMs.toFixed(3)) }) }));
        }
        turn += 1;
    }
}
// The database's best against the scan's, for every question and limit asked, outside every timed road.
if (roads.includes("sqldoc")) {
    for (let at = 0; at < queries.length; at += every) {
        const terms = docTerms(queries[at].query);
        for (const limit of LIMITS) if (bestBySql(terms, limit).join(" ") !== best(terms, limit).join(" ")) sqlDiffers += 1;
    }
}
child.stdin.end();
const status = await child.exited;
mkdirSync(`${home}/runs`, { recursive: true });
writeFileSync(`${home}/runs/${run}.jsonl`, `${lines.join("\n")}\n`);
writeFileSync(`${home}/runs/${run}.stderr`, await errors);
console.log(`${run}: ${asked} Finds in ${Date.now() - started} ms, gateway exit ${status}, bound at version ${bound.version ?? "?"}${roads.includes("sqldoc") ? `; the database's best differed from the scan's in ${sqlDiffers} selections` : ""}`);
