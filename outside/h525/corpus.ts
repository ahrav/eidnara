// Seat h525's corpus: local memories and, as one person's changing external source, the repository's merged pull
// requests with the instants of their commits and of their merge, so that the driver can give the remote's state at
// any instant. Both come from the repository's own records at one commit. Nothing here is part of the product.
// Run: bun corpus.ts <commit> <out dir>
// The memories and the question families w1 to w4 follow the corpora of seats h451 and h495; the family `st` is new.
// Pull request #1448 is left out unread: its merge is skipped by its number, and the commits of its branch are
// dropped by their hashes (excluded-commits.txt, seat h495's list of hashes) before any subject of them is asked of git.
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

const [commit, out] = process.argv.slice(2);
if (!commit || !out) throw new Error("usage: bun corpus.ts <commit> <out dir>");
const git = (args: string[], input?: string) => {
    const ran = spawnSync("git", ["-C", "/data/tsw/checkout", ...args], { encoding: "utf8", maxBuffer: 1 << 28, input });
    if (ran.status !== 0) throw new Error(`git ${args.join(" ")}: ${ran.stderr}`);
    return ran.stdout;
};
// The driver's model of the build's matching is exact for ASCII text alone, so every text is held to printable ASCII.
const ascii = (text: string) => text.replace(/[^\x20-\x7e]+/g, " ").replace(/ +/g, " ").trim();

// Local memory, part 1: one memory for each entry of docs/DECISIONS.md, its heading and its Choice line.
type Memory = { name: string; summary: string; rationale: string };
const memories: Memory[] = [];
const decisions = git(["show", `${commit}:docs/DECISIONS.md`]).split("\n");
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
    memories.push({ name: `h525-${head[1].toLowerCase()}`, summary: ascii(`${head[1]}. ${head[2]}`), rationale: ascii(choice) });
}
// Local memory, part 2: one memory for each entry under "## Done" of docs/ROADMAP.md.
const roadmap = git(["show", `${commit}:docs/ROADMAP.md`]).split("\n");
const from = roadmap.indexOf("## Done");
let done = 0;
for (let at = from + 1; at < roadmap.length && !roadmap[at].startsWith("## "); at++) {
    if (!roadmap[at].startsWith("- ")) continue;
    let text = roadmap[at].slice(2);
    for (let more = at + 1; more < roadmap.length && roadmap[more].startsWith("  "); more++) text += ` ${roadmap[more]}`;
    done += 1;
    memories.push({ name: `h525-done-${done}`, summary: ascii(text), rationale: "" });
}

// The changing external source: the pull requests that the default branch's own line merged. A record holds its
// title (the first line of the merge's body), the instant of its merge, and each commit the merge brought with its
// instant, the oldest first. The driver takes a record to exist from its first commit on, to be `open` until its
// merge, and to hold at an instant the commits made by then.
type Brought = { at: number; subject: string };
type Record = { key: string; number: number; title: string; merged_at: number; commits: Brought[] };
const LEFT_OUT = 1448;
const excluded = new Set(readFileSync("/home/tsw/research/outside/excluded-commits.txt", "utf8").trim().split("\n"));
const merges: { hash: string; number: number; at: number; title: string }[] = [];
for (const line of git(["log", "--first-parent", "--merges", "--format=%H%x09%ct%x09%s%x09%b%x1e", commit]).split("\x1e")) {
    const [hash, at, subject, body] = line.trim().split("\t");
    const number = /^Merge pull request #(\d+) /.exec(subject ?? "");
    if (!number || Number(number[1]) === LEFT_OUT) continue;
    const title = ascii((body ?? "").split("\n")[0] ?? "");
    if (title.length === 0) continue;
    merges.push({ hash, number: Number(number[1]), at: Number(at), title });
}
// The hashes and instants of the commits each merge brought, with no subject read yet.
const brought = new Map<string, { hash: string; at: number }[]>();
let dropped = 0;
const wanted: string[] = [];
for (const merge of merges) {
    const list: { hash: string; at: number }[] = [];
    for (const line of git(["log", "--no-merges", "--format=%H%x09%ct", `${merge.hash}^1..${merge.hash}^2`]).split("\n")) {
        const [hash, at] = line.split("\t");
        if (!hash) continue;
        if (excluded.has(hash)) {
            dropped += 1;
            continue;
        }
        list.push({ hash, at: Number(at) });
        wanted.push(hash);
    }
    brought.set(merge.hash, list);
}
// The subjects of the commits that are kept, asked by hash.
const subjects = new Map<string, string>();
for (const line of git(["log", "--no-walk=unsorted", "--stdin", "--format=%H%x09%s"], `${[...new Set(wanted)].join("\n")}\n`).split("\n")) {
    const at = line.indexOf("\t");
    if (at > 0) subjects.set(line.slice(0, at), ascii(line.slice(at + 1)));
}
const records: Record[] = merges.map((merge) => {
    const commits = (brought.get(merge.hash) ?? [])
        .map((one) => ({ at: Math.min(one.at, merge.at), subject: subjects.get(one.hash) ?? "" }))
        .filter((one) => one.subject.length > 0 && one.subject !== merge.title)
        .sort((a, b) => a.at - b.at);
    return { key: `pr/${merge.number}`, number: merge.number, title: merge.title, merged_at: merge.at, commits };
});
records.sort((a, b) => b.number - a.number);

const OMITTED = new Set("an and are as at be but by for if in into is it no not of on or such that the their then there these they this to was will with".split(" "));
const words = (text: string) => text.toLowerCase().split(/[^a-z]+/).filter((word) => word.length >= 4 && !OMITTED.has(word));
const memoryText = (memory: Memory) => `${memory.summary}\n${memory.rationale}`;

// Questions of one word: every word of four letters or more that stands as a word in a memory and in a title.
const inMemories = new Set(memories.flatMap((memory) => words(memoryText(memory))));
const inTitles = new Set(records.flatMap((record) => words(record.title)));
const shared = [...inMemories].filter((word) => inTitles.has(word)).sort();
type Query = { id: string; family: string; from: string; query: string };
const queries: Query[] = shared.map((word, at) => ({ id: `w1-${at}`, family: "w1", from: "shared word", query: word }));
// Questions of two, three and four content words: the first of each decision's heading and of every eighth title.
const seen = new Set<string>();
const phrase = (text: string, count: number, from: string) => {
    const picked = [...new Set(words(text))].slice(0, count);
    const query = picked.join(" ");
    if (picked.length !== count || seen.has(query)) return;
    seen.add(query);
    queries.push({ id: `w${count}-${queries.length}`, family: `w${count}`, from, query });
};
for (const count of [2, 3, 4]) {
    for (const memory of memories) if (/^h525-d\d/.test(memory.name)) phrase(memory.summary.replace(/^D\d+\. /, ""), count, "decision heading");
    records.forEach((record, at) => at % 8 === 0 && phrase(record.title, count, "pull request title"));
}
// Questions about a record's state, as a person asks a tracker: "open" and every third shared word.
shared.forEach((word, at) => at % 3 === 0 && word !== "open" && queries.push({ id: `st-${at}`, family: "st", from: "state and shared word", query: `open ${word}` }));

mkdirSync(out, { recursive: true });
writeFileSync(`${out}/memories.json`, `${JSON.stringify(memories, null, 1)}\n`);
writeFileSync(`${out}/records.json`, `${JSON.stringify(records)}\n`);
writeFileSync(`${out}/queries.json`, `${JSON.stringify(queries, null, 1)}\n`);
const count = (family: string) => queries.filter((query) => query.family === family).length;
console.log(`commit ${commit}: ${memories.length} memories (${memories.length - done} decisions, ${done} done entries), ${records.length} records, ` +
    `${queries.length} questions (${count("w1")} of one word, ${count("w2")} of two, ${count("w3")} of three, ${count("w4")} of four, ${count("st")} of a state)`);
console.log(`commits kept ${records.reduce((sum, record) => sum + record.commits.length, 0)}, subjects dropped by excluded-commits.txt: ${dropped}; ` +
    `merges from ${new Date(Math.min(...records.map((r) => r.merged_at)) * 1000).toISOString()} to ${new Date(Math.max(...records.map((r) => r.merged_at)) * 1000).toISOString()}`);
