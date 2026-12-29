// Seat h252: the limits line of each finding, once the repeats were made.
import { readFileSync, writeFileSync } from "node:fs";
const D = "/home/tsw/requests/";
const edit = (file: string, from: string, to: string): void => {
    const t = readFileSync(D + file, "utf8");
    if (!t.includes(from)) throw new Error(`${file}: not found: ${from}`);
    writeFileSync(D + file, t.replace(from, to));
    console.log("edited", file);
};
edit("OUTSIDE-use-capture-off-no-road-to-correct.md", "**Limits.** One run a harness;", "**Limits.** Two runs a harness on fresh roots, alike in every entry compared (the refusal, the 0 requests, the later block, the search's results, the mark);");
edit("OUTSIDE-use-what-waits-behind-a-switch.md", "**Limits.** One run a cell;", "**Limits.** Parts 1 and 3 were run twice on fresh roots and came out alike (the 8 that wait, the 3 of 3 read, the lists, the last block); the drop and part 2 once;");
edit("OUTSIDE-use-fold-without-capture.md", "**Limits.** One run a cell;", "**Limits.** Every cell named was run twice on fresh roots, and the two runs are alike in the entries above that were compared (requests behind the fold, those holding the rule, the answer to the question; for part 1 the requests to the two models and which store held each word; the numbers of words are the first run's);");
edit("OUTSIDE-use-opencode-status-memory-off.md", "**Limits.** One run a cell, a scripted model,", "**Limits.** Two runs a cell on fresh roots with the same lines of the status, a scripted model,");
edit("OUTSIDE-use-memory-off-tools-and-guidance-stay.md", "**Limits.** One run a cell;", "**Limits.** The day's cells were run twice with the same tool lists and answers, the second day (`x4`) once; the bytes and counts are the first run's;");
edit("OUTSIDE-use-read-only-memory-by-guesses.md", "**Limits.** One run a cell;", "**Limits.** Steps 1 and 2 were run twice on fresh roots (the same tool lists, answers and stores; the numbers of words are the first run's), step 3 once;");
