// Seat h451's second corpus, to see how the counts move with a larger memory: the older half of the default branch's
// merged pull requests as what a memory holds of earlier work (562 memories), the newer half as the changing external
// source, and questions drawn from both by the first corpus's rule. Run: bun corpus-b.ts <commit> <out dir>
// Nothing here is part of the product.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { OMITTED } from "./corpus-terms";

const [commit, out] = process.argv.slice(2);
if (!commit || !out) throw new Error("usage: bun corpus-b.ts <commit> <out dir>");
const ran = spawnSync("git", ["-C", "/data/tsw/checkout", "log", "--first-parent", "--merges", "--format=%s%x09%b%x1e", commit], { encoding: "utf8", maxBuffer: 1 << 28 });
if (ran.status !== 0) throw new Error(ran.stderr);
const ascii = (text: string) => text.replace(/[^\x20-\x7e]+/g, " ").replace(/ +/g, " ").trim();
type Record = { key: string; number: number; title: string };
const all: Record[] = [];
for (const line of ran.stdout.split("\x1e")) {
    const [subject, body] = line.trim().split("\t");
    const number = /^Merge pull request #(\d+) /.exec(subject ?? "");
    const title = ascii((body ?? "").split("\n")[0] ?? "");
    if (!number || title.length === 0) continue;
    all.push({ key: `pr/${number[1]}`, number: Number(number[1]), title });
}
const half = Math.floor(all.length / 2);
// The newer half, newest merge first, is the tracker; the older half, oldest first, is seeded as memory.
const records = all.slice(0, half);
const memories = all.slice(half).reverse().map((record) => ({ name: `h451-pr-${record.number}`, summary: record.title, rationale: "" }));

const words = (text: string) => text.toLowerCase().split(/[^a-z]+/).filter((word) => word.length >= 4 && !OMITTED.has(word));
const inMemories = new Set(memories.flatMap((memory) => words(memory.summary)));
const inTitles = new Set(records.flatMap((record) => words(record.title)));
const shared = [...inMemories].filter((word) => inTitles.has(word)).sort();
type Query = { id: string; words: number; from: string; query: string };
const queries: Query[] = shared.map((word, at) => ({ id: `w1-${at}`, words: 1, from: "shared word", query: word }));
const seen = new Set<string>();
const phrase = (text: string, count: number, from: string) => {
    const picked = [...new Set(words(text))].slice(0, count);
    const query = picked.join(" ");
    if (picked.length !== count || seen.has(query)) return;
    seen.add(query);
    queries.push({ id: `w${count}-${queries.length}`, words: count, from, query });
};
for (const count of [2, 3, 4]) {
    memories.forEach((memory, at) => at % 8 === 0 && phrase(memory.summary, count, "memory"));
    records.forEach((record, at) => at % 8 === 0 && phrase(record.title, count, "pull request title"));
}
mkdirSync(out, { recursive: true });
writeFileSync(`${out}/memories.json`, `${JSON.stringify(memories, null, 1)}\n`);
writeFileSync(`${out}/records.json`, `${JSON.stringify(records, null, 1)}\n`);
writeFileSync(`${out}/queries.json`, `${JSON.stringify(queries, null, 1)}\n`);
const count = (n: number) => queries.filter((query) => query.words === n).length;
console.log(`commit ${commit}: ${memories.length} memories, ${records.length} records, ${queries.length} questions (${count(1)} of one word, ${count(2)} of two, ${count(3)} of three, ${count(4)} of four)`);
