// Seat h299: the result note, from its draft: bun file-result.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("/home/tsw/research/outside/h299/result-draft.md", "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap("taken as dealt; 00:08 UTC on 30 December to the note's time; host x86_64)", "taken as dealt; 00:08 to 02:10 UTC on 30 December, ended ahead of the four hours with the table whole; host x86_64)");
swap(
    "- Twenty-five stories in the place of twelve: the twelve as dealt, and thirteen that the first results asked for (the last rule before a close,",
    "- Twenty-five stories in the place of twelve: thirteen at first (the lead's twelve as I read them, and the two data roots), and twelve that the first results asked for (the last rule before a close,",
);
writeFileSync("/home/tsw/requests/OUTSIDE-explore-result.md", t);
console.log(t.length);
