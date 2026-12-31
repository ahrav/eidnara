// Seat h451's driver: one `eidnara-host gateway`, one version 2 binding over `memory` and `host_records`, and for every
// question of the corpus the spanning Finds of the bet, each with the live records a host would have fetched for it.
// Run: bun drive.ts <run name> <data root> <program> [--per-source] [NAME=VALUE ...]
// Writes runs/<run name>.jsonl (one line a Find: its question, limit, order of sources, wall time and whole answer)
// and runs/<run name>.stderr (the gateway's own log).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { terms } from "./corpus-terms";

const [run, data, program, ...rest] = process.argv.slice(2);
if (!run || !data || !program) throw new Error("usage: bun drive.ts <run name> <data root> <program> [--per-source] [NAME=VALUE ...]");
const perSource = rest.includes("--per-source");
// A binding of version 1 alone, to see that a rule of the prototype leaves it as it is.
const versions = rest.includes("--v1") ? [1] : [1, 2];
// The same page of live records sent in the opposite order, to see what part the order sent plays.
const reversed = rest.includes("--reverse");
const extra = Object.fromEntries(rest.filter((word) => word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const scratch = readFileSync("/home/tsw/research/outside/scratch-path", "utf8").trim();
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: data, ...extra };
// The corpus by name: `corpus` (the decisions and the roadmap against the pull requests) or `corpus-b` (the older half of
// the pull requests against the newer half), each with a workspace and a directory of runs of its own.
const corpusName = process.env.H451_CORPUS ?? "corpus";
const corpus = `/home/tsw/research/outside/${corpusName}`;
const workspace = corpusName === "corpus" ? "ws-h451" : "ws-h451-b";
const runs = corpusName === "corpus" ? "runs" : "runs-b";
const records: { key: string; title: string }[] = JSON.parse(readFileSync(`${corpus}/records.json`, "utf8"));
const queries: { id: string; words: number; query: string }[] = JSON.parse(readFileSync(`${corpus}/queries.json`, "utf8"));
const lowered = records.map((record) => record.title.toLowerCase());
const PAGE = 100;
const LIMITS = [1, 2, 5, 10, 32];
const ORDERS: [string, string[]][] = [["mh", ["memory", "host_records"]], ["hm", ["host_records", "memory"]]];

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
async function ask(request: unknown): Promise<[any, number]> {
    const line = `${JSON.stringify(request)}\n`;
    const sent = performance.now();
    child.stdin.write(line);
    await child.stdin.flush();
    const got = await answer();
    return [JSON.parse(got), performance.now() - sent];
}

const [bound] = await ask({ bind: { request_id: "b1", versions, workspace, principal: "h451", host_session: `h451-${run}`, sources: ["memory", "host_records"], operations: ["find", "read"] } });
if (typeof bound.handle !== "string") throw new Error(`no binding: ${JSON.stringify(bound)}`);
const handle: string = bound.handle;
const head = { run, program, env: extra, bound: { ...bound, handle: "(left out)" }, page: PAGE };
const lines: string[] = [JSON.stringify(head)];
let asked = 0;
const started = Date.now();
for (const query of queries) {
    // The host's fetch: the tracker's records that hold a word of the question, in the tracker's own order (newest
    // merge first), cut at the tracker's page.
    const wanted = terms(query.query);
    const candidates = records
        .filter((_, at) => wanted.some((term) => lowered[at].includes(term)))
        .slice(0, PAGE)
        .map((record) => ({ source: "host_records", key: record.key, revision: 1, fields: [record.title] }));
    if (reversed) candidates.reverse();
    const find = (sources: string[], limit: number, withCandidates: boolean) => ({
        find: { request_id: `f${++asked}`, handle, query: query.query, sources, limit, deadline_ms: 5000, ...(withCandidates ? { candidates } : {}) },
    });
    for (const limit of LIMITS) {
        for (const [order, sources] of ORDERS) {
            const [got, ms] = await ask(find(sources, limit, true));
            lines.push(JSON.stringify({ q: query.id, limit, order, sent: candidates.length, ms: Number(ms.toFixed(3)), answer: got }));
        }
    }
    if (perSource) {
        const [memory, memoryMs] = await ask(find(["memory"], 32, false));
        lines.push(JSON.stringify({ q: query.id, limit: 32, order: "m", sent: 0, ms: Number(memoryMs.toFixed(3)), answer: memory }));
        const [live, liveMs] = await ask(find(["host_records"], 32, true));
        lines.push(JSON.stringify({ q: query.id, limit: 32, order: "h", sent: candidates.length, ms: Number(liveMs.toFixed(3)), answer: live }));
    }
}
child.stdin.end();
const status = await child.exited;
mkdirSync(`/home/tsw/research/outside/${runs}`, { recursive: true });
writeFileSync(`/home/tsw/research/outside/${runs}/${run}.jsonl`, `${lines.join("\n")}\n`);
writeFileSync(`/home/tsw/research/outside/${runs}/${run}.stderr`, await errors);
console.log(`${run}: ${asked} Finds in ${Date.now() - started} ms, gateway exit ${status}, bound at version ${bound.version ?? "?"}`);
