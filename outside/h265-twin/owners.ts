// How the rows of one snapshot name their workspace, table by table.
// usage: bun owners.ts <snapshot dir> <tokens dir>
// Prints: store, table, rows, A, B, AB (holds a name of each), X (holds only a name that rows of both hold), G (names neither).
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [snap, tokensDir] = process.argv.slice(2);
if (!snap || !tokensDir) throw new Error("usage");
const list = (file: string) => readFileSync(join(tokensDir, file), "utf8").split("\n").filter((text) => text !== "");
const [A, B, X] = [list("tokens-A.txt"), list("tokens-B.txt"), list("tokens-shared.txt")];
const holds = (line: string, tokens: string[]) => tokens.some((token) => line.includes(token));
console.log("store\ttable\trows\tA\tB\tAB\tX\tG");
const total = { rows: 0, A: 0, B: 0, AB: 0, X: 0, G: 0 };
for (const store of ["kernel", "store", "search"]) {
    const dir = join(snap, "rows", store);
    if (!existsSync(dir)) continue;
    for (const file of readdirSync(dir).sort()) {
        const rows = readFileSync(join(dir, file), "utf8").split("\n").filter((text) => text !== "");
        if (rows.length === 0) continue;
        const tally = { A: 0, B: 0, AB: 0, X: 0, G: 0 };
        for (const line of rows) {
            const [a, b] = [holds(line, A), holds(line, B)];
            tally[a && b ? "AB" : b ? "B" : a ? "A" : holds(line, X) ? "X" : "G"] += 1;
        }
        console.log([store, file.replace(/\.rows$/, ""), rows.length, tally.A, tally.B, tally.AB, tally.X, tally.G].join("\t"));
        total.rows += rows.length;
        for (const key of ["A", "B", "AB", "X", "G"] as const) total[key] += tally[key];
    }
}
console.log(["all", "all", total.rows, total.A, total.B, total.AB, total.X, total.G].join("\t"));
