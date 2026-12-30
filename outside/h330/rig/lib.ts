// Seat h330 rig, part 1: the made-up words and the search of every byte below a cell's directory.
// A measurement of an outside seat; no gate and no lane runs it, and it lands with no ticket.
// After the rig of seat h322 (outside/h322/rig/lib.ts on eid-outside/eid-1/outside-h322-system).
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join, relative } from "node:path";
import { gunzipSync, inflateRawSync, inflateSync } from "node:zlib";

/** One word of a cell: `h330`, the door (two letters), the cell's tag (six of [a-z0-9]), a number, `q`. */
export const mark = (door: string, tag: string, n = 1) => `h330${door}${tag}${String(n).padStart(2, "0")}q`;
export const MARK = /h330([a-z]{2})([a-z0-9]{6})(\d\d)q/g;
export const sha = (text: string) => createHash("sha256").update(text, "utf8").digest("hex");

export interface Found { marks: Record<string, number>; digests: string[]; encoded: string[] }
export interface FileFound extends Found { path: string; place: string; size: number }
export interface CellFound extends Found { where: string; place: string; rows: number }
export interface Scan { at: string; atMs: number; files: FileFound[]; cells: CellFound[]; scanned: number; bytes: number; tables: Record<string, number>; /** Every file that was read: its path below the cell and its size. */ listing: Array<[string, number]> }

const empty = (): Found => ({ marks: {}, digests: [], encoded: [] });
const isEmpty = (found: Found) => Object.keys(found.marks).length === 0 && found.digests.length === 0 && found.encoded.length === 0;

/** The place that a file belongs to, by its path below the cell's directory. */
export function placeOf(path: string): string {
    if (/(^|\/)records\//.test(path)) return "rig-record";
    if (/(^|\/)home\/\.(npm|bun|cache|rustup|config)\//.test(path)) return "config-or-cache";
    if (/direct-host(\.\d+)?\.log$/.test(path) || /(^|\/)host-logs\//.test(path)) return "daemon-log";
    if (/(^|\/)eidnara\.log(\.1)?$/.test(path) || /eidnara-e2e\.log$/.test(path)) return "plugin-log";
    if (/\.pi\/agent\/sessions\//.test(path) || /\/opencode\/opencode\.db(-wal|-shm)?$/.test(path)) return "harness-store";
    if (/\.pi\//.test(path)) return "harness-other";
    if (/kernel\/artifacts\//.test(path)) return "eidnara-artifacts";
    if (/kernel\.sqlite(-wal|-shm|-journal)?$/.test(path)) return "eidnara-kernel-store";
    if (/context\/store\.db(-wal|-shm|-journal)?$/.test(path)) return "eidnara-memory-store";
    if (/(^|\/)host\/.*\.(db|sqlite)(-wal|-shm|-journal)?$/.test(path)) return "eidnara-other-store";
    if (/(^|\/)host\/fixture-config\//.test(path)) return "user-config";
    if (/(^|\/)host\//.test(path)) return "eidnara-data-other";
    if (/(^|\/)work\/\.eidnara\//.test(path)) return "project-eidnara-dir";
    if (/(^|\/)work\//.test(path)) return "workdir";
    if (/(^|\/)eidnara-\d+\//.test(path) || /(^|\/)eidnara-capture-/.test(path)) return "eidnara-temp";
    return "tmp-or-other";
}

export class Scanner {
    private readonly encoded: Array<{ id: string; bytes: Buffer }> = [];
    private readonly digests = new Map<string, string>();
    private readonly rawDigests: Array<{ id: string; bytes: Buffer }> = [];
    constructor(private readonly tag: string) {}

    /** Notes one text that the rig hands in: its SHA-256 (hex and raw), also with a newline behind it, and the other forms of `word`. */
    note(id: string, text: string, word: string): void {
        for (const [suffix, body] of [["", text], ["+nl", `${text}\n`]] as const) {
            const hex = sha(body);
            this.digests.set(hex, `${id}${suffix}`);
            this.rawDigests.push({ id: `${id}${suffix}/sha256-raw`, bytes: Buffer.from(hex, "hex") });
        }
        this.encoded.push({ id: `${word}/utf16`, bytes: Buffer.from(word, "utf16le") });
        this.encoded.push({ id: `${word}/hex`, bytes: Buffer.from(Buffer.from(word).toString("hex"), "latin1") });
        const raw = Buffer.from(word);
        for (let k = 0; k < 3; k += 1) {
            let enc = Buffer.concat([Buffer.alloc(k, 0x41), raw]).toString("base64").replace(/=+$/, "");
            if ((k + raw.length) % 3 !== 0) enc = enc.slice(0, -1);
            this.encoded.push({ id: `${word}/b64-${k}`, bytes: Buffer.from(enc.slice([0, 2, 3][k] as number), "latin1") });
        }
    }

    /** What `buf` holds of this cell's words, digests and other forms. */
    look(buf: Buffer, into: Found = empty()): Found {
        const text = buf.toString("latin1");
        if (text.includes("h330")) {
            for (const hit of text.matchAll(MARK)) {
                if (hit[2] !== this.tag) continue;
                into.marks[hit[0]] = (into.marks[hit[0]] ?? 0) + 1;
            }
        }
        if (this.digests.size > 0) {
            for (const hit of text.matchAll(/(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])/g)) {
                const key = this.digests.get(hit[0]);
                if (key && !into.digests.includes(key)) into.digests.push(key);
            }
        }
        for (const needle of [...this.encoded, ...this.rawDigests]) {
            if (buf.indexOf(needle.bytes) >= 0 && !into.encoded.includes(needle.id)) into.encoded.push(needle.id);
        }
        return into;
    }

    /** Every cell of every table of a copy of the SQLite file at `path`, inflated where it inflates. */
    private database(path: string, rel: string, scratch: string, out: Scan): void {
        const dir = mkdtempSync(join(scratch, "db-"));
        const copy = join(dir, "copy.db");
        try {
            copyFileSync(path, copy);
            for (const side of ["-wal", "-shm"]) if (existsSync(path + side)) copyFileSync(path + side, copy + side);
            const db = new Database(copy);
            const tables = db.query("SELECT name FROM sqlite_master WHERE type='table'").all() as Array<{ name: string }>;
            for (const { name } of tables) {
                let rows: Array<Record<string, unknown>>;
                try { rows = db.query(`SELECT * FROM "${name}"`).all() as Array<Record<string, unknown>>; } catch { continue; }
                out.tables[`${rel}:${name}`] = rows.length;
                const byColumn = new Map<string, CellFound>();
                for (const row of rows) {
                    for (const [column, value] of Object.entries(row)) {
                        const bufs: Buffer[] = [];
                        if (typeof value === "string") bufs.push(Buffer.from(value, "utf8"));
                        else if (value instanceof Uint8Array) {
                            bufs.push(Buffer.from(value));
                            for (const inflate of [inflateRawSync, inflateSync, gunzipSync]) {
                                try { bufs.push(inflate(value)); break; } catch { /* not this form */ }
                            }
                        } else continue;
                        const found = empty();
                        for (const buf of bufs) this.look(buf, found);
                        if (isEmpty(found)) continue;
                        const where = `${rel}:${name}.${column}`;
                        const sum = byColumn.get(where) ?? { where, place: placeOf(rel), rows: 0, ...empty() };
                        sum.rows += 1;
                        for (const [word, count] of Object.entries(found.marks)) sum.marks[word] = (sum.marks[word] ?? 0) + count;
                        for (const key of found.digests) if (!sum.digests.includes(key)) sum.digests.push(key);
                        for (const id of found.encoded) if (!sum.encoded.includes(id)) sum.encoded.push(id);
                        byColumn.set(where, sum);
                    }
                }
                out.cells.push(...byColumn.values());
            }
            db.close();
        } catch (error) {
            out.cells.push({ where: `${rel}:error:${String(error).slice(0, 120)}`, place: placeOf(rel), rows: 0, ...empty() });
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }

    /** Every file below `root` but the rig's own (`skip`): its raw bytes (so a write-ahead log and a freed page are read as they stand), its inflated bytes where it inflates, and every cell of every SQLite file. */
    scan(at: string, atMs: number, root: string, skip: (path: string) => boolean): Scan {
        const scratch = mkdtempSync(join(root, "scan-"));
        const out: Scan = { at, atMs, files: [], cells: [], scanned: 0, bytes: 0, tables: {}, listing: [] };
        const paths: string[] = [];
        walk(root, paths);
        try {
            for (const path of paths) {
                if (skip(path) || path.startsWith(scratch)) continue;
                let buf: Buffer;
                try { buf = readFileSync(path); } catch { continue; }
                out.scanned += 1;
                out.bytes += buf.length;
                const rel = relative(root, path);
                if (!/(^|\/)(node_modules|\.bun|\.npm|\.cache)\//.test(rel)) out.listing.push([rel, buf.length]);
                const found = this.look(buf);
                for (const inflate of [gunzipSync, inflateSync]) {
                    try { this.look(inflate(buf), found); break; } catch { /* not this form */ }
                }
                if (!isEmpty(found)) out.files.push({ path: rel, place: placeOf(rel), size: buf.length, ...found });
                if (/\.(db|sqlite|sqlite3)$/.test(path)) this.database(path, rel, scratch, out);
            }
        } finally {
            rmSync(scratch, { recursive: true, force: true });
        }
        return out;
    }
}

function walk(dir: string, out: string[]): void {
    let entries: string[];
    try { entries = readdirSync(dir); } catch { return; }
    for (const name of entries) {
        const path = join(dir, name);
        let stat: ReturnType<typeof lstatSync>;
        try { stat = lstatSync(path); } catch { continue; }
        if (stat.isSymbolicLink()) continue;
        if (stat.isDirectory()) walk(path, out);
        else if (stat.isFile()) out.push(path);
    }
}

/** The door codes of this cell's words that `text` holds, each with the count of its distinct words. */
export function doorsOf(text: string, tag: string): Record<string, number> {
    const words = new Set([...text.matchAll(MARK)].filter((hit) => hit[2] === tag).map((hit) => hit[0]));
    const doors: Record<string, number> = {};
    for (const word of words) doors[word.slice(4, 6)] = (doors[word.slice(4, 6)] ?? 0) + 1;
    return doors;
}
