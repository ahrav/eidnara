// Seat h339: the table of the playing, one line a row of the isolation set: bun table.ts <serial tag> <concurrent tag>
// Reads the set's own rows as its run printed them, the stories, and what the people saw in the two playings; writes
// the table in parts of at most 14,000 characters under <S>/out/table-<n>.md, and the counts to standard output.
import { readFileSync, writeFileSync } from "node:fs";
import { DIFFERS } from "./differs";
import { S } from "./lib";
import { STORIES1 } from "./stories1";
import { STORIES2 } from "./stories2";
import { STORIES3 } from "./stories3";

const [serial = "s", concurrent = "c"] = process.argv.slice(2);
const STORIES = { ...STORIES1, ...STORIES2, ...STORIES3 };
interface Saw {
    row: string;
    road: string;
    saw: string;
    same: boolean | null;
}
const read = (tag: string): Map<string, Saw[]> => {
    const by = new Map<string, Saw[]>();
    let text = "";
    try {
        text = readFileSync(`${S}/out/saw-${tag}.jsonl`, "utf8");
    } catch {
        return by;
    }
    for (const line of text.split("\n").filter(Boolean)) {
        const saw = JSON.parse(line) as Saw;
        const row = saw.row.replace(/b$/, (m) => (saw.row.startsWith("3b") ? m : ""));
        by.set(row, [...(by.get(row) ?? []), saw]);
    }
    return by;
};
const cell = (text: string): string => text.replaceAll("|", "\\|").replace(/\s+/g, " ").trim();
const set = readFileSync("/home/tsw/research/outside/set/rows-fixture.txt", "utf8")
    .split("\n")
    .filter(Boolean)
    .map((line) => line.split(" | ").map((c) => c.replace(/^\| /, "").trim()));
const [s, c] = [read(serial), read(concurrent)];
const merged = (saws: Saw[] | undefined): { saw: string; same: boolean | null; road: string } | undefined => {
    if (!saws || saws.length === 0) return undefined;
    const same = saws[0]?.row === "1.13" ? false : saws.some((x) => x.same === false) ? false : saws.every((x) => x.same === true) ? true : null;
    return { saw: saws.map((x) => x.saw).join(" Then: "), same, road: saws[0]?.road ?? "" };
};
const digits = (text: string): string => text.replace(/mem_[0-9a-f]{32}/g, "mem").replace(/\d+/g, "#").replace(/"[^"]*read at[^"]*"/g, "");
const lines: string[] = [];
const counts = { rows: 0, same: 0, differs: 0, unreachable: 0, concurrentOther: 0, notPlayed: 0 };
for (const fields of set) {
    const [row = "", , answered = ""] = fields;
    const [story, reach] = STORIES[row] ?? ["(no story)", "?"];
    const one = merged(s.get(row));
    const two = merged(c.get(row));
    counts.rows += 1;
    if (!one) counts.notPlayed += 1;
    else if (one.same === true) counts.same += 1;
    else if (one.same === false) counts.differs += 1;
    else counts.unreachable += 1;
    let both = "not played";
    if (two && one) {
        const alike = two.same === one.same && digits(two.saw) === digits(one.saw);
        both = alike ? "the same" : two.same === one.same ? `the same outcome; in its words: ${two.saw}` : `OTHER: ${two.saw}`;
        if (two.same !== one.same) counts.concurrentOther += 1;
    } else if (two) both = two.saw;
    const differs = DIFFERS[row] ?? (one?.same === true ? "nothing" : one?.same === null ? "the row as stated is a host's alone; the people's part is in the cell to the left" : "see the people's cell");
    lines.push(`| ${row} | ${cell(story)} | ${cell(reach)} | ${cell(answered)} | ${cell(one?.saw ?? "not played")} | ${cell(both)} | ${cell(differs)} |`);
}
const head = "| Row | The story, with real sessions | Can a person reach it with what ships | What the set's client saw (`answered today`) | What the people saw, one row after the other on one data root | With every case's people at work at once | Where the two differ |\n|---|---|---|---|---|---|---|";
const parts: string[][] = [[]];
let size = head.length;
for (const line of lines) {
    if (size + line.length + 1 > 10_700) {
        parts.push([]);
        size = head.length;
    }
    (parts.at(-1) as string[]).push(line);
    size += line.length + 1;
}
parts.forEach((part, at) => writeFileSync(`${S}/out/table-${at + 1}.md`, `${head}\n${part.join("\n")}\n`));
console.log(JSON.stringify({ ...counts, parts: parts.length, sizes: parts.map((p) => head.length + p.join("\n").length) }));
