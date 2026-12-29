// Seat h264's scan of one snapshot: bun scan.ts <cell> <snapshot directory> [<label>]
// Looks for each made-up word of the cell's texts, for pieces of it (its first and its last six letters), for the
// SHA-256 of each text and for its byte count in every file under the snapshot but the work tree: the raw bytes of
// each file, each value of each table of each SQLite file (on a copy with its write-ahead log), what a value or a
// file inflates to (raw deflate, zlib, gzip), UTF-16, base64 and hex of each word, and the names of the files.
// After seat h235's scan. Prints JSON: place -> what -> count, and the bytes around the first whole word of a place.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gunzipSync, inflateRawSync, inflateSync } from "node:zlib";

import { type Cell, CELLS, citedText, contractTexts, type Marked, textsOf } from "./markers.ts";

const [cellName, root, label = ""] = process.argv.slice(2) as [string, string, string?];
const base = cellName.replace(/(-(keep|search|stale))+$/, "");
const texts: Marked[] = (CELLS as readonly string[]).includes(base) ? textsOf(base as Cell) : base.startsWith("oc-cited") ? [citedText()] : contractTexts();

interface Needle {
    needle: string;
    what: string;
}
const needles: Needle[] = [];
for (const t of texts) {
    for (const [kind, w] of [["s", t.s], ["q", t.q], ["k", t.k]] as const) {
        needles.push({ needle: w, what: `${t.road}.${kind}` });
        needles.push({ needle: Buffer.from(w).toString("hex"), what: `${t.road}.${kind} as hex` });
        for (let pad = 0; pad < 3; pad++) {
            const whole = Buffer.from("\0".repeat(pad) + w).toString("base64");
            needles.push({ needle: whole.slice(pad === 0 ? 0 : 4, Math.floor((pad + w.length) / 3) * 4), what: `${t.road}.${kind} as base64` });
        }
    }
    needles.push({ needle: t.sha256, what: `${t.road} SHA-256 of the text` });
    needles.push({ needle: Buffer.from(t.sha256, "hex").toString("latin1"), what: `${t.road} SHA-256 of the text, raw` });
    needles.push({ needle: Buffer.from(t.sha256, "hex").toString("base64"), what: `${t.road} SHA-256 of the text, base64` });
}
// A piece counts only where the whole word is not at the same offset.
const pieces: Array<{ piece: string; whole: string; at: number; what: string }> = [];
for (const t of texts)
    for (const [kind, w] of [["s", t.s], ["q", t.q]] as const) {
        pieces.push({ piece: w.slice(0, 6), whole: w, at: 0, what: `${t.road}.${kind} piece (first six)` });
        pieces.push({ piece: w.slice(-6), whole: w, at: w.length - 6, what: `${t.road}.${kind} piece (last six)` });
    }
const lengths = new Map(texts.map((t) => [String(t.bytes), `${t.road} byte count ${t.bytes}`]));

const found = new Map<string, Map<string, number>>();
const first = new Map<string, string>();
const note = (place: string, what: string, n = 1): void => {
    const at = found.get(place) ?? new Map<string, number>();
    at.set(what, (at.get(what) ?? 0) + n);
    found.set(place, at);
};
function count(text: string, needle: string): number {
    let n = 0;
    for (let at = text.indexOf(needle); at >= 0; at = text.indexOf(needle, at + needle.length)) n += 1;
    return n;
}
function look(place: string, bytes: Buffer, depth = 0): void {
    const text = bytes.toString("latin1");
    for (const { needle, what } of needles) {
        const n = count(text, needle);
        if (n === 0) continue;
        note(place, what, n);
        if (/\.[sq]$/.test(what) && !first.has(`${place}\t${what}`)) {
            const at = text.indexOf(needle);
            first.set(`${place}\t${what}`, text.slice(Math.max(0, at - 60), at + needle.length + 40).replace(/[^\x20-\x7e]/g, "."));
        }
    }
    for (const { piece, whole, at, what } of pieces)
        for (let i = text.indexOf(piece); i >= 0; i = text.indexOf(piece, i + 1))
            if (text.slice(i - at, i - at + whole.length) !== whole) note(place, what);
    const wide = bytes.toString("utf16le");
    for (const { needle, what } of needles) if (/\.[sqk]$/.test(what) && wide.includes(needle)) note(`${place} (utf16)`, what);
    if (depth > 1 || bytes.length < 8) return;
    for (const [how, inflate] of [["deflate", inflateRawSync], ["zlib", inflateSync], ["gzip", gunzipSync]] as Array<[string, (b: Buffer) => Buffer]>) {
        try {
            const plain = inflate(bytes);
            if (plain.length > 0) look(`${place} [inflated ${how}]`, plain, depth + 1);
        } catch {
            /* not such a stream */
        }
    }
}

const scratch = mkdtempSync(join(tmpdir(), "h264-scan-"));
let files = 0;
let tables = 0;
let cells = 0;
function sqlite(file: string, place: string): void {
    const copy = join(scratch, `db-${files}.sqlite`);
    copyFileSync(file, copy);
    for (const tail of ["-wal", "-shm"]) if (existsSync(file + tail)) copyFileSync(file + tail, copy + tail);
    let db: Database;
    try {
        db = new Database(copy);
    } catch (error) {
        note(`${place} [sqlite]`, `CANNOT OPEN ${String(error).slice(0, 80)}`);
        return;
    }
    try {
        const names = db.query("SELECT name FROM sqlite_master WHERE type = 'table'").all() as Array<{ name: string }>;
        for (const { name } of names) {
            tables += 1;
            let rows: Array<Record<string, unknown>>;
            try {
                rows = db.query(`SELECT * FROM "${name}"`).all() as Array<Record<string, unknown>>;
            } catch (error) {
                note(`${place} [table ${name}]`, `CANNOT READ ${String(error).slice(0, 80)}`);
                continue;
            }
            for (const row of rows)
                for (const [column, value] of Object.entries(row)) {
                    cells += 1;
                    const at = `${place} [table ${name}.${column}]`;
                    if (typeof value === "string") look(at, Buffer.from(value, "utf8"));
                    else if (value instanceof Uint8Array) look(at, Buffer.from(value));
                    else if (typeof value === "number" || typeof value === "bigint") {
                        const what = lengths.get(String(value));
                        if (what && /byte|len|size/i.test(column)) note(at, what);
                    }
                }
        }
    } finally {
        db.close();
    }
}
function walk(path: string, rel: string): void {
    const stat = lstatSync(path);
    if (stat.isSymbolicLink()) return;
    if (stat.isDirectory()) {
        // The work tree holds the marked files themselves, and node_modules and the plugin's cache hold code.
        if (rel === "work" || rel === "pi/work" || /(^|\/)node_modules$/.test(rel)) return;
        for (const name of readdirSync(path)) walk(join(path, name), rel === "" ? name : `${rel}/${name}`);
        return;
    }
    if (!stat.isFile()) return;
    files += 1;
    for (const { needle, what } of needles) if (rel.includes(needle)) note(`${rel} [the file's name]`, what);
    if (stat.size === 0) return;
    if (stat.size > 300 * 1024 * 1024) {
        note(rel, `SKIPPED ${stat.size} bytes`);
        return;
    }
    let bytes: Buffer;
    try {
        bytes = readFileSync(path);
    } catch (error) {
        note(rel, `CANNOT READ ${String(error).slice(0, 60)}`);
        return;
    }
    if (bytes.subarray(0, 15).toString("latin1") === "SQLite format 3") {
        look(`${rel} [raw bytes of the file]`, bytes, 2);
        if (!/-(wal|shm)$/.test(rel)) sqlite(path, rel);
    } else if (/-wal$/.test(rel)) look(`${rel} [raw bytes of the file]`, bytes, 2);
    else look(rel, bytes);
}
walk(root, "");
rmSync(scratch, { recursive: true, force: true });
const places = Object.fromEntries(
    [...found.entries()].sort(([a], [b]) => a.localeCompare(b)).map(([place, what]) => [place, Object.fromEntries([...what.entries()].sort(([a], [b]) => a.localeCompare(b)))]),
);
console.log(JSON.stringify({ cell: cellName, label, root, files, tables, cells, places, first: Object.fromEntries(first) }, null, 1));
