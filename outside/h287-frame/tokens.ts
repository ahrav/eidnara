// The names by which the rows of a snapshot name each of two workspaces.
// usage: bun tokens.ts <out dir> <A seeds file> <B seeds file> <snapshot dir>...   (the rows of every snapshot are read)
// A seed is one line: a directory, an unmapped workspace id written "unmapped:<id>", or a literal written "literal:<text>".
// From the seeds the program derives the project digests, then follows ids through the rows: an id that stands only in
// rows that name one workspace belongs to that workspace; an id that rows of both hold is shared.
import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [outDir, seedsA, seedsB, ...snaps] = process.argv.slice(2);
if (!outDir || !seedsA || !seedsB || snaps.length === 0) throw new Error("usage");
const sha = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
function seeds(file: string): Set<string> {
    const tokens = new Set<string>();
    for (const line of readFileSync(file, "utf8").split("\n").filter((text) => text !== "")) {
        if (line.startsWith("unmapped:")) {
            const id = line.slice("unmapped:".length);
            const root = `/proc/eidnara-workspace/./${sha(Buffer.concat([Buffer.from("eidnara.portable.workspace.v1"), Buffer.from([0]), Buffer.from(id)]))}`;
            tokens.add(root);
            tokens.add(sha(root));
        } else if (line.startsWith("literal:")) {
            tokens.add(line.slice("literal:".length));
        } else {
            tokens.add(line);
            tokens.add(sha(line));
        }
    }
    return tokens;
}
const lines: string[] = [];
const seenRow = new Set<string>();
for (const snap of snaps) {
    for (const store of readdirSync(join(snap, "rows"))) {
        for (const file of readdirSync(join(snap, "rows", store))) {
            for (const row of readFileSync(join(snap, "rows", store, file), "utf8").split("\n")) {
                if (row === "" || seenRow.has(row)) continue;
                seenRow.add(row);
                lines.push(row);
            }
        }
    }
}
const ID = /\b(?:mem|dec|ses)_[A-Za-z0-9]{8,}|\b(?:srcev-object|srcev|srcocc|srcdesc|principal|project|canonical|obs|evd|prop|anchor|cand|run|job)[:_-][A-Za-z0-9:_-]{16,}|\b[0-9a-f]{64}\b|\b[0-9a-f]{32}\b/g;
const own = { A: seeds(seedsA), B: seeds(seedsB) };
const shared = new Set<string>();
const holds = (line: string, tokens: Set<string>) => { for (const token of tokens) if (line.includes(token)) return true; return false; };
for (let round = 0; round < 6; round += 1) {
    const seen = { A: new Set<string>(), B: new Set<string>() };
    for (const line of lines) {
        const a = holds(line, own.A);
        const b = holds(line, own.B);
        if (!a && !b) continue;
        for (const id of line.match(ID) ?? []) {
            if (a) seen.A.add(id);
            if (b) seen.B.add(id);
        }
    }
    let grew = false;
    for (const id of seen.A) {
        if (seen.B.has(id) || own.B.has(id)) { if (!own.A.has(id) && !own.B.has(id)) shared.add(id); continue; }
        if (!own.A.has(id) && !shared.has(id)) { own.A.add(id); grew = true; }
    }
    for (const id of seen.B) {
        if (seen.A.has(id) || own.A.has(id)) { if (!own.A.has(id) && !own.B.has(id)) shared.add(id); continue; }
        if (!own.B.has(id) && !shared.has(id)) { own.B.add(id); grew = true; }
    }
    if (!grew) break;
}
for (const id of shared) { own.A.delete(id); own.B.delete(id); }
mkdirSync(outDir, { recursive: true });
writeFileSync(join(outDir, "tokens-A.txt"), `${[...own.A].sort().join("\n")}\n`);
writeFileSync(join(outDir, "tokens-B.txt"), `${[...own.B].sort().join("\n")}\n`);
writeFileSync(join(outDir, "tokens-shared.txt"), `${[...shared].sort().join("\n")}\n`);
console.log(JSON.stringify({ rows: lines.length, A: own.A.size, B: own.B.size, shared: shared.size }));
