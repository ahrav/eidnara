// Seat h299: the result note's count of reopened sessions, with the second pass of story 15: bun fix-result2.ts
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/requests/OUTSIDE-explore-result.md";
let t = readFileSync(file, "utf8");
const from = "(12 of 12 reopened sessions, 0 of 12 rules stored; `OUTSIDE-explore-refused-for-the-folder`)";
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(from, "(14 of 14 reopened sessions, 0 of 14 rules stored; `OUTSIDE-explore-refused-for-the-folder`)");
writeFileSync(file, t);
console.log("fixed", t.length);
