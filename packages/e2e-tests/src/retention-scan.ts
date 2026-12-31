/**
 * The search of a run's directory for a planted value, in the forms that `needlesOf` lists.
 *
 * `scan` in `crates/daemon/tests/support/data_files.rs` is the same search for the daemon's own tests, and the tests of
 * the two hold the same places. Where they part: this one has a second group of forms (`Scanned.further`), it takes
 * paths that it leaves out, of a deflated cell with a fault in it this one reads nothing, and it reads a cell as
 * JavaScript has it: a text's bytes that are no UTF-8 are lost, and a whole number that SQLite keeps as a real one is
 * written without its `.0`.
 */

import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { lstatSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { constants, inflateRawSync } from "node:zlib";

/** The most bytes that a cell may inflate to, the memory store's own bound. A cell past it fails the scan. */
export const INFLATED_BOUND = 2 * 1024 * 1024;

/** What no scan of this kind sees. A run prints it beside what it found. */
export const UNSEEN: readonly string[] = [
    "a shortened or keyed digest, or one in capitals",
    "a digest of a text with something around it, but for a message's block, whose text the sessions name",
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
}

/** A path below the root to the file's bytes, or to `undefined` for what is no regular file. */
type Contents = Map<string, Buffer | undefined>;

/** The base64 of `value` as it stands inside a longer text, for each of the three places where it can begin there. */
function base64Forms(value: Buffer): string[] {
    return [0, 1, 2].map((ahead) => {
        const text = Buffer.concat([Buffer.alloc(ahead), value]).toString("base64");
        // The first and the last characters hold bits of what stands beside the value.
        return text.slice(Math.ceil((ahead * 4) / 3), Math.floor(((ahead + value.length) * 4) / 3));
    });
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
    for (const text of base64Forms(plain)) add("value as base64", Buffer.from(text), true);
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

/** The entries below `root` but for `leftOut`, a regular file with its length and the time of its last write. */
function listing(root: string, leftOut: ReadonlySet<string>): Map<string, string | undefined> {
    const entries = new Map<string, string | undefined>();
    const walk = (directory: string) => {
        for (const name of readdirSync(join(root, directory)).sort()) {
            const path = join(directory, name);
            if (leftOut.has(path)) continue;
            const stat = lstatSync(join(root, path), { bigint: true });
            if (stat.isSymbolicLink()) throw new Error(`${path} is a link`);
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
    read: (file: string) => Buffer,
): Contents | undefined {
    try {
        const listed = listing(root, leftOut);
        const contents: Contents = new Map();
        for (const [path, written] of listed)
            contents.set(path, written === undefined ? undefined : read(join(root, path)));
        // Equal bytes ahead of the log's read and behind it: no checkpoint moved a row from the log meanwhile.
        for (const [path, bytes] of contents)
            if (isStore(bytes) && !read(join(root, path)).equals(bytes)) return undefined;
        const again = listing(root, leftOut);
        const stands = [...listed].every(([path, written]) => again.get(path) === written);
        return stands && again.size === listed.size ? contents : undefined;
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

/**
 * What `bytes` inflate to as raw DEFLATE: what stands ahead of the end for a stream cut short, and nothing for most that
 * no writer deflated.
 */
function inflated(cell: string, bytes: Uint8Array): Buffer {
    try {
        return inflateRawSync(bytes, {
            maxOutputLength: INFLATED_BOUND,
            finishFlush: constants.Z_SYNC_FLUSH,
        });
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ERR_BUFFER_TOO_LARGE")
            throw new Error(`the ${cell} inflates past ${INFLATED_BOUND} bytes`);
        return NOTHING;
    }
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
        if (bytes) writeFileSync(join(copy, `store${part}`), bytes);
    }
    const store = new Database(join(copy, "store"), { readonly: true });
    try {
        const tables = store
            .query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table'")
            .all();
        for (const { name } of [...tables, { name: "sqlite_master" }]) {
            const rows = store.query(`SELECT * FROM main."${name.replaceAll('"', '""')}"`);
            for (const row of rows.iterate() as Iterable<Record<string, unknown>>)
                for (const [column, value] of Object.entries(row)) {
                    const cell = `cell ${name}.${column}`;
                    if (value instanceof Uint8Array) {
                        see(cell, value);
                        see(`inflated ${cell}`, inflated(cell, value));
                    } else if (value !== null) see(cell, Buffer.from(String(value)));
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
    readonly read?: (file: string) => Buffer;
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
    { leftOut = [], read = (file) => readFileSync(file) }: ScanOptions = {},
): Promise<Scanned> {
    const needles = needlesOf(value, texts);
    const contents = await readAll(root, new Set(leftOut), read);
    const found = { places: new Set<string>(), further: new Set<string>() };
    const note = (path: string, at: string, { form, isFurther }: Needle) =>
        found[isFurther ? "further" : "places"].add(`${path}: ${at}: ${form}`);
    const copies = mkdtempSync(join(dirname(root), "retention-scan-"));
    try {
        for (const [path, bytes] of contents) {
            const see = (at: string, held: Uint8Array) => {
                const text = Buffer.from(held.buffer, held.byteOffset, held.byteLength);
                for (const needle of needles)
                    if (text.includes(needle.bytes)) note(path, at, needle);
            };
            see("name", Buffer.from(basename(path)));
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
                throw new Error(`the store ${path}: ${(error as Error).message}`);
            }
        }
    } finally {
        rmSync(copies, { recursive: true, force: true });
    }
    return { places: [...found.places].sort(), further: [...found.further].sort() };
}
