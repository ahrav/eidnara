// Seat h495's corpus: local memories and, as one person's changing external source, the repository's merged pull
// requests, both from the repository's own records at one commit, and the questions asked over both.
// Run: bun corpus.ts <commit> <out dir>. Nothing here is part of the product.
// The memories and the questions of one to four content words follow seat h451's corpus; the records are longer here
// (a title and the subjects of the pull request's commits), there are more of them than one Find takes (1,024), and a
// fifth family of questions is written as a person writes, with its stop words.
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

const [commit, out] = process.argv.slice(2);
if (!commit || !out) throw new Error("usage: bun corpus.ts <commit> <out dir>");
const git = (...args: string[]) => {
    const ran = spawnSync("git", ["-C", "/data/tsw/checkout", ...args], { encoding: "utf8", maxBuffer: 1 << 28 });
    if (ran.status !== 0) throw new Error(`git ${args.join(" ")}: ${ran.stderr}`);
    return ran.stdout;
};
// The host's model of the build's matching is exact for ASCII text alone, so every text is held to printable ASCII.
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
    memories.push({ name: `h495-${head[1].toLowerCase()}`, summary: ascii(`${head[1]}. ${head[2]}`), rationale: ascii(choice) });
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
    memories.push({ name: `h495-done-${done}`, summary: ascii(text), rationale: "" });
}

// The changing external source: the merged pull requests of the default branch, newest first, as a tracker lists
// them. A record's text is the title and, line by line, the subjects of the commits the merge brought, cut at a
// line so that it stays within the 4,096 bytes of a candidate's fields. Pull request #1448 is left out unread, as the
// lead's bound on this seat names it: no merge of the default branch's own line is its merge, and the 24 commits of
// its branch's own line, which reached the default branch inside another pull request's merge, are dropped here by
// their hashes (excluded-commits.txt, made by `git rev-list --first-parent` of its head down to the default branch's
// own line) before anything of them is kept or printed.
type Record = { key: string; number: number; title: string; text: string };
const records: Record[] = [];
const LEFT_OUT = 1448;
const excluded = new Set(readFileSync("/home/tsw/research/outside/excluded-commits.txt", "utf8").trim().split("\n"));
let dropped = 0;
for (const line of git("log", "--first-parent", "--merges", "--format=%H%x09%s%x09%b%x1e", commit).split("\x1e")) {
    const [hash, subject, body] = line.trim().split("\t");
    const number = /^Merge pull request #(\d+) /.exec(subject ?? "");
    if (!number || Number(number[1]) === LEFT_OUT) continue;
    const title = ascii((body ?? "").split("\n")[0] ?? "");
    if (title.length === 0) continue;
    let text = title;
    for (const brought of git("log", "--no-merges", "--format=%H%x09%s", `${hash}^1..${hash}^2`).split("\n")) {
        const [commitHash, commitSubject] = brought.split("\t");
        if (excluded.has(commitHash)) {
            dropped += 1;
            continue;
        }
        const more = ascii(commitSubject ?? "");
        if (more.length === 0 || more === title) continue;
        if (text.length + 1 + more.length > 4096) break;
        text += `\n${more}`;
    }
    records.push({ key: `pr/${number[1]}`, number: Number(number[1]), title, text });
}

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
    for (const memory of memories) if (/^h495-d\d/.test(memory.name)) phrase(memory.summary.replace(/^D\d+\. /, ""), count, "decision heading");
    records.forEach((record, at) => at % 8 === 0 && phrase(record.title, count, "pull request title"));
}
// Questions as written: the first six words of each decision's heading and of every fourth title, letters and digits
// kept and every other character a space, so the stop words a person writes stand in them.
const written = (text: string, from: string) => {
    const query = text.replace(/[^A-Za-z0-9 ]+/g, " ").split(/ +/).filter((word) => word.length > 0).slice(0, 6).join(" ");
    if (query.split(" ").length < 4 || seen.has(query)) return;
    seen.add(query);
    queries.push({ id: `nat-${queries.length}`, family: "nat", from, query });
};
for (const memory of memories) if (/^h495-d\d/.test(memory.name)) written(memory.summary.replace(/^D\d+\. /, ""), "decision heading");
records.forEach((record, at) => at % 4 === 0 && written(record.title, "pull request title"));

mkdirSync(out, { recursive: true });
writeFileSync(`${out}/memories.json`, `${JSON.stringify(memories, null, 1)}\n`);
writeFileSync(`${out}/records.json`, `${JSON.stringify(records, null, 1)}\n`);
writeFileSync(`${out}/queries.json`, `${JSON.stringify(queries, null, 1)}\n`);
const count = (family: string) => queries.filter((query) => query.family === family).length;
const bytes = records.reduce((sum, record) => sum + record.text.length, 0);
console.log(`commit ${commit}: ${memories.length} memories (${memories.length - done} decisions, ${done} done entries), ${records.length} records, ` +
    `${queries.length} questions (${count("w1")} of one word, ${count("w2")} of two, ${count("w3")} of three, ${count("w4")} of four, ${count("nat")} as written)`);
console.log(`memory text bytes ${memories.reduce((sum, memory) => sum + memoryText(memory).length, 0)}, record text bytes ${bytes}, ` +
    `mean ${Math.round(bytes / records.length)}, longest ${Math.max(...records.map((record) => record.text.length))}; ` +
    `subjects dropped by excluded-commits.txt: ${dropped}`);
