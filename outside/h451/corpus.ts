// Seat h451's corpus: local memories and a changing external source, both from the repository's own records
// at one commit, and the questions asked over both. Run from the checkout: bun corpus.ts <commit> <out dir>
// Nothing here is part of the product.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";

const [commit, out] = process.argv.slice(2);
if (!commit || !out) throw new Error("usage: bun corpus.ts <commit> <out dir>");
const git = (...args: string[]) => {
    const ran = spawnSync("git", ["-C", "/data/tsw/checkout", ...args], { encoding: "utf8", maxBuffer: 1 << 28 });
    if (ran.status !== 0) throw new Error(`git ${args.join(" ")}: ${ran.stderr}`);
    return ran.stdout;
};
// The model of the build's matching is exact for ASCII text alone, so every text is held to printable ASCII.
const ascii = (text: string) => text.replace(/[^\x20-\x7e]+/g, " ").replace(/ +/g, " ").trim();

// Local memory, part 1: one memory for each entry of docs/DECISIONS.md, its heading and its Choice line.
type Memory = { name: string; summary: string; rationale: string };
const memories: Memory[] = [];
const decisions = git("show", `${commit}:docs/DECISIONS.md`).split("\n");
for (let at = 0; at < decisions.length; at++) {
    const head = /^### (D\d+)\. (.*)$/.exec(decisions[at]);
    if (!head) continue;
    let choice = "";
    for (let line = at + 1; line < decisions.length && !decisions[line].startsWith("#"); line++) {
        if (!decisions[line].startsWith("- Choice:")) continue;
        choice = decisions[line].slice("- Choice:".length);
        for (let more = line + 1; more < decisions.length && decisions[more].startsWith("  "); more++) choice += ` ${decisions[more]}`;
        break;
    }
    memories.push({ name: `h451-${head[1].toLowerCase()}`, summary: ascii(`${head[1]}. ${head[2]}`), rationale: ascii(choice) });
}
// Local memory, part 2: one memory for each entry under "## Done" of docs/ROADMAP.md.
const roadmap = git("show", `${commit}:docs/ROADMAP.md`).split("\n");
const from = roadmap.indexOf("## Done");
let done = 0;
for (let at = from + 1; at < roadmap.length && !roadmap[at].startsWith("## "); at++) {
    if (!roadmap[at].startsWith("- ")) continue;
    let text = roadmap[at].slice(2);
    for (let more = at + 1; more < roadmap.length && roadmap[more].startsWith("  "); more++) text += ` ${roadmap[more]}`;
    done += 1;
    memories.push({ name: `h451-done-${done}`, summary: ascii(text), rationale: "" });
}

// The changing external source: the merged pull requests of the default branch, newest first, as a tracker lists them.
type Record = { key: string; number: number; title: string };
const records: Record[] = [];
for (const line of git("log", "--first-parent", "--merges", "--format=%s%x09%b%x1e", commit).split("\x1e")) {
    const [subject, body] = line.trim().split("\t");
    const number = /^Merge pull request #(\d+) /.exec(subject ?? "");
    const title = ascii((body ?? "").split("\n")[0] ?? "");
    if (!number || title.length === 0) continue;
    records.push({ key: `pr/${number[1]}`, number: Number(number[1]), title });
}

// The build's terms of a query (crates/portable-contract/src/rank.rs, query_terms, and the words the build omits).
const OMITTED = new Set("an and are as at be but by for if in into is it no not of on or such that the their then there these they this to was will with".split(" "));
export function terms(query: string): string[] {
    const all: string[] = [];
    for (const piece of query.toLowerCase().split(/[^a-z0-9_]+/)) if (piece.length >= 2 && !all.includes(piece)) all.push(piece);
    const kept = all.filter((term) => !OMITTED.has(term));
    return kept.length > 0 ? kept : all;
}
const words = (text: string) => text.toLowerCase().split(/[^a-z]+/).filter((word) => word.length >= 4 && !OMITTED.has(word));
const holds = (text: string, term: string) => text.toLowerCase().includes(term);
const memoryText = (memory: Memory) => `${memory.summary}\n${memory.rationale}`;

// Questions of one word: every word of four letters or more that stands as a word in a memory and in a title.
const inMemories = new Set(memories.flatMap((memory) => words(memoryText(memory))));
const inTitles = new Set(records.flatMap((record) => words(record.title)));
const shared = [...inMemories].filter((word) => inTitles.has(word)).sort();
type Query = { id: string; words: number; from: string; query: string };
const queries: Query[] = shared.map((word, at) => ({ id: `w1-${at}`, words: 1, from: "shared word", query: word }));
// Questions of two, three and four words: the first content words of each decision's heading and of every eighth title.
const seen = new Set<string>();
const phrase = (text: string, count: number, from: string) => {
    const picked = [...new Set(words(text))].slice(0, count);
    const query = picked.join(" ");
    if (picked.length !== count || seen.has(query)) return;
    seen.add(query);
    queries.push({ id: `w${count}-${queries.length}`, words: count, from, query });
};
for (const count of [2, 3, 4]) {
    for (const memory of memories) if (memory.name.startsWith("h451-d") && !memory.name.startsWith("h451-done")) phrase(memory.summary.replace(/^D\d+\. /, ""), count, "decision heading");
    records.forEach((record, at) => at % 8 === 0 && phrase(record.title, count, "pull request title"));
}

mkdirSync(out, { recursive: true });
writeFileSync(`${out}/memories.json`, `${JSON.stringify(memories, null, 1)}\n`);
writeFileSync(`${out}/records.json`, `${JSON.stringify(records, null, 1)}\n`);
writeFileSync(`${out}/queries.json`, `${JSON.stringify(queries, null, 1)}\n`);
const count = (n: number) => queries.filter((query) => query.words === n).length;
console.log(`commit ${commit}: ${memories.length} memories (${memories.length - done} decisions, ${done} done entries), ${records.length} records, ` +
    `${queries.length} questions (${count(1)} of one word, ${count(2)} of two, ${count(3)} of three, ${count(4)} of four)`);
console.log(`memory text bytes ${memories.reduce((sum, memory) => sum + memoryText(memory).length, 0)}, title bytes ${records.reduce((sum, record) => sum + record.title.length, 0)}`);
void holds;
