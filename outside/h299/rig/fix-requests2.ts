// Seat h299: the prototype's size in two requests, as the commit has it: bun fix-requests2.ts
import { readFileSync, writeFileSync } from "node:fs";
const swap = (file: string, from: string, to: string): void => {
    const t = readFileSync(file, "utf8");
    if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 50)}`);
    writeFileSync(file, t.replace(from, to));
};
swap(
    "/home/tsw/requests/OUTSIDE-explore-name-prototype.md",
    "10 files, 113 lines added and 20 taken out in the product, one sentence in `docs/host-wire-protocol.md` and one expectation of a test.",
    "10 files, 121 lines added and 23 taken out: 8 files of the product, one sentence in `docs/host-wire-protocol.md` and one expectation of a test.",
);
swap(
    "/home/tsw/requests/OUTSIDE-explore-table-3.md",
    "The seat's branch holds one change of 8 files (113 lines added, 20 taken out):",
    "The seat's branch holds one change (commit `e429f40a8`, 10 files, 121 lines added, 23 taken out):",
);
console.log("fixed");
