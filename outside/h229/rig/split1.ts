// Splits the first part of the matrix at Pi's capture cell into two requests and mends three places.
import { readFileSync, writeFileSync } from "node:fs";
const dir = "/home/tsw/requests";
let t = readFileSync(`${dir}/OUTSIDE-use-matrix-1.md`, "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
rep("OUTSIDE use: the matrix, part 1 of 3 (how the walk was made, the short table, the Pi row)", "OUTSIDE use: the matrix, part 1 of 4 (how the walk was made, the short table, Pi's tool access and memory writes)");
rep("Parts 2 and 3 are `OUTSIDE-use-matrix-2` (the OpenCode row) and `OUTSIDE-use-matrix-3` (the tool-only row, the counts, the limits).", "The other parts are `OUTSIDE-use-matrix-2` (Pi's automatic capture and history editing), `OUTSIDE-use-matrix-3` (the OpenCode row) and `OUTSIDE-use-matrix-4` (the tool-only row, the counts, the limits).");
rep("see part 3.", "see part 4.");
rep("Pi's own compaction at turn 15 (707,566 bytes, then 213,6xx)", "Pi's own compaction at turn 15 (707,566 bytes, then 213,277)");
rep("The scripted model was sent one extraction request 0 to 3 s later", "The scripted model was sent one extraction request within 3 s");
const at = t.indexOf("### Pi × automatic capture");
if (at < 0) throw new Error("no capture cell");
const head = `OUTSIDE use: the matrix, part 2 of 4 (Pi's automatic capture and history editing)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h229 (use, usability). Part 1, \`OUTSIDE-use-matrix-1\`, says how the walk was made (the default branch at \`0ecf6da830e4\`, the README's Install block, Pi 1.12.0, a scripted model) and holds the short table; the cells are named for their records (\`pi-ship\` is Pi as shipped, \`pi-nosum\` Pi behind Enter alone at setup's summarizer question). R, M, P and Q stand for "release branch", "main branch", 4242 and 4343.

`;
writeFileSync(`${dir}/OUTSIDE-use-matrix-2.md`, head + t.slice(at));
writeFileSync(`${dir}/OUTSIDE-use-matrix-1.md`, t.slice(0, at).trimEnd() + "\n");
console.log("split");
