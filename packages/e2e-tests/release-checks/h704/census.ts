#!/usr/bin/env bun
/**
 * h704 census, the physical count: every entry below the given roots with its size, times and SHA-256, every SQLite
 * store table by table and row by row, and each planted mark in each form, by file and by table and column.
 *
 *   bun census.ts snap <label> <outDir> <marks.json> <root> [<root> ...]
 *
 * It writes <outDir>/<label>.json and copies into <outDir>/<label>.files/ each SQLite store (with its -wal and -shm),
 * each file that holds a mark, and each other file of at most 1 MiB that does not lie below a node_modules directory.
 * It changes nothing below the roots. A store is read from its copy.
 */
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import {
    closeSync,
    copyFileSync,
    existsSync,
    lstatSync,
    mkdirSync,
    openSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    readSync,
    type Stats,
    writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { inflateRawSync } from "node:zlib";

interface Mark {
    readonly id: string;
    readonly value: string;
    /** Whole texts that hold the mark, whose digests are searched for as well. */
    readonly texts?: readonly string[];
}
interface Needle {
    readonly id: string;
    readonly form: string;
    readonly bytes: Buffer;
}

function needlesOf(marks: readonly Mark[]): Needle[] {
    const needles: Needle[] = [];
    for (const { id, value, texts } of marks) {
        const plain = Buffer.from(value);
        needles.push({ id, form: "plain", bytes: plain });
        needles.push({ id, form: "utf16le", bytes: Buffer.from(value, "utf16le") });
        needles.push({ id, form: "hex", bytes: Buffer.from(plain.toString("hex")) });
        for (const ahead of [0, 1, 2]) {
            const text = Buffer.concat([Buffer.alloc(ahead), plain]);
            const from = Math.ceil((ahead * 4) / 3) + (ahead === 0 ? 0 : 1);
            const to = Math.floor((text.length * 4) / 3) - 1;
            const inner = text.toString("base64").slice(from, to);
            if (inner.length >= 12)
                needles.push({ id, form: `base64+${ahead}`, bytes: Buffer.from(inner) });
        }
        for (const text of [value, ...(texts ?? [])]) {
            const digest = createHash("sha256").update(text).digest();
            const name = text === value ? "sha256(mark)" : `sha256(text ${text.length}b)`;
            needles.push({ id, form: `${name} hex`, bytes: Buffer.from(digest.toString("hex")) });
            needles.push({ id, form: `${name} raw`, bytes: digest });
        }
    }
    return needles;
}

function count(held: Buffer, needle: Buffer): number {
    let found = 0;
    for (let at = held.indexOf(needle); at >= 0; at = held.indexOf(needle, at + 1)) found += 1;
    return found;
}

const SQLITE_HEADER = Buffer.from("SQLite format 3\0");
const BIG = 64 * 1024 * 1024;
const SMALL = 1024 * 1024;

interface Entry {
    p: string;
    t: string;
    size: number;
    mode: string;
    mtimeMs: number;
    ctimeMs: number;
    nlink: number;
    ino: number;
    sha256?: string;
    link?: string;
    sqlite?: { tables: Record<string, number>; error?: string };
    hits?: Record<string, number>;
}
interface CellHit {
    file: string;
    table: string;
    column: string;
    needle: string;
    rows: number;
    inflated: number;
}

function typeOf(stat: Stats): string {
    if (stat.isFile()) return "f";
    if (stat.isDirectory()) return "d";
    if (stat.isSymbolicLink()) return "l";
    if (stat.isSocket()) return "s";
    if (stat.isFIFO()) return "p";
    return "o";
}

/** The SHA-256 of a file of any size and the count of each needle in it, read in pieces that overlap by the longest needle. */
function readBig(
    path: string,
    needles: readonly Needle[],
): { sha256: string; hits: Record<string, number> } {
    const hash = createHash("sha256");
    const hits: Record<string, number> = {};
    const overlap = Math.max(...needles.map(({ bytes }) => bytes.length), 1) - 1;
    const fd = openSync(path, "r");
    try {
        const piece = Buffer.alloc(16 * 1024 * 1024);
        let tail = Buffer.alloc(0);
        for (;;) {
            const read = readSync(fd, piece, 0, piece.length, null);
            if (read <= 0) break;
            const now = piece.subarray(0, read);
            hash.update(now);
            const held = Buffer.concat([tail, now]);
            for (const { id, form, bytes } of needles) {
                // A hit that lies whole in the tail was counted with the piece before.
                let found = 0;
                for (let at = held.indexOf(bytes); at >= 0; at = held.indexOf(bytes, at + 1))
                    if (at + bytes.length > tail.length) found += 1;
                if (found > 0) hits[`${id}|${form}`] = (hits[`${id}|${form}`] ?? 0) + found;
            }
            tail = Buffer.from(held.subarray(Math.max(0, held.length - overlap)));
        }
    } finally {
        closeSync(fd);
    }
    return { sha256: hash.digest("hex"), hits };
}

function walk(root: string, out: string[]): void {
    let names: string[];
    try {
        names = readdirSync(root);
    } catch {
        return;
    }
    for (const name of names.sort()) {
        const path = join(root, name);
        out.push(path);
        let stat: Stats;
        try {
            stat = lstatSync(path);
        } catch {
            continue;
        }
        if (stat.isDirectory()) walk(path, out);
    }
}

function scanStore(
    copy: string,
    file: string,
    needles: readonly Needle[],
    cells: CellHit[],
): Entry["sqlite"] {
    const tables: Record<string, number> = {};
    let db: Database | undefined;
    try {
        db = new Database(copy, { readonly: true });
        const names = db
            .query<{ name: string }, []>(
                "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name",
            )
            .all()
            .map(({ name }) => name);
        for (const table of names) {
            const quoted = `"${table.replaceAll('"', '""')}"`;
            let rows: Record<string, unknown>[];
            try {
                rows = db.query<Record<string, unknown>, []>(`SELECT * FROM ${quoted}`).all();
            } catch (_error) {
                tables[table] = -1;
                continue;
            }
            tables[table] = rows.length;
            const found = new Map<string, { rows: number; inflated: number }>();
            for (const row of rows) {
                for (const [column, value] of Object.entries(row)) {
                    let held: Buffer | undefined;
                    if (typeof value === "string") held = Buffer.from(value);
                    else if (value instanceof Uint8Array) held = Buffer.from(value);
                    if (!held || held.length === 0) continue;
                    let inflated: Buffer | undefined;
                    if (value instanceof Uint8Array) {
                        try {
                            inflated = inflateRawSync(held, { maxOutputLength: 8 * 1024 * 1024 });
                        } catch {
                            inflated = undefined;
                        }
                    }
                    for (const { id, form, bytes } of needles) {
                        const plain = held.includes(bytes);
                        const deep = inflated?.includes(bytes) ?? false;
                        if (!plain && !deep) continue;
                        const key = `${column}\u0000${id}|${form}`;
                        const at = found.get(key) ?? { rows: 0, inflated: 0 };
                        if (plain) at.rows += 1;
                        if (deep) at.inflated += 1;
                        found.set(key, at);
                    }
                }
            }
            for (const [key, { rows: n, inflated }] of found) {
                const [column, needle] = key.split("\u0000") as [string, string];
                cells.push({ file, table, column, needle, rows: n, inflated });
            }
        }
        return { tables };
    } catch (error) {
        return { tables, error: String(error).slice(0, 300) };
    } finally {
        db?.close();
    }
}

function main(): void {
    const [command, label, outDir, marksFile, ...roots] = process.argv.slice(2);
    if (command !== "snap" || !label || !outDir || !marksFile || roots.length === 0) {
        console.error(
            "usage: bun census.ts snap <label> <outDir> <marks.json> <root> [<root> ...]",
        );
        process.exit(2);
    }
    const marks = JSON.parse(readFileSync(marksFile, "utf8")) as Mark[];
    const needles = needlesOf(marks);
    const filesDir = join(outDir, `${label}.files`);
    mkdirSync(filesDir, { recursive: true });
    const paths: string[] = [];
    for (const root of roots) {
        if (!existsSync(root)) continue;
        paths.push(root);
        walk(root, paths);
    }
    const entries: Entry[] = [];
    const cells: CellHit[] = [];
    const keep = (path: string): string => {
        const to = join(filesDir, path.replaceAll("/", "%"));
        try {
            copyFileSync(path, to);
        } catch {
            // It went away meanwhile.
        }
        return to;
    };
    for (const path of paths) {
        let stat: Stats;
        try {
            stat = lstatSync(path);
        } catch {
            continue;
        }
        const entry: Entry = {
            p: path,
            t: typeOf(stat),
            size: stat.size,
            mode: (stat.mode & 0o7777).toString(8),
            mtimeMs: Math.round(stat.mtimeMs),
            ctimeMs: Math.round(stat.ctimeMs),
            nlink: stat.nlink,
            ino: stat.ino,
        };
        if (entry.t === "l") {
            try {
                entry.link = readlinkSync(path);
            } catch {
                // Gone.
            }
        }
        if (entry.t === "f") {
            try {
                let hits: Record<string, number> = {};
                let isStore = false;
                if (stat.size > BIG) {
                    const read = readBig(path, needles);
                    entry.sha256 = read.sha256;
                    hits = read.hits;
                } else {
                    const held = readFileSync(path);
                    entry.sha256 = createHash("sha256").update(held).digest("hex");
                    for (const { id, form, bytes } of needles) {
                        const found = count(held, bytes);
                        if (found > 0) hits[`${id}|${form}`] = found;
                    }
                    isStore = held.subarray(0, 16).equals(SQLITE_HEADER);
                }
                if (Object.keys(hits).length > 0) entry.hits = hits;
                const isBeside = /-(wal|shm|journal)$/.test(path);
                // A file that is named for a key, a login or credentials is counted and searched, and no copy of it is kept.
                const isKeyed =
                    /(connection\.json|auth\.json|\.key|\.pem|\.crt|\.npmrc|\.netrc|credential|secret|token)[^/]*$/i.test(
                        path,
                    );
                if (isStore) {
                    const copy = keep(path);
                    for (const end of ["-wal", "-shm"])
                        if (existsSync(path + end)) {
                            try {
                                copyFileSync(path + end, copy + end);
                            } catch {
                                // Gone.
                            }
                        }
                    entry.sqlite = scanStore(copy, path, needles, cells);
                } else if (
                    !isBeside &&
                    !isKeyed &&
                    (entry.hits !== undefined ||
                        (stat.size <= SMALL && !path.includes("/node_modules/")))
                ) {
                    keep(path);
                }
            } catch (error) {
                entry.sha256 = `unread: ${String(error).slice(0, 120)}`;
            }
        }
        entries.push(entry);
    }
    const written = {
        label,
        at: new Date().toISOString(),
        roots,
        needles: needles.map(({ id, form, bytes }) => ({ id, form, bytes: bytes.length })),
        entries,
        cells,
    };
    mkdirSync(dirname(join(outDir, `${label}.json`)), { recursive: true });
    writeFileSync(join(outDir, `${label}.json`), JSON.stringify(written));
    const withHits = entries.filter(({ hits }) => hits !== undefined).length;
    console.log(
        `census ${label}: ${entries.length} entries, ${entries.filter(({ t }) => t === "f").length} files, ` +
            `${entries.filter(({ sqlite }) => sqlite !== undefined).length} stores, ${withHits} files with a mark, ${cells.length} cell places`,
    );
}

main();
