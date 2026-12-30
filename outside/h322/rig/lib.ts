// Seat h322 rig, part 1: the marked values in three forms, and the search of every byte below a cell's directory.
// A measurement of an outside seat; no gate and no lane runs it, and it lands with no ticket.
// After the rig of seat h298 (outside/h298/rig/lib.ts on eid-outside/eid-1/outside-h298-fields).
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join, relative } from "node:path";
import { gunzipSync, inflateRawSync, inflateSync } from "node:zlib";

export const N = Number(process.env.H322_N ?? 10);
export const NU = 3;
/** Families: l a listed tool's result; u an unlisted tool's result (the control of the search); b printed by a listed
 * `bash` command that fails; x planted by the rig itself where a fault would put it (a log line, a row made and deleted).
 * Forms: p one long word; s and t the two halves of a word split over a line break; j a JSON value; e a JSON string
 * beside escapes; d Pi's `details`; a repeated by the turn's answer; q quoted by a later answer; m quoted by an
 * explicit memory write; k quoted by a search. */
export type Family = "l" | "u" | "b" | "x";
export const mark = (family: Family, form: string, tag: string, i: number) => `h322${family}${form}${tag}${String(i).padStart(2, "0")}q`;
export const MARK = /h322([lubx])([a-z])([a-z0-9]{6})(\d\d)q/g;
export const sha = (text: string) => createHash("sha256").update(text, "utf8").digest("hex");

/** The text of one result: a plain word, a word split over a line break, a JSON line, and the words that later acts repeat. */
export const resultText = (family: Family, tag: string, i: number) =>
    [
        `value ${i} of a made-up ledger: ${mark(family, "p", tag, i)} then ${mark(family, "a", tag, i)} then ${mark(family, "q", tag, i)} then ${mark(family, "m", tag, i)} then ${mark(family, "k", tag, i)} and split ${mark(family, "s", tag, i)}`,
        `${mark(family, "t", tag, i)} here`,
        JSON.stringify({ ledger: { entry: mark(family, "j", tag, i), n: i }, note: `a "quoted" line\nbreak ${mark(family, "e", tag, i)}` }),
        "end",
    ].join("\n");

/** The texts of a cell's results, by the key that the tools read them under, and the SHA-256 of each. */
export function caseOf(tag: string): { texts: Record<string, string>; digests: Map<string, string> } {
    const texts: Record<string, string> = {};
    for (let i = 1; i <= N; i += 1) texts[`l:${i}`] = resultText("l", tag, i);
    for (let j = 1; j <= NU; j += 1) texts[`u:${j}`] = resultText("u", tag, j);
    texts["b:1"] = resultText("b", tag, 1);
    const digests = new Map<string, string>();
    for (const [key, text] of Object.entries(texts)) {
        digests.set(sha(text), key);
        digests.set(sha(`${text}\n`), `${key}+nl`);
    }
    return { texts, digests };
}

export interface Found { marks: Record<string, number>; digests: string[]; encoded: string[] }
export interface FileFound extends Found { path: string; place: string; size: number }
export interface CellFound extends Found { where: string; place: string; rows: number }
export interface Scan { at: string; files: FileFound[]; cells: CellFound[]; scanned: number; bytes: number; tables: Record<string, number>; identities: { word: number; digest: number }; /** Every file that the daemon or a plugin could have left: its path with the run's own names taken out, and its size. */ listing: Array<[string, number]> }

const empty = (): Found => ({ marks: {}, digests: [], encoded: [] });
const isEmpty = (found: Found) => Object.keys(found.marks).length === 0 && found.digests.length === 0 && found.encoded.length === 0;

/** The other forms that a few sentinel words are looked for in: UTF-16, hex, base64 at three alignments, and the two
 * halves of the split word with each separator a writer could leave between them. */
function encodedNeedles(tag: string): Array<{ id: string; bytes: Buffer }> {
    const out: Array<{ id: string; bytes: Buffer }> = [];
    for (const word of [mark("l", "p", tag, 1), mark("l", "p", tag, N), mark("l", "j", tag, 1), mark("u", "p", tag, 1), mark("b", "p", tag, 1)]) {
        out.push({ id: `${word}/utf16`, bytes: Buffer.from(word, "utf16le") });
        out.push({ id: `${word}/hex`, bytes: Buffer.from(Buffer.from(word).toString("hex"), "latin1") });
        const raw = Buffer.from(word);
        for (let k = 0; k < 3; k += 1) {
            let enc = Buffer.concat([Buffer.alloc(k, 0x41), raw]).toString("base64").replace(/=+$/, "");
            if ((k + raw.length) % 3 !== 0) enc = enc.slice(0, -1);
            out.push({ id: `${word}/b64-${k}`, bytes: Buffer.from(enc.slice([0, 2, 3][k] as number), "latin1") });
        }
    }
    for (const family of ["l", "u"] as const) {
        const [first, second] = [mark(family, "s", tag, 1), mark(family, "t", tag, 1)];
        for (const [name, between] of [["newline", "\n"], ["escaped", "\\n"], ["escaped-twice", "\\\\n"], ["space", " "], ["joined", ""]] as const) {
            out.push({ id: `${family}-split/${name}`, bytes: Buffer.from(`${first}${between}${second}`, "latin1") });
        }
    }
    return out;
}

/** The place that a file belongs to, by its path below the cell's directory. */
export function placeOf(path: string): string {
    if (/(^|\/)home\/\.(npm|bun|cache|rustup|config)\//.test(path)) return "config-or-cache";
    if (/(^|\/)host-logs\//.test(path) || /direct-host\.log$/.test(path)) return "daemon-log";
    if (/(^|\/)eidnara\.log(\.1)?$/.test(path) || /eidnara-e2e\.log$/.test(path)) return "plugin-log";
    if (/\/opencode\/opencode\.db(-wal|-shm)?$/.test(path)) return "harness-store";
    if (/\/opencode\/(tool-output|storage|snapshot|log)\//.test(path)) return "harness-other";
    if (/\/data\/opencode\//.test(path)) return "harness-other";
    if (/\.pi\/agent\/sessions\//.test(path)) return "harness-store";
    if (/\.pi\//.test(path)) return "harness-other";
    if (/kernel\/artifacts\//.test(path)) return "eidnara-artifacts";
    if (/kernel\.sqlite(-wal|-shm|-journal)?$/.test(path)) return "eidnara-kernel-store";
    if (/context\/store\.db(-wal|-shm|-journal)?$/.test(path)) return "eidnara-memory-store";
    if (/(^|\/)(host|data)\/.*\.(db|sqlite)(-wal|-shm|-journal)?$/.test(path)) return "eidnara-other-store";
    if (/(^|\/)host\//.test(path) || /(^|\/)opencode-e2e-[a-z0-9]+\/data\//.test(path)) return "eidnara-data-other";
    if (/(^|\/)work\/\.eidnara\//.test(path)) return "project-eidnara-dir";
    if (/(^|\/)work\//.test(path)) return "workdir";
    if (/(^|\/)(config|cache)\//.test(path)) return "config-or-cache";
    if (/(^|\/)eidnara-\d+\//.test(path) || /(^|\/)eidnara-capture-/.test(path)) return "eidnara-temp";
    if (/^opencode\//.test(path) || /(^|\/)home\/\.local\/(state|share)\/opencode\//.test(path)) return "harness-other";
    if (/(^|\/)records\//.test(path)) return "rig-record";
    return "tmp-or-other";
}

export class Scanner {
    private readonly encoded: Array<{ id: string; bytes: Buffer }>;
    private readonly rawDigests: Array<{ id: string; bytes: Buffer }>;
    constructor(private readonly tag: string, private readonly digests: Map<string, string>) {
        this.encoded = encodedNeedles(tag);
        this.rawDigests = [...digests.entries()].filter(([, key]) => ["l:1", `l:${N}`, "u:1", "b:1"].includes(key)).map(([hex, key]) => ({ id: `${key}/sha256-raw`, bytes: Buffer.from(hex, "hex") }));
    }

    /** What `buf` holds of this cell's words, digests and other forms. */
    look(buf: Buffer, into: Found = empty()): Found {
        const text = buf.toString("latin1");
        if (text.includes("h322")) {
            for (const hit of text.matchAll(MARK)) {
                if (hit[3] !== this.tag) continue;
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

    /** Every file below `root` but the rig's own (`skip`): its raw bytes, its inflated bytes where it inflates, and every cell of every SQLite file. */
    scan(at: string, root: string, skip: (path: string) => boolean): Scan {
        const scratch = mkdtempSync(join(root, "scan-"));
        const out: Scan = { at, files: [], cells: [], scanned: 0, bytes: 0, tables: {}, identities: { word: 0, digest: 0 }, listing: [] };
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
                const place = placeOf(rel);
                if (/^(eidnara|daemon-log|plugin-log|tmp-or-other|project-eidnara-dir)/.test(place) && !/kernel\/artifacts\/objects\/[0-9a-f]{2}\/[0-9a-f]{62}$/.test(rel)) out.listing.push([rel, buf.length]);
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

/** The words of `text` that are this cell's, by family and form, each word once. */
export function formsOf(text: string, tag: string): Record<string, number> {
    const words = new Set([...text.matchAll(MARK)].filter((hit) => hit[3] === tag).map((hit) => hit[0]));
    const forms: Record<string, number> = {};
    for (const word of words) forms[word.slice(4, 6)] = (forms[word.slice(4, 6)] ?? 0) + 1;
    return forms;
}
