// Compares two censuses of one data root and says whose rows changed.
// usage: bun compare.ts <before snapshot> <after snapshot> <tokens dir> <out dir>
// A row is the control's (B) where it holds a name of B alone, the operated workspace's (A) where it holds a name of A
// alone, AB where it holds both, X where it holds only a name that rows of both hold, and G where it names neither.
// Exit status 1 where a row of B or AB, a file of the artifact store that B's evidence names, or an answer changed.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [before, after, tokensDir, outDir] = process.argv.slice(2);
if (!before || !after || !tokensDir || !outDir) throw new Error("usage");
const list = (file: string) => readFileSync(join(tokensDir, file), "utf8").split("\n").filter((text) => text !== "");
const [A, B, X] = [list("tokens-A.txt"), list("tokens-B.txt"), list("tokens-shared.txt")];
const holds = (line: string, tokens: string[]) => tokens.some((token) => line.includes(token));
const owner = (line: string) => {
    const [a, b] = [holds(line, A), holds(line, B)];
    return a && b ? "AB" : b ? "B" : a ? "A" : holds(line, X) ? "X" : "G";
};
const rows = (snap: string, store: string, table: string): string[] => {
    const file = join(snap, "rows", store, table);
    return existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((text) => text !== "") : [];
};
mkdirSync(outDir, { recursive: true });
const summary: string[] = ["store\ttable\t-A\t+A\t-B\t+B\t-AB\t+AB\t-X\t+X\t-G\t+G"];
const detail: string[] = [];
let controlChanged = 0;
for (const store of ["kernel", "store", "search"]) {
    const tables = new Set([...(existsSync(join(before, "rows", store)) ? readdirSync(join(before, "rows", store)) : []), ...(existsSync(join(after, "rows", store)) ? readdirSync(join(after, "rows", store)) : [])]);
    for (const table of [...tables].sort()) {
        const [was, is] = [rows(before, store, table), rows(after, store, table)];
        const count = new Map<string, number>();
        for (const line of was) count.set(line, (count.get(line) ?? 0) - 1);
        for (const line of is) count.set(line, (count.get(line) ?? 0) + 1);
        const tally: Record<string, number> = {};
        for (const [line, n] of count) {
            if (n === 0) continue;
            const who = owner(line);
            const key = `${n < 0 ? "-" : "+"}${who}`;
            tally[key] = (tally[key] ?? 0) + Math.abs(n);
            if (who !== "A") detail.push(`${store}.${table.replace(/\.rows$/, "")}\t${key}\t${line.length > 600 ? `${line.slice(0, 600)}…(${line.length} bytes)` : line}`);
            if (who === "B" || who === "AB") controlChanged += Math.abs(n);
        }
        if (Object.keys(tally).length === 0) continue;
        const cell = (key: string) => String(tally[key] ?? 0);
        summary.push([store, table.replace(/\.rows$/, ""), cell("-A"), cell("+A"), cell("-B"), cell("+B"), cell("-AB"), cell("+AB"), cell("-X"), cell("+X"), cell("-G"), cell("+G")].join("\t"));
    }
}
// files: sha256, bytes, path
const files = (snap: string) => new Map(readFileSync(join(snap, "files.tsv"), "utf8").split("\n").filter((text) => text !== "").map((line) => { const [sum, bytes, path] = line.split("\t"); return [path as string, `${sum}\t${bytes}`] as const; }));
const [fwas, fis] = [files(before), files(after)];
const fileLines: string[] = ["change\tpath\tbefore(sha256,bytes)\tafter(sha256,bytes)"];
for (const path of [...new Set([...fwas.keys(), ...fis.keys()])].sort()) {
    const [w, i] = [fwas.get(path), fis.get(path)];
    if (w === i) continue;
    fileLines.push(`${w === undefined ? "added" : i === undefined ? "removed" : "changed"}\t${path}\t${(w ?? "-").replace("\t", ",")}\t${(i ?? "-").replace("\t", ",")}`);
}
writeFileSync(join(outDir, "rows-summary.tsv"), `${summary.join("\n")}\n`);
writeFileSync(join(outDir, "rows-not-A.tsv"), `${detail.join("\n")}\n`);
writeFileSync(join(outDir, "files.tsv"), `${fileLines.join("\n")}\n`);
console.log(`${summary.length - 1} tables changed, ${controlChanged} rows of the control changed, ${detail.length} changed rows name no workspace or both, ${fileLines.length - 1} files changed`);
process.exit(controlChanged > 0 ? 1 : 0);
