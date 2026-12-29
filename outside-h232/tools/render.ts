// render.ts KIND LAB...: the table of place by state for one kind of count (rule: the rule's own sentence; word: the
// word in other text; digest; fresh: a new word of an act), each cell as Pi's count / OpenCode's count.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const [kind, ...labs] = process.argv.slice(2) as string[];
const cells = labs.map((lab) => JSON.parse(readFileSync(join(S, "cells", `${lab}.json`), "utf8")));
const places = new Set<string>();
for (const cell of cells) for (const place of Object.keys(cell)) places.add(place);
console.log(`| place (${kind}) | ${labs.join(" | ")} |`);
console.log(`|---|${labs.map(() => "---").join("|")}|`);
for (const place of [...places].sort()) {
    const row = cells.map((cell) => {
        const at = cell[place];
        if (!at) return "-";
        const [p, o] = [at.P[kind as string] ?? 0, at.O[kind as string] ?? 0];
        return p === 0 && o === 0 ? "0" : `${p}/${o}`;
    });
    if (row.every((value) => value === "0" || value === "-")) continue;
    console.log(`| ${place} | ${row.join(" | ")} |`);
}
