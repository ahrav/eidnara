/**
 * Where a planted value stands below a directory: in which files and names, and in which cells of a SQLite store. The
 * rules are those of the daemon's own scan, `scan` in `crates/daemon/tests/support/data_files.rs`, and `PLACES` in
 * `retention-scan.test.ts` holds the cases of that scan's tests, so the two cannot part unseen. The further forms are
 * looked for here alone.
 */

import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { constants, inflateRawSync } from "node:zlib";

/**
 * The most bytes that a cell may inflate to: the memory store's own bound on a payload that it deflates. A cell that
 * inflates past it fails the scan, which could show no absence there.
 */
export const INFLATED_BOUND = 2 * 1024 * 1024;

const SQLITE_HEADER = Buffer.from("SQLite format 3\0");

/** What the scan does not see. A run prints it beside its places, since an absence says nothing of these. */
export const NOT_SEEN: readonly string[] = [
    "a digest of another text than those that carried the value, a truncated or keyed one, or one in capitals",
    "the value in an encoding other than the further forms",
    "the terms of a search index, and a vector",
    "a compressed form other than a cell of raw DEFLATE, and what stands ahead of the fault in a corrupt one",
    "a raw digest in a cell of text, and a cell of a column without a name",
    "in a deleted or replaced row, a deflated text or one that is split across pages",
    "a value that two names spell together",
    "a digest that a separator splits in a cell or in a file's bytes, as in `objects/<two digits>/<the rest>`",
];

/**
 * One place of the value. `at` is `name`, `bytes`, `cell <table>.<column>` or `inflated cell <table>.<column>`, and
 * `form` is `value`, `hex digest` or `raw digest`, or the name of a further form.
 */
export interface Place {
    /** The entry's path below the scanned directory. */
    readonly file: string;
    readonly at: string;
    readonly form: string;
}

/** A value, and the whole texts that it was sent in. */
export type Planted = readonly [value: string, texts: readonly string[]];

export interface Found {
    /** What the daemon's own scan finds too: the value, and the SHA-256 of it and of each text, as hex or raw. */
    readonly places: readonly Place[];
    /** The value in another encoding, and the digests of other functions or of a text in another framing. */
    readonly further: readonly Place[];
}

export const lineOf = ({ file, at, form }: Place): string => `${file}: ${at}: ${form}`;

interface Needle {
    readonly form: string;
    readonly bytes: Buffer;
    readonly isFurther: boolean;
}

/** The base64 of `bytes` as it stands inside that of a longer text, at each of the three alignments. */
function base64Within(bytes: Buffer): string[] {
    return [0, 1, 2].map((ahead) => {
        const whole = Buffer.concat([Buffer.alloc(ahead), bytes]).toString("base64");
        // The digits that the bytes ahead or behind take part in are not the value's own.
        const from = Math.ceil((ahead * 8) / 6);
        return whole.slice(from, Math.floor(((ahead + bytes.length) * 8) / 6));
    });
}

function needlesOf([value, texts]: Planted): Needle[] {
    const needles = new Map<string, Needle>();
    const add = (form: string, bytes: Buffer | string, isFurther = true): void => {
        const needle = { form, bytes: Buffer.from(bytes as Buffer), isFurther };
        const key = needle.bytes.toString("latin1");
        if (!needles.has(key)) needles.set(key, needle);
    };
    const digest = (algorithm: string, text: string) => createHash(algorithm).update(text).digest();
    const carrying = [value, ...texts];
    add("value", value, false);
    for (const text of carrying) {
        add("hex digest", digest("sha256", text).toString("hex"), false);
        add("raw digest", digest("sha256", text), false);
    }
    const bytes = Buffer.from(value);
    const escaped = JSON.stringify(value).slice(1, -1);
    add("JSON-escaped value", escaped);
    add("JSON-escaped value", JSON.stringify(escaped).slice(1, -1));
    add("UTF-16 value", Buffer.from(value, "utf16le"));
    add("hex value", bytes.toString("hex"));
    for (const digits of base64Within(bytes)) {
        add("base64 value", digits);
        add("base64 value", digits.replaceAll("+", "-").replaceAll("/", "_"));
    }
    for (const text of carrying) {
        for (const [algorithm, name] of [
            ["sha256", "SHA-256"],
            ["sha1", "SHA-1"],
            ["md5", "MD5"],
        ] as const) {
            for (const framed of [text, `${text}\n`, JSON.stringify(text)]) {
                add(`hex ${name}`, digest(algorithm, framed).toString("hex"));
                add(`raw ${name}`, digest(algorithm, framed));
            }
        }
    }
    return [...needles.values()];
}

/** The entries below a directory, a regular file with its length and the time of its last write. */
type Listing = Map<string, { readonly size: bigint; readonly written: bigint } | null>;

/** The entries below `directory`. A link that is none of `links` fails. */
function listing(directory: string, links: ReadonlySet<string>): Listing {
    const files: Listing = new Map();
    for (const name of readdirSync(directory).sort()) {
        const path = join(directory, name);
        const stat = lstatSync(path, { bigint: true });
        if (stat.isSymbolicLink() && !links.has(path)) throw new Error(`${path} is a link`);
        files.set(path, stat.isFile() ? { size: stat.size, written: stat.mtimeNs } : null);
        if (stat.isDirectory())
            for (const [entry, file] of listing(path, links)) files.set(entry, file);
    }
    return files;
}

const isSame = (left: Listing, right: Listing): boolean =>
    left.size === right.size &&
    [...left].every(([path, file]) => {
        const other = right.get(path);
        return (
            other !== undefined && other?.size === file?.size && other?.written === file?.written
        );
    });

const isStore = (bytes: Buffer): boolean =>
    bytes.subarray(0, SQLITE_HEADER.length).equals(SQLITE_HEADER);

type Contents = Map<string, Buffer | null>;
type Read = (path: string) => Buffer;

/**
 * The entries below `root`, a regular file with its bytes, as they stood at one time. A daemon or a harness may write
 * meanwhile, so the files are read again where one was gone or is not as it was listed ahead of the read: 250 ms behind
 * the first such read, a second behind the second, and the third fails.
 */
async function contents(root: string, read: Read, links: ReadonlySet<string>): Promise<Contents> {
    const pass = (): Contents | undefined => {
        const files = listing(root, links);
        const entries: Contents = new Map();
        for (const [path, file] of files) entries.set(path, file && read(path));
        // Equal bytes ahead of the log's read and behind it: no checkpoint moved a row from the log meanwhile.
        for (const [path, bytes] of entries)
            if (bytes && isStore(bytes) && !read(path).equals(bytes)) return undefined;
        return isSame(files, listing(root, links)) ? entries : undefined;
    };
    const changed: string[] = [];
    for (const waitMs of [0, 250, 1_000]) {
        await Bun.sleep(waitMs);
        try {
            const entries = pass();
            if (entries) return entries;
            changed.push(root);
        } catch (error) {
            const { code, path = root } = error as NodeJS.ErrnoException;
            if (code !== "ENOENT") throw error;
            changed.push(path);
        }
    }
    throw new Error(`the files changed under each of three passes, at ${changed.join(", ")}`);
}

/**
 * What `cell` inflates to as raw DEFLATE: what stands ahead of the end for a stream cut short, and nothing for most bytes
 * that no writer deflated.
 */
function inflated(cell: string, bytes: Uint8Array): Buffer {
    try {
        return inflateRawSync(bytes, {
            maxOutputLength: INFLATED_BOUND,
            finishFlush: constants.Z_SYNC_FLUSH,
        });
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ERR_BUFFER_TOO_LARGE")
            return Buffer.alloc(0);
        throw new Error(`the ${cell} inflates past ${INFLATED_BOUND} bytes`);
    }
}

const quoted = (name: string): string => `"${name.replaceAll('"', '""')}"`;

/**
 * Hands `search` each cell of `store`, the cells of its schema among them. A number is read as the text SQLite casts it
 * to.
 */
function eachCell(store: Database, search: (at: string, bytes: Uint8Array) => void): void {
    const named = store
        .query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table'")
        .all();
    for (const table of [...named.map(({ name }) => name), "sqlite_master"]) {
        const from = quoted(table);
        const { columnNames } = store.query(`SELECT * FROM ${from}`);
        const cells = columnNames.map((name, index) => {
            const column = quoted(name);
            return `CASE typeof(${column}) WHEN 'blob' THEN ${column} ELSE CAST(${column} AS TEXT) END AS c${index}`;
        });
        const rows = store.query<Record<string, string | Uint8Array | null>, []>(
            `SELECT ${cells.join(", ")} FROM ${from}`,
        );
        for (const row of rows.iterate()) {
            for (const [index, name] of columnNames.entries()) {
                const cell = `cell ${table}.${name}`;
                const held = row[`c${index}`];
                if (typeof held === "string") search(cell, Buffer.from(held));
                else if (held) {
                    search(cell, held);
                    search(`inflated ${cell}`, inflated(cell, held));
                }
            }
        }
    }
}

/**
 * Opens a copy of the store at `path`, with its log and its journal, and hands `search` each of its cells. The copy
 * stands beside the scanned directory: SQLite makes the log's index beside a store, and a scan writes nothing below
 * `root`. A store beside the journal of a write half done is not read, and fails.
 */
function searchStore(
    root: string,
    path: string,
    entries: Contents,
    search: (at: string, bytes: Uint8Array) => void,
): void {
    const copy = mkdtempSync(join(dirname(root), "scan-"));
    try {
        for (const part of ["", "-wal", "-journal"]) {
            const bytes = entries.get(`${path}${part}`);
            if (bytes) writeFileSync(join(copy, `store${part}`), bytes);
        }
        const store = new Database(join(copy, "store"), { readonly: true });
        try {
            eachCell(store, search);
        } finally {
            store.close();
        }
    } finally {
        rmSync(copy, { recursive: true, force: true });
    }
}

/**
 * For each of `planted`, the places below `root` that hold its value, or a digest of it or of one of its texts. An
 * artifact's digest is one name with its directory's, which holds the first two of its digits. `NOT_SEEN` says what is
 * not found. A store that cannot be read, a link, and a cell past `INFLATED_BOUND` fail the scan. `links` are the paths
 * of links that the caller made itself: the scan reads their names and does not follow them. `read` is another reader for
 * the test of a file that changes.
 */
export async function scan(
    root: string,
    planted: readonly Planted[],
    {
        links = [],
        read = (path) => readFileSync(path),
    }: { links?: readonly string[]; read?: Read } = {},
): Promise<Found[]> {
    const needles = planted.map(needlesOf);
    const hits = planted.map(() => new Map<string, { place: Place; isFurther: boolean }>());
    const entries = await contents(root, read, new Set(links));
    for (const [path, bytes] of entries) {
        const file = path.slice(root.length + 1);
        const search = (at: string, isIn: (needle: Buffer) => boolean): void => {
            for (const [index, forms] of needles.entries())
                for (const { form, bytes, isFurther } of forms) {
                    if (!isIn(bytes)) continue;
                    const place = { file, at, form };
                    hits[index]?.set(lineOf(place), { place, isFurther });
                }
        };
        const [name = "", directory = ""] = file.split("/").reverse();
        const named = Buffer.from(name);
        search("name", (needle) => named.includes(needle));
        if (/^[0-9a-f]{2}\/[0-9a-f]{62}$/.test(`${directory}/${name}`)) {
            const digest = Buffer.from(directory + name);
            search("name", (needle) => digest.equals(needle));
        }
        if (!bytes) continue;
        search("bytes", (needle) => bytes.includes(needle));
        if (!isStore(bytes)) continue;
        try {
            searchStore(root, path, entries, (at, cell) => {
                const held = Buffer.from(cell.buffer, cell.byteOffset, cell.byteLength);
                search(at, (needle) => held.includes(needle));
            });
        } catch (error) {
            throw new Error(`the store ${file}: ${(error as Error).message}`);
        }
    }
    return hits.map((found) => {
        const sorted = [...found].sort(([left], [right]) => (left < right ? -1 : 1));
        const group = (isFurther: boolean): Place[] =>
            sorted.filter(([, hit]) => hit.isFurther === isFurther).map(([, { place }]) => place);
        return { places: group(false), further: group(true) };
    });
}
