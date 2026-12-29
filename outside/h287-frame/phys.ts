// The census of one SQLite file below the row: every page with its digest and with whose names its bytes hold, and
// every cell of a rowid table's leaf pages with its rowid, its place (page and offset) and the digest of its bytes.
// usage: bun phys.ts <database file, checkpointed> <dbstat.tsv> <tokens dir> <out prefix>
//   dbstat.tsv: "name<TAB>pageno<TAB>pagetype<TAB>ncell" as SQLite's dbstat table gives it
//   <out>.pages.tsv: pageno, b-tree name, page type, owner, sha256
//   <out>.cells.tsv: table, rowid, pageno, offset, owner, sha256
// An owner is B where the bytes hold a name of B alone, A for A alone, AB for both, X where they hold only a name that
// rows of both workspaces hold, and G where they hold none (owner.ts).
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { ownerOf } from "./owner.ts";

const [dbFile, statFile, tokensDir, out] = process.argv.slice(2);
if (!dbFile || !statFile || !tokensDir || !out) throw new Error("usage");
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const ownerText = ownerOf(tokensDir);
const owner = (bytes: Uint8Array) => ownerText(Buffer.from(bytes).toString("latin1"));
const file = readFileSync(dbFile);
const pageSize = file.readUInt16BE(16) === 1 ? 65536 : file.readUInt16BE(16);
const usable = pageSize - file[20];
const stat = new Map<number, { name: string; type: string }>();
for (const line of readFileSync(statFile, "utf8").split("\n")) {
    if (line === "") continue;
    const [name, pageno, type] = line.split("\t");
    stat.set(Number(pageno), { name: name ?? "", type: type ?? "" });
}
// a varint of at most nine bytes; returns the value and the bytes it took
function varint(page: Uint8Array, at: number): [bigint, number] {
    let value = 0n;
    for (let i = 0; i < 8; i += 1) {
        const byte = page[at + i] ?? 0;
        value = (value << 7n) | BigInt(byte & 0x7f);
        if ((byte & 0x80) === 0) return [value, i + 1];
    }
    return [(value << 8n) | BigInt(page[at + 8] ?? 0), 9];
}
const pages: string[] = [];
const cells: string[] = [];
const count = Math.floor(file.length / pageSize);
for (let pageno = 1; pageno <= count; pageno += 1) {
    const page = file.subarray((pageno - 1) * pageSize, pageno * pageSize);
    const known = stat.get(pageno) ?? { name: "(none)", type: "free" };
    pages.push(`${pageno}\t${known.name}\t${known.type}\t${owner(page)}\t${sha(page)}`);
    const header = pageno === 1 ? 100 : 0;
    if (page[header] !== 0x0d || known.type !== "leaf") continue;
    const ncell = page.readUInt16BE(header + 3);
    for (let i = 0; i < ncell; i += 1) {
        const at = page.readUInt16BE(header + 8 + 2 * i);
        const [payload, n1] = varint(page, at);
        const [rowid, n2] = varint(page, at + n1);
        const size = Number(payload);
        const maxLocal = usable - 35;
        let local = size;
        let overflow = 0;
        if (size > maxLocal) {
            const minLocal = Math.floor(((usable - 12) * 32) / 255) - 23;
            const k = minLocal + ((size - minLocal) % (usable - 4));
            local = k <= maxLocal ? k : minLocal;
            overflow = 4;
        }
        const bytes = page.subarray(at, Math.min(pageSize, at + n1 + n2 + local + overflow));
        cells.push(`${known.name}\t${BigInt.asIntN(64, rowid)}\t${pageno}\t${at}\t${owner(bytes)}\t${sha(bytes)}`);
    }
}
writeFileSync(`${out}.pages.tsv`, `${pages.join("\n")}\n`);
writeFileSync(`${out}.cells.tsv`, `${cells.join("\n")}\n`);
console.log(`${dbFile.split("/").pop()}: ${count} pages of ${pageSize} bytes, ${cells.length} cells of rowid tables`);
