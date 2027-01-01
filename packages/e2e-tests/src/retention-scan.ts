/**
 * The search of a run's directory for a planted value, in the forms that `needlesOf` lists.
 *
 * `scan` in `crates/daemon/tests/support/data_files.rs` is the same search for the daemon's own tests, and the tests of
 * the two hold the same places. Where they part: this one has a second group of forms (`Scanned.further`), it takes
 * paths that it leaves out and texts that it searches beside the files, and of a deflated cell with a fault in it this
 * one reads up to the fault, where the daemon's can lose what stands close ahead of it.
 */

import { Database } from "bun:sqlite";
import { isUtf8 } from "node:buffer";
import { createHash } from "node:crypto";
import { lstatSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { constants, inflateRawSync } from "node:zlib";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";

/** The most bytes that a cell may inflate to, the memory store's own bound. A cell past it fails the scan. */
export const INFLATED_BOUND = 2 * 1024 * 1024;

/** What no scan of this kind sees. A run prints it beside what it found. */
export const UNSEEN: readonly string[] = [
    "a shortened or keyed digest, or one in capitals",
    "a digest of a text with something around it, but for a message's block and what the model was sent, which the sessions name",
    "a value that an escape other than JSON's breaks, or its hex in capitals",
    "the terms of a search index, and a vector",
    "a compressed form other than a cell of raw DEFLATE",
    "of a deleted or replaced row, a deflated text or a text split across pages",
    "a value that two names spell together",
    "a digest that a separator splits in a cell or in a file's bytes",
];

const SQLITE_HEADER = Buffer.from("SQLite format 3\0");
const NOTHING = Buffer.alloc(0);

export interface Scanned {
    /** The places of the value itself and of the SHA-256 of a text, as the daemon's scan spells them. */
    readonly places: readonly string[];
    /** The places of the further forms: other encodings of the value, and other digests of a text. */
    readonly further: readonly string[];
}

interface Needle {
    readonly form: string;
    readonly bytes: Buffer;
    readonly isFurther: boolean;
    /** Whether the bytes at a place of `bytes` are the form whole, where `bytes` is less than that. */
    readonly isAt?: (held: Buffer, place: number) => boolean;
}

/** A path below the root to the file's bytes, or to `undefined` for what is no regular file. */
type Contents = Map<string, Buffer | undefined>;

const latin1 = (text: string): string => Buffer.from(text).toString("latin1");

/** The base64 of `value` as it stands inside a longer text, for each of the three places where it can begin there. */
function base64Needles(value: Buffer): Needle[] {
    if (value.length < 2) throw new Error("a value of one byte has no base64 of its own");
    return [0, 1, 2].map((ahead) => {
        const text = Buffer.concat([Buffer.alloc(ahead), value]);
        const characters = (text.length * 4) / 3;
        // The first and the last characters hold bits of what stands beside the value, so they are read where they stand.
        const from = Math.ceil((ahead * 4) / 3);
        const isAt = (held: Buffer, place: number) => {
            const whole = held.subarray(place - from, place - from + Math.ceil(characters));
            const read = Buffer.from(whole.toString("latin1"), "base64");
            return place >= from && read.subarray(ahead).equals(value);
        };
        const same = text.toString("base64").slice(from, Math.floor(characters));
        return { form: "value as base64", bytes: Buffer.from(same), isFurther: true, isAt };
    });
}

function stands({ bytes, isAt }: Needle, held: Buffer): boolean {
    for (let place = held.indexOf(bytes); place >= 0; place = held.indexOf(bytes, place + 1))
        if (!isAt || isAt(held, place)) return true;
    return false;
}

function needlesOf(value: string, texts: readonly string[]): Needle[] {
    const needles: Needle[] = [];
    const add = (form: string, bytes: Buffer, isFurther = false) => {
        if (!needles.some((held) => held.bytes.equals(bytes)))
            needles.push({ form, bytes, isFurther });
    };
    const addDigest = (algorithm: string, text: string, name: string, isFurther: boolean) => {
        const digest = createHash(algorithm).update(text).digest();
        add(`hex digest${name}`, Buffer.from(digest.toString("hex")), isFurther);
        add(`raw digest${name}`, digest, isFurther);
    };
    const plain = Buffer.from(value);
    add("value", plain);
    const carried = [value, ...texts];
    for (const text of carried) addDigest("sha256", text, "", false);

    add("value as UTF-16", Buffer.from(value, "utf16le"), true);
    needles.push(...base64Needles(plain));
    add("value as hex", Buffer.from(plain.toString("hex")), true);
    add("value as JSON", Buffer.from(JSON.stringify(value).slice(1, -1)), true);
    for (const text of carried)
        for (const [name, written] of [
            ["", text],
            [" with a line end", `${text}\n`],
            [" as JSON", JSON.stringify(text)],
        ] as const)
            for (const algorithm of ["sha256", "sha1", "md5"])
                addDigest(algorithm, written, `, ${algorithm} of a text${name}`, true);
    return needles;
}

/** The file at `path`, whose characters are the bytes of the names, since a name can hold bytes that are no UTF-8. */
const fileAt = (root: string, path: string): Buffer =>
    Buffer.concat([Buffer.from(`${root}/`), Buffer.from(path, "latin1")]);

/** `path` as a line spells it. Two that differ are spelled apart. */
function spelled(path: string): string {
    const bytes = Buffer.from(path, "latin1");
    if (isUtf8(bytes)) return bytes.toString().replaceAll("\\", "\\\\");
    return path.replace(
        /[^ -~]|\\/g,
        (byte) => `\\x${byte.charCodeAt(0).toString(16).padStart(2, "0")}`,
    );
}

/** The entries below `root` but for `leftOut`, a regular file with its length and the time of its last write. */
function listing(root: string, leftOut: ReadonlySet<string>): Map<string, string | undefined> {
    const entries = new Map<string, string | undefined>();
    const walk = (directory: string) => {
        const names = readdirSync(fileAt(root, directory), { encoding: "buffer" });
        for (const name of names.map((bytes) => Buffer.from(bytes).toString("latin1")).sort()) {
            const path = join(directory, name);
            if (leftOut.has(path)) continue;
            const stat = lstatSync(fileAt(root, path), { bigint: true });
            if (stat.isSymbolicLink()) throw new Error(`${spelled(path)} is a link`);
            entries.set(path, stat.isFile() ? `${stat.size} ${stat.mtimeNs}` : undefined);
            if (stat.isDirectory()) walk(path);
        }
    };
    walk("");
    return entries;
}

const isStore = (bytes: Buffer | undefined): bytes is Buffer =>
    bytes?.subarray(0, SQLITE_HEADER.length).equals(SQLITE_HEADER) === true;

/** One pass over the files, or `undefined` where they changed under it. */
function readOnce(
    root: string,
    leftOut: ReadonlySet<string>,
    read: (file: Buffer) => Buffer,
): Contents | undefined {
    try {
        const listed = listing(root, leftOut);
        const contents: Contents = new Map();
        for (const [path, written] of listed)
            contents.set(path, written === undefined ? undefined : read(fileAt(root, path)));
        // Equal bytes ahead of the log's read and behind it: no checkpoint moved a row from the log meanwhile.
        for (const [path, bytes] of contents)
            if (isStore(bytes) && !read(fileAt(root, path)).equals(bytes)) return undefined;
        const again = listing(root, leftOut);
        const isSame = [...listed].every(
            ([path, written]) => again.has(path) && again.get(path) === written,
        );
        return isSame && again.size === listed.size ? contents : undefined;
    } catch (error) {
        // An entry was gone behind its listing.
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
        throw error;
    }
}

/** The files as they stood at one time, read again where a daemon that runs changes them: 250 ms and a second later. */
async function readAll(...pass: Parameters<typeof readOnce>): Promise<Contents> {
    for (const waitMs of [0, 250, 1_000]) {
        await Bun.sleep(waitMs);
        const contents = readOnce(...pass);
        if (contents) return contents;
    }
    throw new Error(`the files below ${pass[0]} changed under each of three passes`);
}

/** What `bytes` inflate to as raw DEFLATE, or `undefined` where they hold a fault. A stream can end cut short. */
function inflatedWhole(cell: string, bytes: Uint8Array): Buffer | undefined {
    try {
        return inflateRawSync(bytes, {
            maxOutputLength: INFLATED_BOUND,
            finishFlush: constants.Z_SYNC_FLUSH,
        });
    } catch (error) {
        const { code } = error as NodeJS.ErrnoException;
        if (code === "Z_DATA_ERROR") return undefined;
        if (code !== "ERR_BUFFER_TOO_LARGE") throw error;
        throw new Error(`the ${cell} inflates past ${INFLATED_BOUND} bytes`);
    }
}

/** What `bytes` inflate to ahead of the first fault in them. That is little for most that no writer deflated. */
function inflated(cell: string, bytes: Uint8Array): Buffer {
    const whole = inflatedWhole(cell, bytes);
    if (whole) return whole;
    // A part that reaches the fault fails, and so does each longer one.
    let [good, bad] = [0, bytes.length];
    while (bad - good > 1) {
        const middle = (good + bad) >> 1;
        if (inflatedWhole(cell, bytes.subarray(0, middle))) good = middle;
        else bad = middle;
    }
    return inflatedWhole(cell, bytes.subarray(0, good)) ?? NOTHING;
}

/** Calls `see` with each cell of the store at `path`, those of its schema among them, and with what the cell inflates to. */
function readCells(
    path: string,
    contents: Contents,
    copies: string,
    see: (at: string, bytes: Uint8Array) => void,
): void {
    // SQLite makes the log's index beside a store, so it opens a copy. A journal that a write left half done goes with it,
    // and fails.
    const copy = mkdtempSync(join(copies, "store-"));
    for (const part of ["", "-wal", "-journal"]) {
        const bytes = contents.get(`${path}${part}`);
        if (bytes) writeFileSync(join(copy, `store${part}`), bytes, { flag: "wx" });
    }
    const store = new Database(join(copy, "store"), { readonly: true });
    try {
        const tables = store
            .query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table'")
            .all();
        const written = store.query<{ encoding: string }, []>("PRAGMA encoding").get();
        const encoding = written?.encoding ?? "UTF-8";
        const quoted = (name: string) => `"${name.replaceAll('"', '""')}"`;
        for (const { name } of [...tables, { name: "sqlite_master" }]) {
            const table = `main.${quoted(name)}`;
            const columns = store.query(`SELECT * FROM ${table}`).columnNames;
            // SQLite spells a number itself, and gives a text's bytes as they stand, also those that are no UTF-8.
            const cells = columns.map((column, n) => {
                const [held, type] = [quoted(column), `typeof(${quoted(column)})`];
                const bytes = `iif(${type} = 'blob', ${held}, CAST(CAST(${held} AS TEXT) AS BLOB))`;
                return `${type} AS type${n}, ${bytes} AS bytes${n}`;
            });
            const rows = store.query(`SELECT ${cells.join(", ")} FROM ${table}`);
            for (const row of rows.iterate() as Iterable<Record<string, unknown>>)
                for (const [n, column] of columns.entries()) {
                    const cell = `cell ${name}.${column}`;
                    const bytes = row[`bytes${n}`];
                    if (!(bytes instanceof Uint8Array)) continue;
                    if (row[`type${n}`] === "blob") {
                        see(cell, bytes);
                        see(`inflated ${cell}`, inflated(cell, bytes));
                    } else if (encoding === "UTF-8") see(cell, bytes);
                    else see(cell, Buffer.from(new TextDecoder(encoding).decode(bytes)));
                }
        }
    } finally {
        store.close();
    }
}

export interface ScanOptions {
    /** Paths below the root that are neither listed nor read. */
    readonly leftOut?: readonly string[];
    /** Reads a file in the place of the file system. */
    readonly read?: (file: Buffer) => Buffer;
    /** Texts that are searched beside the files, each with the name that its places get for a path. */
    readonly records?: readonly (readonly [name: string, text: string])[];
}

/**
 * Each place below `root` that holds `value` or a digest of it or of one of `texts`, the whole texts that it was sent in,
 * as one line: the entry's path below the root, where in it, and the needle's form. Where in it is `name`, `bytes`,
 * `cell <table>.<column>` or `inflated cell <table>.<column>`.
 *
 * A link that is not left out, a store that cannot be read and a cell that inflates past the bound fail the scan, which could
 * show no absence there. Nothing is written below the root; the copies of the stores stand in a directory beside it.
 */
export async function scan(
    root: string,
    value: string,
    texts: readonly string[],
    { leftOut = [], read = (file) => readFileSync(file), records = [] }: ScanOptions = {},
): Promise<Scanned> {
    const needles = needlesOf(value, texts);
    const contents = await readAll(root, new Set(leftOut.map(latin1)), read);
    const found = { places: new Set<string>(), further: new Set<string>() };
    const note = (path: string, at: string, { form, isFurther }: Needle) =>
        found[isFurther ? "further" : "places"].add(`${spelled(path)}: ${at}: ${form}`);
    const seeIn = (path: string) => (at: string, held: Uint8Array) => {
        const text = Buffer.from(held.buffer, held.byteOffset, held.byteLength);
        for (const needle of needles) if (stands(needle, text)) note(path, at, needle);
    };
    for (const [name, text] of records) seeIn(latin1(name))("record", Buffer.from(text));
    const copies = noteFixtureRoot(mkdtempSync(join(dirname(root), "retention-scan-")));
    try {
        for (const [path, bytes] of contents) {
            const see = seeIn(path);
            see("name", Buffer.from(basename(path), "latin1"));
            // The kernel names an artifact by its digest, whose first two digits are the directory's name.
            const digest = /(?:^|\/)([0-9a-f]{2})\/([0-9a-f]{62})$/.exec(path);
            const whole = digest && Buffer.from(`${digest[1]}${digest[2]}`);
            for (const needle of whole ? needles : [])
                if (whole?.equals(needle.bytes)) note(path, "name", needle);
            if (!bytes) continue;
            see("bytes", bytes);
            if (!isStore(bytes)) continue;
            try {
                readCells(path, contents, copies, see);
            } catch (error) {
                throw new Error(`the store ${spelled(path)}: ${(error as Error).message}`);
            }
        }
    } finally {
        removeFixtureRoot(copies);
    }
    return { places: [...found.places].sort(), further: [...found.further].sort() };
}
