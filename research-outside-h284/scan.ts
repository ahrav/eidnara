// h284 rig, part 2: the search of every file below a run's directories, and of a model request.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join, relative } from "node:path";
import { inflateRawSync, inflateSync, gunzipSync } from "node:zlib";
import { type Hit, hitsIn, type Needle } from "./lib";

export interface FileHits { path: string; size: number; hits: Hit[]; inflated?: Hit[] }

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

const SQLITE = /\.(db|sqlite|sqlite3)$/;

/** The blobs of every table of a copy of `path`, inflated where they inflate, searched for the needles. */
function inflatedHits(path: string, needles: Needle[], scratch: string): Hit[] {
    const dir = mkdtempSync(join(scratch, "db-"));
    const copy = join(dir, "copy.db");
    const merged = new Map<string, Hit>();
    try {
        copyFileSync(path, copy);
        for (const side of ["-wal", "-shm"]) if (existsSync(path + side)) copyFileSync(path + side, copy + side);
        const db = new Database(copy);
        const tables = db.query("SELECT name FROM sqlite_master WHERE type='table'").all() as Array<{ name: string }>;
        for (const { name } of tables) {
            let rows: Array<Record<string, unknown>>;
            try { rows = db.query(`SELECT * FROM "${name}"`).all() as Array<Record<string, unknown>>; } catch { continue; }
            for (const row of rows) {
                for (const [column, value] of Object.entries(row)) {
                    if (!(value instanceof Uint8Array) || value.length < 8) continue;
                    for (const inflate of [inflateRawSync, inflateSync, gunzipSync]) {
                        let plain: Buffer;
                        try { plain = inflate(value); } catch { continue; }
                        for (const hit of hitsIn(plain, needles)) {
                            const key = `${name}.${column}:${hit.id}:${hit.form}`;
                            const seen = merged.get(key);
                            if (seen) seen.count += hit.count;
                            else merged.set(key, { ...hit, id: `${hit.id}@${name}.${column}` });
                        }
                        break;
                    }
                }
            }
        }
        db.close();
    } catch (error) {
        merged.set("error", { id: "error", form: String(error).slice(0, 120), count: 0, shapes: {}, sample: "" });
    } finally {
        rmSync(dir, { recursive: true, force: true });
    }
    return [...merged.values()];
}

/** Every file below `roots` that holds a needle, by its path relative to `base`. `skip` names paths that are the rig's own. */
export function scanFiles(base: string, roots: string[], needles: Needle[], scratch: string, skip: (path: string) => boolean): { files: FileHits[]; scanned: number; bytes: number } {
    const paths: string[] = [];
    for (const root of roots) walk(root, paths);
    const files: FileHits[] = [];
    let bytes = 0;
    let scanned = 0;
    for (const path of paths) {
        if (skip(path)) continue;
        let buf: Buffer;
        try { buf = readFileSync(path); } catch { continue; }
        scanned += 1;
        bytes += buf.length;
        const hits = hitsIn(buf, needles);
        const inflated = SQLITE.test(path) ? inflatedHits(path, needles, scratch) : [];
        if (hits.length > 0 || inflated.length > 0) {
            files.push({ path: relative(base, path), size: buf.length, hits, ...(inflated.length > 0 ? { inflated } : {}) });
        }
    }
    return { files, scanned, bytes };
}

/** A decimal number as a file holds it between two bytes that are no digits. */
export function numberHits(base: string, roots: string[], numbers: number[], skip: (path: string) => boolean): Array<{ path: string; number: number; count: number; sample: string }> {
    const paths: string[] = [];
    for (const root of roots) walk(root, paths);
    const out: Array<{ path: string; number: number; count: number; sample: string }> = [];
    for (const path of paths) {
        if (skip(path)) continue;
        let text: string;
        try { text = readFileSync(path).toString("latin1"); } catch { continue; }
        for (const number of numbers) {
            const pattern = new RegExp(`(?<![0-9])${number}(?![0-9])`, "g");
            const found = [...text.matchAll(pattern)];
            if (found.length === 0) continue;
            const at = found[0]?.index ?? 0;
            out.push({ path: relative(base, path), number, count: found.length, sample: text.slice(Math.max(0, at - 60), at + 40).replace(/[^\x20-\x7e]/g, ".") });
        }
    }
    return out;
}
