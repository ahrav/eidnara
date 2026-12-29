// Mends three places of the finding on the table's words.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-table-words-two-ways.md";
let t = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
rep("found 0 results on a data root that held three memories of the project.", "found 0 results for the two queries that the mapped launch answered on the same data root.");
rep("two of which write; the tool mode gave two, each `readOnlyHint: true`.", "of which `eidnara_memory` writes memory; the tool mode gave two, each `readOnlyHint: true`.");
writeFileSync(f, t);
console.log("mended");
