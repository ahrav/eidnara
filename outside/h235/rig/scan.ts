// Seat h235's scan: bun scan.ts <label> <root>...
// Looks for the made-up words, for digests of the listed tools' results and for their lengths in every file under
// the roots: raw bytes of each file, each value of each table of each SQLite file (opened on a copy, with its
// write-ahead log), and what a raw-deflate or gzip value or file inflates to. Prints one line a place.
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync, inflateRawSync, inflateSync } from "node:zlib";

const S = "/data/tsw/tmp/h235.Wg71PQ";
const [label, ...roots] = process.argv.slice(2);
const WORD = /vexorquint[a-z]*|zimbrakontrol/gi;
const SKIP = /\/(harness-closures|host-bootstrap|pi-runner|node_modules|bin|models|repos|snapshot)(\/|$)/;
// Digests of each result's text as the tool gave it, and with a line end behind it: SHA-256, SHA-1 and MD5, as lower
// hex, upper hex, base64 and raw bytes.
const digests = new Map<string, string>();
const lengths = new Map<string, string>();
for (const name of readdirSync(`${S}/canary`)) {
    const text = readFileSync(`${S}/canary/${name}`);
    for (const [form, bytes] of [["", text], ["+nl", Buffer.concat([text, Buffer.from("\n")])], ["json", Buffer.from(JSON.stringify(text.toString("utf8")))]] as Array<[string, Buffer]>)
        for (const algorithm of ["sha256", "sha1", "md5"]) {
            const d = createHash(algorithm).update(bytes).digest();
            const what = `${algorithm}(${name}${form})`;
            digests.set(d.toString("hex"), what);
            digests.set(d.toString("hex").toUpperCase(), what);
            digests.set(d.toString("base64"), what);
            digests.set(d.toString("latin1"), `${what} raw`);
        }
    if (text.length > 100_000) lengths.set(String(text.length), `bytes(${name})`);
}
const found = new Map<string, Map<string, number>>();
const note = (place: string, what: string, n = 1): void => {
    const at = found.get(place) ?? new Map<string, number>();
    at.set(what, (at.get(what) ?? 0) + n);
    found.set(place, at);
};
function look(place: string, bytes: Buffer, depth = 0): void {
    const text = bytes.toString("latin1");
    for (const m of text.matchAll(WORD)) note(place, m[0].toLowerCase());
    for (const [digest, what] of digests) if (text.includes(digest)) note(place, `DIGEST ${what}`);
    for (const [length, what] of lengths) if (new RegExp(`(^|[^0-9])${length}([^0-9]|$)`).test(text)) note(place, `LENGTH ${what}=${length}`);
    // UTF-16 text, as some stores keep it.
    const wide = bytes.toString("utf16le");
    for (const m of wide.matchAll(WORD)) note(`${place} (utf16)`, m[0].toLowerCase());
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
// The word as base64 in each of its three alignments, and as hex.
const coded = new Map<string, string>();
for (const word of ["vexorquint", "zimbrakontrol"]) {
    for (let pad = 0; pad < 3; pad++) {
        const whole = Buffer.from("\0".repeat(pad) + word).toString("base64");
        const from = pad === 0 ? 0 : 4;
        const to = Math.floor((pad + word.length) / 3) * 4;
        coded.set(whole.slice(from, to), `BASE64 ${word}`);
    }
    coded.set(Buffer.from(word).toString("hex"), `HEX ${word}`);
}
const lookAll = (place: string, bytes: Buffer): void => {
    look(place, bytes);
    const text = bytes.toString("latin1");
    for (const [code, what] of coded) if (text.includes(code)) note(place, what);
};

const scratch = mkdtempSync(`${S}/t/scan-`);
let files = 0;
let tables = 0;
function sqlite(file: string): void {
    const copy = join(scratch, `db-${files}.sqlite`);
    copyFileSync(file, copy);
    for (const tail of ["-wal", "-shm"]) if (existsSync(file + tail)) copyFileSync(file + tail, copy + tail);
    let db: Database;
    try {
        db = new Database(copy);
    } catch (error) {
        note(`${file} [sqlite]`, `CANNOT OPEN ${String(error).slice(0, 80)}`);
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
                note(`${file} [table ${name}]`, `CANNOT READ ${String(error).slice(0, 80)}`);
                continue;
            }
            for (const row of rows)
                for (const [column, value] of Object.entries(row)) {
                    if (typeof value === "string") lookAll(`${file} [table ${name}.${column}]`, Buffer.from(value, "utf8"));
                    else if (value instanceof Uint8Array) lookAll(`${file} [table ${name}.${column}]`, Buffer.from(value));
                    else if (typeof value === "number" || typeof value === "bigint") for (const [length, what] of lengths) if (String(value) === length) note(`${file} [table ${name}.${column}]`, `LENGTH ${what}=${length}`);
                }
        }
    } finally {
        db.close();
    }
}
function walk(path: string): void {
    const stat = lstatSync(path);
    if (stat.isSymbolicLink()) return;
    if (stat.isDirectory()) {
        if (SKIP.test(`${path}/`)) return;
        for (const name of readdirSync(path)) walk(join(path, name));
        return;
    }
    if (!stat.isFile() || stat.size === 0) return;
    files += 1;
    if (stat.size > 300 * 1024 * 1024) {
        note(path, `SKIPPED ${stat.size} bytes`);
        return;
    }
    const bytes = readFileSync(path);
    if (bytes.subarray(0, 15).toString("latin1") === "SQLite format 3") {
        look(`${path} [raw bytes of the file]`, bytes, 2);
        if (!/-(wal|shm)$/.test(path)) sqlite(path);
    } else if (/-wal$/.test(path)) look(`${path} [raw bytes of the file]`, bytes, 2);
    else lookAll(path, bytes);
}
for (const root of roots) if (existsSync(root)) walk(root);
rmSync(scratch, { recursive: true, force: true });
const lines = [...found.entries()].sort(([a], [b]) => a.localeCompare(b)).map(([place, what]) => `${place.replace(`${S}/`, "")}\t${[...what.entries()].sort(([a], [b]) => a.localeCompare(b)).map(([w, n]) => `${w}=${n}`).join(" ")}`);
console.log(`# scan ${label}: ${files} files, ${tables} tables, ${found.size} places with a word, a digest or a length`);
console.log(lines.join("\n"));
