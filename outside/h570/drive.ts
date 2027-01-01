// Seat h570's driver: one `eidnara-host gateway`, one version 2 binding under the principal of one index, and for the
// questions of the corpus the roads by which a host asks over its memory and its local index of its remote system.
// Run: bun drive.ts <run name> <program> <principal> <stated position, or none> <roads, comma separated>
//          [--limits=5,10] [--every=N] [--from=N] [--gateway-args=--scan-bound,170] [NAME=VALUE ...]
// Roads:
//   plain   the Find over `memory` and `host_references`, as the tip's documents give it
//   stated  the same question over `memory`, `host_records` and `host_references`, with one candidate under the
//           mark's key whose revision is the position that the host states (no field, so it is no result)
//   probe   the host's own road on the tip: one Find for the mark's word, which answers the mark's revision
//   read    the same by a `retire` of the mark's key at order 0, which takes out nothing and answers `changed` with the
//           pair that stands, or `missing`
// Writes runs/<run name>.jsonl (a head line, then one line a Find: its question, road, limit, bytes sent, time, its
// results as `m:`, `h:` or `r:` key@revision, its reports) and runs/<run name>.stderr (the gateway's own log).
import { mkdirSync, writeFileSync } from "node:fs";
import { Gateway, HOME, MARK_KEY, MARK_WORD, WORKSPACE, questions } from "./lib";

const [run, program, principal, statedWord, roadList, ...rest] = process.argv.slice(2);
if (!run || !program || !principal || !statedWord || !roadList) throw new Error("usage: bun drive.ts <run name> <program> <principal> <stated|none> <roads> [options] [NAME=VALUE ...]");
const option = (name: string) => rest.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const LIMITS = (option("limits") ?? "5,10").split(",").map(Number);
const every = Number(option("every") ?? "1");
const first = Number(option("from") ?? "0");
const roads = roadList.split(",");
const extra = Object.fromEntries(rest.filter((word) => !word.startsWith("--") && word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const stated = statedWord === "none" ? null : Number(statedWord);

const gatewayArgs = option("gateway-args")?.split(",") ?? [];
const gateway = new Gateway(program, extra, gatewayArgs);
const bound = await gateway.bind(principal, `${principal}-${run}`, ["memory", "host_records", "host_references"], roads.includes("read") ? ["find", "read", "write"] : ["find", "read"]);
const handle: string = bound.handle;
const lines: string[] = [JSON.stringify({ run, program, env: extra, gateway_args: gatewayArgs, workspace: WORKSPACE, principal, stated, roads, limits: LIMITS, every, bound: { ...bound, handle: "(left out)" } })];
const letter: Record<string, string> = { memory: "m", host_records: "h", host_references: "r" };
let asked = 0;
async function find(q: string, road: string, limit: number, body: Record<string, unknown>): Promise<void> {
    const line = `${JSON.stringify({ find: { request_id: `f${++asked}`, handle, ...body, limit, deadline_ms: 5000 } })}\n`;
    const [text, ms] = await gateway.raw(line);
    const got = JSON.parse(text);
    if (!Array.isArray(got.results)) throw new Error(`${q} ${road}: ${text.slice(0, 300)}`);
    const res = got.results.map((result: any) => `${letter[result.source]}:${result.key}@${result.revision}`);
    const cov = got.sources.map((report: any) => `${report.source}:${report.outcome}:${report.gap ?? ""}:${report.freshness ?? ""}`);
    lines.push(JSON.stringify({ q, road, limit, bytes: line.length, ms: Number(ms.toFixed(3)), res, cov }));
}
const mark = stated === null ? [] : [{ source: "host_records", key: MARK_KEY, revision: stated, fields: [] }];
const ROADS: Record<string, (q: string, query: string, limit: number) => Promise<void>> = {
    plain: (q, query, limit) => find(q, "plain", limit, { query, sources: ["memory", "host_references"] }),
    stated: (q, query, limit) => find(q, "stated", limit, { query, sources: ["memory", "host_records", "host_references"], candidates: mark }),
    probe: (q, _query, _limit) => find(q, "probe", 1, { query: MARK_WORD, sources: ["host_references"] }),
};
let reads = 0;
ROADS.read = async (q) => {
    const line = `${JSON.stringify({ write: { request_id: `r${++reads}`, handle, source: "host_references", write_id: `${principal}-${run}-read-${reads}`, deadline_ms: 5000, retire: { key: MARK_KEY, revision: 0, order: 0 } } })}\n`;
    const [text, ms] = await gateway.raw(line);
    const got = JSON.parse(text);
    const res = got.outcome === "changed" ? [`r:${got.key}@${got.revision}`] : [];
    lines.push(JSON.stringify({ q, road: "read", limit: 1, bytes: line.length, ms: Number(ms.toFixed(3)), res, cov: [`host_references:${got.outcome ?? got.refusal}::`] }));
};
const started = performance.now();
let count = 0;
for (let at = first; at < questions.length; at += every) {
    const question = questions[at];
    for (const limit of LIMITS) for (const road of roads) if ((road !== "probe" && road !== "read") || limit === LIMITS[0]) await ROADS[road](question.id, question.query, limit);
    count += 1;
}
const log = await gateway.end();
mkdirSync(`${HOME}/runs`, { recursive: true });
writeFileSync(`${HOME}/runs/${run}.jsonl`, `${lines.join("\n")}\n`);
writeFileSync(`${HOME}/runs/${run}.stderr`, log);
console.log(`${run}: ${count} questions, ${asked} Finds in ${((performance.now() - started) / 1000).toFixed(1)} s on ${program} ${JSON.stringify(extra)} as ${principal} in ${WORKSPACE}, stated ${stated}`);
