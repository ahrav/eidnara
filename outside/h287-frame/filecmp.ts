// Compares the files of two snapshots of one data root: content (files.tsv: sha256, bytes, path) and place
// (inodes.tsv of the live root: path, inode, modification time, bytes), by whose names the path holds.
// usage: bun filecmp.ts <before snapshot> <after snapshot> <tokens dir> <detail file>
// Prints one line: for each owner B, X (a name both hold), G (no name) and A:
//   content changed, added, removed, rewritten with equal content (another inode or modification time)
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ownerOf } from "./owner.ts";

const [before, after, tokensDir, detailFile] = process.argv.slice(2);
if (!before || !after || !tokensDir || !detailFile) throw new Error("usage");
// an artifact object's path holds its digest cut in two directories: the path is also looked at without its slashes
const ownerText = ownerOf(tokensDir);
const owner = (path: string) => ownerText(`${path} ${path.replaceAll("/", "")}`);
const rows = (file: string) => readFileSync(file, "utf8").split("\n").filter((text) => text !== "").map((line) => line.split("\t"));
const content = (snap: string) => new Map(rows(join(snap, "files.tsv")).map(([sum, bytes, path]) => [path as string, `${sum}\t${bytes}`] as const));
const place = (snap: string) => new Map(rows(join(snap, "inodes.tsv")).map(([path, inode, mtime]) => [path as string, `${inode}\t${mtime}`] as const));
const [cw, ci, pw, pi] = [content(before), content(after), place(before), place(after)];
const tally: Record<string, [number, number, number, number]> = { A: [0, 0, 0, 0], B: [0, 0, 0, 0], AB: [0, 0, 0, 0], X: [0, 0, 0, 0], G: [0, 0, 0, 0] };
const detail: string[] = [];
for (const path of [...new Set([...cw.keys(), ...ci.keys()])].sort()) {
    const [w, i] = [cw.get(path), ci.get(path)];
    let kind = -1;
    if (w === undefined) kind = 1;
    else if (i === undefined) kind = 2;
    else if (w !== i) kind = 0;
    else if (pw.get(path) !== pi.get(path)) kind = 3;
    if (kind < 0) continue;
    const who = owner(path);
    (tally[who] as number[])[kind] += 1;
    if (who !== "A") detail.push(`${who}\t${["changed", "added", "removed", "rewritten-equal"][kind]}\t${path}\t${(w ?? "-").replace("\t", ",")}\t${(i ?? "-").replace("\t", ",")}\t${(pw.get(path) ?? "-").replace("\t", ",")}\t${(pi.get(path) ?? "-").replace("\t", ",")}`);
}
writeFileSync(detailFile, `${detail.join("\n")}\n`);
const four = (who: string) => (tally[who] as number[]).join(",");
const bx = [0, 1, 2, 3].map((k) => (tally.B as number[])[k] + (tally.AB as number[])[k]).join(",");
console.log([bx, four("X"), four("G"), four("A")].join("\t"));
