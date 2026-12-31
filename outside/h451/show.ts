// Seat h451: one question, as each run answered it. Run: bun show.ts <question word or id> <limit> <order mh|hm> <run> [<run> ...]
import { readFileSync } from "node:fs";
import { matched, terms } from "./corpus-terms";

const [which, limitText, order, ...runs] = process.argv.slice(2);
const root = "/home/tsw/research/outside";
const memories: { name: string; summary: string; rationale: string }[] = JSON.parse(readFileSync(`${root}/corpus/memories.json`, "utf8"));
const records: { key: string; title: string }[] = JSON.parse(readFileSync(`${root}/corpus/records.json`, "utf8"));
const queries: { id: string; words: number; query: string }[] = JSON.parse(readFileSync(`${root}/corpus/queries.json`, "utf8"));
const seeded: { name: string; object_id: string }[] = JSON.parse(readFileSync(`${root}/seeded-d1.json`, "utf8"));
const query = queries.find((it) => it.id === which || it.query === which);
if (!query) throw new Error(`no question ${which}`);
const wanted = terms(query.query);
const nameOf = new Map(seeded.map((row) => [row.object_id, row.name]));
const memoryOf = new Map(memories.map((it) => [it.name, it]));
const titleOf = new Map(records.map((it) => [it.key, it.title]));
const holding = memories.filter((it) => matched(wanted, `${it.summary}\n${it.rationale}`) > 0).length;
const sent = records.filter((it) => wanted.some((term) => it.title.toLowerCase().includes(term))).slice(0, 100);
console.log(`question ${query.id} "${query.query}", terms ${JSON.stringify(wanted)}: ${holding} memories hold a term; ${sent.length} live records sent (first three: ${sent.slice(0, 3).map((it) => it.key).join(", ")})`);
for (const run of runs) {
    for (const text of readFileSync(`${root}/runs/${run}.jsonl`, "utf8").split("\n")) {
        if (!text.includes(`"q":"${query.id}"`)) continue;
        const line = JSON.parse(text);
        if (line.limit !== Number(limitText) || line.order !== order) continue;
        console.log(`\n${run}, limit ${line.limit}, sources ${order === "mh" ? '["memory","host_records"]' : '["host_records","memory"]'}: reports ${JSON.stringify(line.answer.sources)}`);
        for (const [at, result] of (line.answer.results as any[]).entries()) {
            const text = result.source === "memory" ? memoryOf.get(nameOf.get(result.key)!)!.summary : titleOf.get(result.key)!;
            const whole = result.source === "memory" ? `${text}\n${memoryOf.get(nameOf.get(result.key)!)!.rationale}` : text;
            console.log(`  ${at + 1}. ${result.source} ${result.source === "memory" ? nameOf.get(result.key) : result.key} [${matched(wanted, whole)} of ${wanted.length} terms] ${text.slice(0, 110)}`);
        }
    }
}
