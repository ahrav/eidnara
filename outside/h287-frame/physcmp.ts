// Compares two censuses of one SQLite file below the row (phys.ts) and prints one line of counts by owner.
// usage: bun physcmp.ts <before prefix> <after prefix> <detail file>
// pages: of the pages whose bytes held the owner's names before (or hold them after, for a page that is new), how many
//        differ. cells: a cell keeps its table and rowid; "moved" is the same bytes at another page or offset, "changed"
//        other bytes under the same rowid, "gone" and "new" a rowid that one side lacks.
// The line: pages before | changed A,B,AB,X,G | B pages before | cells of B moved,changed,gone,new | cells of AB
// moved,changed,gone,new | cells of X and G moved,changed,gone,new | cells of A moved,changed,gone,new
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const [before, after, detailFile] = process.argv.slice(2);
if (!before || !after || !detailFile) throw new Error("usage");
const read = (file: string) => (existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((text) => text !== "") : []);
type Page = { name: string; owner: string; sum: string };
const pages = (prefix: string) => new Map(read(`${prefix}.pages.tsv`).map((line) => { const [pageno, name, , owner, sum] = line.split("\t"); return [pageno as string, { name, owner, sum } as Page] as const; }));
type Cell = { pageno: string; at: string; owner: string; sum: string };
const cells = (prefix: string) => new Map(read(`${prefix}.cells.tsv`).map((line) => { const [name, rowid, pageno, at, owner, sum] = line.split("\t"); return [`${name}\t${rowid}`, { pageno, at, owner, sum } as Cell] as const; }));
const [pw, pi] = [pages(before), pages(after)];
const changed: Record<string, number> = { A: 0, B: 0, AB: 0, X: 0, G: 0 };
const detail: string[] = [];
let bBefore = 0;
for (const page of pw.values()) if (page.owner === "B") bBefore += 1;
for (const pageno of new Set([...pw.keys(), ...pi.keys()])) {
    const [w, i] = [pw.get(pageno), pi.get(pageno)];
    if (w?.sum === i?.sum) continue;
    // a page that held B's names before, or holds them after, counts as B's (AB where A's names stand there on either side)
    const owners = new Set([w?.owner, i?.owner].filter((text) => text !== undefined));
    const who = owners.has("AB") || (owners.has("A") && owners.has("B")) ? "AB" : owners.has("B") ? "B" : owners.has("A") ? "A" : owners.has("X") ? "X" : "G";
    changed[who] = (changed[who] ?? 0) + 1;
    if (who !== "A") detail.push(`page\t${who}\t${pageno}\t${w?.name ?? "-"}:${w?.owner ?? "-"}\t${i?.name ?? "-"}:${i?.owner ?? "-"}`);
}
const [cw, ci] = [cells(before), cells(after)];
const tally: Record<string, [number, number, number, number]> = { A: [0, 0, 0, 0], B: [0, 0, 0, 0], AB: [0, 0, 0, 0], X: [0, 0, 0, 0], G: [0, 0, 0, 0] };
for (const key of new Set([...cw.keys(), ...ci.keys()])) {
    const [w, i] = [cw.get(key), ci.get(key)];
    let kind = -1;
    if (w === undefined) kind = 3;
    else if (i === undefined) kind = 2;
    else if (w.sum !== i.sum) kind = 1;
    else if (w.pageno !== i.pageno || w.at !== i.at) kind = 0;
    if (kind < 0) continue;
    const who = (w ?? i)?.owner ?? "G";
    (tally[who] as [number, number, number, number])[kind] += 1;
    if (who !== "A") detail.push(`cell\t${who}\t${["moved", "changed", "gone", "new"][kind]}\t${key}\t${w ? `${w.pageno}@${w.at}` : "-"}\t${i ? `${i.pageno}@${i.at}` : "-"}`);
}
const four = (who: string) => (tally[who] as number[]).join(",");
const xg = [0, 1, 2, 3].map((k) => (tally.X as number[])[k] + (tally.G as number[])[k]).join(",");
writeFileSync(detailFile, `${detail.join("\n")}\n`);
console.log([pw.size, `${changed.A},${changed.B},${changed.AB},${changed.X},${changed.G}`, bBefore, four("B"), four("AB"), xg, four("A")].join("\t"));
