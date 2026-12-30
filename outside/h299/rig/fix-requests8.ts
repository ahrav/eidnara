// Seat h299: how far round 2 agrees with round 3, in figures: bun fix-requests8.ts
import { readFileSync, writeFileSync } from "node:fs";
const edit = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 60)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
edit("/home/tsw/requests/OUTSIDE-explore-table-1.md", [
    [
        "Round 2 agrees with it cell for cell but where the notes say otherwise.",
        "Round 2 agrees with it in 69 of 82 lines of owner and readers (23 runs); the 13 others are three known things: the list's second page, which round 2 did not read (2 lines), the story of the drop, which round 3 lengthened (8), and the copy of the data root, which round 2 made without its modes so that its daemon did not start (3).",
    ],
]);
edit("/home/tsw/research/outside/h299/result-draft.md", [
    [
        "stories 1 to 18 and 21 to 25 a second time, the same cell for cell)",
        "stories 1 to 13 a second time in round 2, the same in 69 of 82 lines with the 13 others explained in the table's first part, and stories 14 to 18 and 21 to 25 a second time, the same in 56 of 56)",
    ],
]);
console.log("fixed");
