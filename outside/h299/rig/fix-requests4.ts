// Seat h299: the section's number and one cell of the finding on corrections, as the runs have them: bun fix-requests4.ts
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/requests/OUTSIDE-explore-correction-beside-the-rule.md";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 50)}`);
    t = t.replaceAll(from, to);
};
swap("and Section 7.12 says that on such a route", "and Section 7.9 says that on such a route");
swap("`docs/host-wire-protocol.md` Section 7.12 (the sentence quoted above)", "`docs/host-wire-protocol.md` Section 7.9 (the sentence quoted above)");
swap("| s24, the control: both under `alice` | ended, replaced | `main (for this user alone)` | nothing of it |", "| s24, the control: both under `alice` | ended, replaced | `main (for this user alone)` | not run |");
writeFileSync(file, t);
console.log("fixed");
