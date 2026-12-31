// Seat h451: the repository's own labelled set (the 60 memories and 24 questions of
// packages/e2e-tests/tests/fixture-production-search.test.ts, each question with the one record that answers it), laid
// over two sources ten ways, to count under each merge rule how often the answering record is a result.
// Run: bun labelled.ts <data root> <the tip's program> <the prototype's program>
import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { matched, terms } from "./corpus-terms";

const [data, tip, proto] = process.argv.slice(2);
if (!data || !tip || !proto) throw new Error("usage: bun labelled.ts <data root> <the tip's program> <the prototype's program>");
const root = "/home/tsw/research/outside";
const scratch = readFileSync(`${root}/scratch-path`, "utf8").trim();
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: data };
const source = readFileSync("/data/tsw/checkout/packages/e2e-tests/tests/fixture-production-search.test.ts", "utf8");
const block = (name: string) => source.slice(source.indexOf(`const ${name}:`), source.indexOf("\n];", source.indexOf(`const ${name}:`)));
const texts: string[] = block("MEMORIES").split("\n").filter((line) => line.trim().startsWith('"')).map((line) => JSON.parse(line.trim().replace(/,$/, "")));
const questions: [string, number][] = block("QUESTIONS").split("\n").filter((line) => line.trim().startsWith("[")).map((line) => JSON.parse(line.trim().replace(/,$/, "")));
if (texts.length !== 60 || questions.length !== 24) throw new Error(`read ${texts.length} memories and ${questions.length} questions`);
if (texts.some((text) => /[^\x20-\x7e]/.test(text))) throw new Error("a text is not ASCII, and the model reads ASCII alone");

// Ten ways to lay the 60 records over two sources, each a shuffle by a small generator of its own seed: the first 30
// are memories, seeded in that order, and the last 30 are the live records, in the order the host sends them.
const SPLITS = 10;
function shuffled(seed: number): number[] {
    let state = (seed + 1) * 2654435761 >>> 0;
    const next = () => (state = (Math.imul(state, 1664525) + 1013904223) >>> 0) / 4294967296;
    const order = texts.map((_, at) => at);
    for (let at = order.length - 1; at > 0; at--) {
        const with_ = Math.floor(next() * (at + 1));
        [order[at], order[with_]] = [order[with_], order[at]];
    }
    return order;
}
const seedOne = (workspace: string, name: string, summary: string): string => {
    const statement = JSON.stringify({ workspace, existing_project: false, write: { put: { name, memory: { category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
    const ran = spawnSync(proto, ["gateway", "--seed", statement], { env, encoding: "utf8" });
    if (ran.status !== 0) throw new Error(`${name}: ${ran.stdout}${ran.stderr}`);
    return JSON.parse(ran.stdout.trim().split("\n")[0]).object_id;
};

type Rule = "tip" | "sources" | "round-robin" | "least-served";
const RULES: Rule[] = ["tip", "sources", "round-robin", "least-served"];
const LIMITS = [1, 2, 5, 10];
type Row = { split: number; rule: Rule; question: number; limit: number; order: string; held: "memory" | "host_records"; holds: boolean; hit: boolean; ofMemory: number; ofLive: number };
const rows: Row[] = [];
for (let split = 0; split < SPLITS; split++) {
    const order = shuffled(split);
    const [inMemory, inLive] = [order.slice(0, 30), order.slice(30)];
    const workspace = `ws-h451-l${split}`;
    const keyOf = new Map(inMemory.map((at) => [at, seedOne(workspace, `h451-l${split}-${at}`, texts[at])]));
    for (const rule of RULES) {
        const program = rule === "tip" ? tip : proto;
        const child = Bun.spawn([program, "gateway"], { env: rule === "tip" ? env : { ...env, EIDNARA_PROTOTYPE_MERGE: rule }, stdin: "pipe", stdout: "pipe", stderr: "ignore" });
        const reader = child.stdout.getReader();
        const decoder = new TextDecoder();
        let pending = "";
        const ask = async (request: unknown): Promise<any> => {
            child.stdin.write(`${JSON.stringify(request)}\n`);
            await child.stdin.flush();
            for (;;) {
                const at = pending.indexOf("\n");
                if (at >= 0) {
                    const line = pending.slice(0, at);
                    pending = pending.slice(at + 1);
                    return JSON.parse(line);
                }
                const got = await reader.read();
                if (got.done) throw new Error("the gateway's output ended");
                pending += decoder.decode(got.value, { stream: true });
            }
        };
        const bound = await ask({ bind: { request_id: "b1", versions: [1, 2], workspace, principal: "h451", host_session: `h451-l${split}-${rule}`, sources: ["memory", "host_records"], operations: ["find", "read"] } });
        let asked = 0;
        for (const [number, [question, answer]] of questions.entries()) {
            const wanted = terms(question);
            const candidates = inLive.filter((at) => matched(wanted, texts[at]) > 0).map((at) => ({ source: "host_records", key: `rec/${at}`, revision: 1, fields: [texts[at]] }));
            const held = inMemory.includes(answer) ? "memory" : "host_records";
            const answerKey = held === "memory" ? keyOf.get(answer)! : `rec/${answer}`;
            for (const limit of LIMITS) {
                for (const [name, sources] of [["mh", ["memory", "host_records"]], ["hm", ["host_records", "memory"]]] as const) {
                    const got = await ask({ find: { request_id: `f${++asked}`, handle: bound.handle, query: question, sources, limit, deadline_ms: 5000, candidates } });
                    const results: any[] = got.results;
                    const ofMemory = results.filter((r) => r.source === "memory").length;
                    rows.push({ split, rule, question: number, limit, order: name, held, holds: matched(wanted, texts[answer]) > 0, hit: results.some((r) => r.source === held && r.key === answerKey), ofMemory, ofLive: results.length - ofMemory });
                }
            }
        }
        child.stdin.end();
        await child.exited;
    }
}
writeFileSync(`${root}/labelled.jsonl`, `${rows.map((row) => JSON.stringify(row)).join("\n")}\n`);
const pct = (n: number, of: number) => `${n} of ${of} (${((100 * n) / of).toFixed(1)}%)`;
const out: string[] = ["| rule | limit | Finds | the answering record is a result | where a memory answers | where a live record answers | memories a Find, mean | live records a Find, mean |", "| --- | --- | --- | --- | --- | --- | --- | --- |"];
for (const rule of RULES) {
    for (const limit of LIMITS) {
        const of = rows.filter((row) => row.rule === rule && row.limit === limit);
        const [m, h] = [of.filter((row) => row.held === "memory"), of.filter((row) => row.held === "host_records")];
        const hits = (list: Row[]) => list.filter((row) => row.hit).length;
        const mean = (pick: (row: Row) => number) => (of.reduce((sum, row) => sum + pick(row), 0) / of.length).toFixed(2);
        out.push(`| ${rule} | ${limit} | ${of.length} | ${pct(hits(of), of.length)} | ${pct(hits(m), m.length)} | ${pct(hits(h), h.length)} | ${mean((row) => row.ofMemory)} | ${mean((row) => row.ofLive)} |`);
    }
}
const tipRows = rows.filter((row) => row.rule === "tip" && row.limit === 1 && row.order === "mh");
out.push("", `The answering record holds a term of its question in ${tipRows.filter((row) => row.holds).length} of ${tipRows.length} pairs of question and split; a memory answers in ${tipRows.filter((row) => row.held === "memory").length} of them.`);
writeFileSync(`${root}/labelled.md`, `${out.join("\n")}\n`);
console.log(out.join("\n"));
