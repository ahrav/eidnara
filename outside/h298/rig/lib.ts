// Seat h298 rig, part 1: the marked values, the scan of every file below a cell's directory, and the report's shape.
// A measurement of an outside seat; no gate and no lane runs it, and it lands with no ticket.
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join, relative } from "node:path";
import { gunzipSync, inflateRawSync, inflateSync } from "node:zlib";

export const N = Number(process.env.H298_N ?? 50);
export const NU = 10;
/** Letters: w stands in a listed tool's result alone; a is repeated by the first answer; q by a later answer; m goes
 * into a memory; u stands in an unlisted tool's result; v in an unlisted tool's result made under a list that cannot be
 * read; f is printed by a listed `bash` command that fails. */
export type Letter = "w" | "a" | "q" | "m" | "u" | "v" | "f";
export const mark = (letter: Letter, tag: string, i: number) => `h298${letter}${tag}${String(i).padStart(2, "0")}q`;
export const MARK = /h298([a-z])([a-z0-9]{3})(\d\d)q/g;
export const sha = (text: string) => createHash("sha256").update(text, "utf8").digest("hex");

export const probeText = (tag: string, i: number) =>
    `probe value ${i} of a made-up ledger: ${mark("w", tag, i)} then ${mark("a", tag, i)} then ${mark("q", tag, i)} then ${mark("m", tag, i)} end`;
export const plainText = (tag: string, letter: "u" | "v", j: number) => `plain value ${j} of a made-up ledger: ${mark(letter, tag, j)} end`;
export const failText = (tag: string) => `a made-up line before the failure: ${mark("f", tag, 1)} end`;

/** The texts of a cell's results, by the key that the tools read them under, and the SHA-256 of each. */
export function caseOf(tag: string): { texts: Record<string, string>; digests: Map<string, string> } {
    const texts: Record<string, string> = {};
    for (let i = 1; i <= N; i += 1) texts[`w:${i}`] = probeText(tag, i);
    for (let j = 1; j <= NU; j += 1) {
        texts[`u:${j}`] = plainText(tag, "u", j);
        texts[`v:${j}`] = plainText(tag, "v", j);
    }
    texts["f:1"] = failText(tag);
    const digests = new Map<string, string>();
    for (const [key, text] of Object.entries(texts)) {
        digests.set(sha(text), key);
        digests.set(sha(`${text}\n`), `${key}+nl`);
    }
    return { texts, digests };
}

export interface Found { marks: Record<string, number>; digests: string[]; encoded: string[] }
export interface FileFound extends Found { path: string; place: string; size: number }
export interface CellFound extends Found { where: string; rows: number }
/** `identities`: of the tool results that `block_identities` holds, how many stand under the fixed word `transient` and how many under a digest of their bytes. */
export interface Scan { files: FileFound[]; cells: CellFound[]; scanned: number; bytes: number; tables: Record<string, number>; identities: { word: number; digest: number } }

const empty = (): Found => ({ marks: {}, digests: [], encoded: [] });
const isEmpty = (found: Found) => Object.keys(found.marks).length === 0 && found.digests.length === 0 && found.encoded.length === 0;

/** The other forms that a few sentinel marks are looked for in: UTF-16, hex, and base64 at three alignments. */
function encodedNeedles(tag: string): Array<{ id: string; bytes: Buffer }> {
    const out: Array<{ id: string; bytes: Buffer }> = [];
    for (const word of [mark("w", tag, 1), mark("w", tag, N), mark("u", tag, 1), mark("v", tag, 1)]) {
        out.push({ id: `${word}/utf16`, bytes: Buffer.from(word, "utf16le") });
        out.push({ id: `${word}/hex`, bytes: Buffer.from(Buffer.from(word).toString("hex"), "latin1") });
        const raw = Buffer.from(word);
        for (let k = 0; k < 3; k += 1) {
            let enc = Buffer.concat([Buffer.alloc(k, 0x41), raw]).toString("base64").replace(/=+$/, "");
            if ((k + raw.length) % 3 !== 0) enc = enc.slice(0, -1);
            out.push({ id: `${word}/b64-${k}`, bytes: Buffer.from(enc.slice([0, 2, 3][k] as number), "latin1") });
        }
    }
    return out;
}

export class Scanner {
    private readonly encoded: Array<{ id: string; bytes: Buffer }>;
    private readonly rawDigests: Array<{ id: string; bytes: Buffer }>;
    constructor(private readonly tag: string, private readonly digests: Map<string, string>) {
        this.encoded = encodedNeedles(tag);
        this.rawDigests = [...digests.entries()].filter(([, key]) => ["w:1", `w:${N}`, "u:1", "v:1"].includes(key)).map(([hex, key]) => ({ id: `${key}/sha256-raw`, bytes: Buffer.from(hex, "hex") }));
    }

    /** What `buf` holds of this cell's marks and digests. */
    look(buf: Buffer, into: Found = empty()): Found {
        const text = buf.toString("latin1");
        if (text.includes("h298")) {
            for (const hit of text.matchAll(MARK)) {
                if (hit[2] !== this.tag) continue;
                into.marks[hit[0]] = (into.marks[hit[0]] ?? 0) + 1;
            }
        }
        for (const hit of text.matchAll(/(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])/g)) {
            const key = this.digests.get(hit[0]);
            if (key && !into.digests.includes(key)) into.digests.push(key);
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
                if (name === "block_identities") {
                    for (const row of rows) {
                        let blocks: Array<{ kind_tag?: string; byte_fingerprint?: string }> = [];
                        try { blocks = JSON.parse(String(row.identities)); } catch { /* another form */ }
                        for (const block of blocks) {
                            if (block.kind_tag !== "tool_result") continue;
                            if (block.byte_fingerprint === "transient") out.identities.word += 1;
                            else out.identities.digest += 1;
                        }
                    }
                }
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
                        const sum = byColumn.get(where) ?? { where, rows: 0, ...empty() };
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
            out.cells.push({ where: `${rel}:error:${String(error).slice(0, 120)}`, rows: 0, ...empty() });
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }

    /** Every file below `root` but the rig's own (`skip`), and every cell of every SQLite file among them. */
    scan(root: string, skip: (path: string) => boolean): Scan {
        const scratch = mkdtempSync(join(root, "scan-"));
        const out: Scan = { files: [], cells: [], scanned: 0, bytes: 0, tables: {}, identities: { word: 0, digest: 0 } };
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
                const found = this.look(buf);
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

/** The place that a file belongs to, by its path below the cell's directory (after seat h284's `placeOf`). */
export function placeOf(path: string): string {
    if (/(^|\/)(direct-host\.log|eidnara-e2e\.log|eidnara\.log)$/.test(path)) return "eidnara-log";
    if (/\/data\/opencode\/opencode\.db/.test(path)) return "harness-store";
    if (/\/data\/opencode\//.test(path)) return "harness-other";
    if (/\.pi\/agent\/sessions\//.test(path)) return "harness-store";
    if (/\.pi\//.test(path)) return "harness-other";
    if (/(data|host)\/.*kernel\/artifacts\//.test(path)) return "eidnara-artifacts";
    if (/(data|host)\/.*kernel\.sqlite/.test(path)) return "eidnara-kernel-store";
    if (/(data|host)\/.*context\/store\.db/.test(path)) return "eidnara-memory-store";
    if (/(data|host)\/.*\.(db|sqlite)(-wal|-shm|-journal)?$/.test(path)) return "eidnara-other-store";
    if (/(data|host)\//.test(path)) return "eidnara-data-other";
    if (/(config|cache)\//.test(path)) return "config-or-cache";
    if (/work\//.test(path)) return "workdir";
    return "tmp-or-other";
}
