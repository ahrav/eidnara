/**
 * The search of a run's directory for a planted value, in the forms that `needlesOf` lists.
 *
 * `scan` in `crates/daemon/tests/support/data_files.rs` is the same search for the daemon's own tests, and the tests of
 * the two hold the same places. Where they part: this one has a second group of forms (`Scanned.further`), it takes
 * paths that it leaves out and texts that it searches beside the files, it tells apart the files that its caller exempts,
 * it tells a file by its identity and its times and a store's log by two equal reads, it refuses a log without its store,
 * it searches a text of a UTF-16 store in
 * its own bytes too, and of a deflated cell with a fault in it this one reads up to the fault's byte, where the daemon's
 * can lose what stands close ahead of it.
 */

import { Database } from "bun:sqlite";
import { isUtf8 } from "node:buffer";
import { createHash } from "node:crypto";
import {
    lstatSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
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
    "a value in base64 that a line end breaks or that is spelled for a URL, or in UTF-16 with its high byte first in a file",
    "the terms of a search index, a vector, and a row's number where no column holds it",
    "a compressed form other than a cell of raw DEFLATE, and of a faulty one what shares a byte with the fault",
    "of a deleted or replaced row, a deflated text or a text split across pages",
    "a value that two names spell together",
    "a digest that a separator splits in a cell or in a file's bytes",
    "what a program writes outside the session's directory",
];

const SQLITE_HEADER = Buffer.from("SQLite format 3\0");

export interface Scanned {
    /** The places of the value itself and of the SHA-256 of a text, as the daemon's scan spells them. */
    readonly places: readonly string[];
    /** The places of the further forms: other encodings of the value, and other digests of a text. */
    readonly further: readonly string[];
    /** The places of both groups in the files that `isExempt` names. */
    readonly exempt: readonly string[];
}

/** The files of one pass that held, for what a caller reads of them beside the search. */
export interface Held {
    /** The bytes of the file at a path below the root. */
    bytes(path: string): Buffer;
    /** What `use` reads of a private copy of the store at a path below the root. */
    store<T>(path: string, use: (store: Database) => T): T;
}

interface Needle {
    readonly form: string;
    readonly bytes: Buffer;
    readonly isFurther: boolean;
    /** What tells the needle from any other that finds something else. */
    readonly id: string;
    /** Whether the bytes at a place of `bytes` are the form whole, where `bytes` is less than that. */
    readonly isAt?: (held: Buffer, place: number) => boolean;
}

/** A path below the root to the file's bytes, or to `undefined` for what is no regular file. */
type Contents = Map<string, Buffer | undefined>;

const latin1 = (text: string): string => Buffer.from(text).toString("latin1");

/** The base64 of `value` as it stands inside a longer text, for each of the three places where it can begin there. */
function base64Needles(value: Buffer): Needle[] {
    if (value.length < 2)
        throw new Error("a value needs two bytes, since one has no base64 of its own");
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
        const id = `${ahead} ${value.toString("latin1")}`;
        return { form: "value as base64", bytes: Buffer.from(same), isFurther: true, id, isAt };
    });
}

function stands({ bytes, isAt }: Needle, held: Buffer): boolean {
    for (let place = held.indexOf(bytes); place >= 0; place = held.indexOf(bytes, place + 1))
        if (!isAt || isAt(held, place)) return true;
    return false;
}

/**
 * Whether the content of an overflow page begins at `place` in the bytes of a store or of its log. What stands ahead of it in
 * the cell is on another page.
 */
function isCut(held: Buffer, place: number): boolean {
    // A page number of four bytes stands ahead of the content, and in the log a header of 24 ahead of each page.
    if (isLog(held)) return (place - 4 - 56) % (held.readUInt32BE(8) + 24) === 0;
    const size = isStore(held) ? held.readUInt16BE(16) : 0;
    // The header says 1 for a page of 65,536 bytes.
    return size > 0 && (place - 4) % (size === 1 ? 65_536 : size) === 0;
}

/** Whether `held` has the first `ahead` bytes of `part` without the one behind them, as the page has that a cut ends. */
function hasHead(held: Buffer, part: Buffer, ahead: number): boolean {
    const head = part.subarray(0, ahead);
    for (let at = held.indexOf(head); at >= 0; at = held.indexOf(head, at + 1))
        if (held[at + ahead] !== part[ahead]) return true;
    return false;
}

/**
 * The needles of a value for those of its places that are no part of `whole`, a longer text that holds it. In a store's pages
 * that can be cut in two: then the value's page has the end of what `whole` has ahead of it, and another page the rest.
 */
function outside(needles: Needle[], whole?: string): Needle[] {
    if (whole === undefined) return needles;
    const longer = needlesOf(whole, []);
    return needles.map((needle) => {
        const { form, bytes, isAt } = needle;
        const around = longer.filter((other) => other.form === form && other.bytes.includes(bytes));
        const isPart = (held: Buffer, place: number) =>
            around.some(({ bytes: part }) => {
                let ahead = part.indexOf(bytes);
                let from = place;
                // What stands ahead of a cut is another page's number, which can be a byte of the text.
                while (ahead > 0 && !isCut(held, from) && held[from - 1] === part[ahead - 1])
                    [from, ahead] = [from - 1, ahead - 1];
                return ahead === 0 || (isCut(held, from) && hasHead(held, part, ahead));
            });
        const isOwn = (held: Buffer, place: number) =>
            !isPart(held, place) && (isAt?.(held, place) ?? true);
        return { ...needle, id: `${needle.id} outside ${whole}`, isAt: isOwn };
    });
}

function needlesOf(value: string, texts: readonly string[]): Needle[] {
    const needles: Needle[] = [];
    const add = (form: string, bytes: Buffer, isFurther = false) => {
        if (!needles.some((held) => held.bytes.equals(bytes)))
            needles.push({ form, bytes, isFurther, id: `plain ${bytes.toString("latin1")}` });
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

/** The forms that a scan searches for, as a place names them. A run prints them beside `UNSEEN`. */
export const FORMS: readonly string[] = [
    // A value that JSON spells otherwise, so that no form of it has the bytes of another.
    ...new Set(needlesOf('""', []).map(({ form }) => form)),
];

const LARGE = 16 * 1024 * 1024;
/**
 * What a large file lacks, by the digest of its bytes. Each session has the same two programs of a harness in its directory,
 * and each reading of them would be searched for some hundred needles once more.
 */
const lacking = new Map<string, Set<string>>();

/** Whether a needle stands in the file's bytes. */
function searchOf(file: Buffer): (needle: Needle) => boolean {
    if (file.length < LARGE) return (needle) => stands(needle, file);
    const digest = createHash("sha256").update(file).digest("hex");
    const lacks = lacking.get(digest) ?? new Set();
    lacking.set(digest, lacks);
    return (needle) => {
        if (lacks.has(needle.id)) return false;
        const isThere = stands(needle, file);
        if (!isThere) lacks.add(needle.id);
        return isThere;
    };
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

/** The entries below `root` but for `leftOut`, a regular file with its identity, its length and its times. */
function listing(root: string, leftOut: ReadonlySet<string>): Map<string, string | undefined> {
    const entries = new Map<string, string | undefined>();
    const walk = (directory: string) => {
        const names = readdirSync(fileAt(root, directory), { encoding: "buffer" });
        for (const name of names.map((bytes) => Buffer.from(bytes).toString("latin1")).sort()) {
            const path = join(directory, name);
            if (leftOut.has(path)) continue;
            const stat = lstatSync(fileAt(root, path), { bigint: true });
            if (stat.isSymbolicLink()) throw new Error(`${spelled(path)} is a link`);
            const { dev, ino, size, mtimeNs, ctimeNs } = stat;
            const stamp = [dev, ino, size, mtimeNs, ctimeNs].join(" ");
            entries.set(path, stat.isFile() ? stamp : undefined);
            if (stat.isDirectory()) walk(path);
        }
    };
    walk("");
    return entries;
}

const isStore = (bytes: Buffer | undefined): bytes is Buffer =>
    bytes?.subarray(0, SQLITE_HEADER.length).equals(SQLITE_HEADER) === true;

/** Whether the file is the log or the journal that SQLite keeps beside a store, by the marks of each. */
const isLog = (bytes: Buffer): boolean =>
    /^(377f068[23]|d9d505f9)$/.test(bytes.subarray(0, 4).toString("hex"));

/** The path of the store that a log or a journal stands beside, and any other path as it is. */
const storeOf = (path: string): string => path.replace(/-(wal|journal)$/, "");

/** A descriptor of this process for each file that it has open, by the file's device and inode. */
function openHere(): Map<string, string> {
    const open = new Map<string, string>();
    for (const fd of readdirSync("/proc/self/fd")) {
        // The one of the listing itself is closed by now.
        const stat = statSync(`/proc/self/fd/${fd}`, { bigint: true, throwIfNoEntry: false });
        if (stat?.isFile()) open.set(`${stat.dev} ${stat.ino}`, fd);
    }
    return open;
}

/**
 * The bytes of a file that this process has open as `fd`, read by another process. A process that closes any descriptor of a
 * file loses each POSIX lock that it holds on it, and with them those of its own SQLite connections.
 */
function readApart(fd: string): Buffer {
    const { stdout, exitCode } = Bun.spawnSync(["cat", `/proc/${process.pid}/fd/${fd}`]);
    if (exitCode !== 0)
        throw new Error(`a file that this process has open was not read: ${exitCode}`);
    return stdout;
}

/** One pass over the files, or `undefined` where they changed under it. */
function readOnce(
    root: string,
    leftOut: ReadonlySet<string>,
    given?: (file: Buffer) => Buffer,
): Contents | undefined {
    const open = openHere();
    try {
        const listed = listing(root, leftOut);
        const read = (path: string): Buffer => {
            const file = fileAt(root, path);
            if (given) return given(file);
            const fd = open.get((listed.get(path) ?? "").split(" ", 2).join(" "));
            return fd === undefined ? readFileSync(file) : readApart(fd);
        };
        const contents: Contents = new Map();
        for (const [path, written] of listed)
            contents.set(path, written === undefined ? undefined : read(path));
        // Each read is done ahead of the first of these, so a store and its log stood together in equal bytes.
        for (const [path, bytes] of contents)
            if (
                bytes &&
                (isStore(bytes) || isStore(contents.get(storeOf(path)))) &&
                !read(path).equals(bytes)
            )
                return undefined;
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

/** What the bytes ahead of the first faulty one inflate to. That is little for most that no writer deflated. */
function inflated(cell: string, bytes: Uint8Array): Buffer {
    const whole = inflatedWhole(cell, bytes);
    if (whole) return whole;
    let found: Buffer = Buffer.alloc(0);
    // A part that reaches the fault fails, and so does each longer one.
    for (let [good, bad] = [0, bytes.length]; bad - good > 1; ) {
        const middle = (good + bad) >> 1;
        const part = inflatedWhole(cell, bytes.subarray(0, middle));
        if (part) [good, found] = [middle, part];
        else bad = middle;
    }
    return found;
}

/** What `use` reads of a copy of the store at `path`. */
function withCopy<T>(
    path: string,
    contents: Contents,
    copies: string,
    use: (store: Database) => T,
): T {
    // SQLite makes the log's index beside a store, so it opens a copy. A journal that a write left half done goes with it,
    // and fails.
    const copy = mkdtempSync(join(copies, "store-"));
    for (const part of ["", "-wal", "-journal"]) {
        const bytes = contents.get(`${path}${part}`);
        if (!bytes && contents.has(`${path}${part}`))
            throw new Error(`what stands at its ${part} is no file`);
        if (bytes) writeFileSync(join(copy, `store${part}`), bytes, { flag: "wx" });
    }
    const store = new Database(join(copy, "store"), { readonly: true });
    try {
        return use(store);
    } finally {
        store.close();
        rmSync(copy, { recursive: true });
    }
}

/** Calls `see` with each cell of `store`, those of its schema among them, and with what a BLOB inflates to. */
function readCells(store: Database, see: (at: string, bytes: Uint8Array) => void): void {
    const tables = store
        .query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table'")
        .all();
    const written = store.query<{ encoding: string }, []>("PRAGMA encoding").get();
    const encoding = written?.encoding ?? "UTF-8";
    const quoted = (name: string) => `"${name.replaceAll('"', '""')}"`;
    for (const { name } of [...tables, { name: "sqlite_master" }]) {
        const table = `main.${quoted(name)}`;
        // Bun's `columnNames` leaves out columns where one of them has an empty name. SQLite gives no column of a table that it
        // does not find, and of a virtual one its hidden columns too, which hold nothing of their own.
        const columns = store
            .query<{ column: string }, [string]>(
                "SELECT name AS column FROM pragma_table_xinfo(?1, 'main') WHERE hidden <> 1",
            )
            .all(name);
        if (columns.length === 0) throw new Error(`${name} shows no column`);
        // A column at a time, since a table can have as many as a query can return.
        for (const { column } of columns) {
            const held = quoted(column);
            // SQLite spells a number itself, and gives a text's bytes as they stand, also those that are no UTF-8.
            const rows = store.query<{ type: string; bytes: Uint8Array | null }, []>(
                `SELECT typeof(${held}) AS type, CAST(${held} AS BLOB) AS bytes FROM ${table}`,
            );
            const cell = `cell ${name}.${column}`;
            for (const { type, bytes } of rows.iterate()) {
                if (bytes === null) continue;
                see(cell, bytes);
                if (type === "blob") see(`inflated ${cell}`, inflated(cell, bytes));
                else if (encoding !== "UTF-8") {
                    const text = new TextDecoder(encoding, { ignoreBOM: true }).decode(bytes);
                    see(cell, Buffer.from(text));
                }
            }
        }
    }
}

export interface ScanOptions {
    /** Paths below the root that are neither listed nor read. */
    readonly leftOut?: readonly string[];
    /** Reads a file in the place of the scan, which reads one that this process has open through another process. */
    readonly read?: (file: Buffer) => Buffer;
    /** Texts that are searched beside the files, each with the name that its places get for a path. They are never exempt. */
    readonly records?: (held: Held) => readonly (readonly [name: string, text: string])[];
    /** A longer text for a value that it holds, which is then searched for outside of it: see `outside`. */
    readonly within?: ReadonlyMap<string, string>;
    /** Whether the places in the file at a path below the root go into `exempt`. */
    readonly isExempt?: (path: string) => boolean;
}

/**
 * Each place below `root` that holds `value` or a digest of it or of one of `texts`, the whole texts that it was sent in,
 * as one line: the entry's path below the root, where in it, and the needle's form. Where in it is `name`, `bytes`,
 * `cell <table>.<column>`, `inflated cell <table>.<column>`, or `record` for a text that the caller gave. A control
 * character of a name is a question mark there, and a name that is no UTF-8 has its odd bytes as escapes.
 *
 * A link that is not left out, a store that cannot be read and a cell that inflates past the bound fail the scan, which could
 * show no absence there. Nothing is written below the root; the copies of the stores stand in a directory beside it.
 */
export async function scan(
    root: string,
    value: string,
    texts: readonly string[],
    options?: ScanOptions,
): Promise<Scanned> {
    const [found] = await scanEach(root, [[value, ...texts]], options);
    return found as Scanned;
}

/** A value, and behind it the whole texts that it was sent in. */
export type Marker = readonly [value: string, ...texts: string[]];

/** The same for each of `markers`, in the files as they stood at one time. */
export async function scanEach(
    start: string,
    markers: readonly Marker[],
    {
        leftOut = [],
        read,
        records = () => [],
        within = new Map(),
        isExempt = () => false,
    }: ScanOptions = {},
): Promise<Scanned[]> {
    // The copies stand beside what the path leads to, and the root of a file system has no place beside it.
    const root = realpathSync(start);
    if (dirname(root) === root) throw new Error(`${root} has no directory beside it`);
    const contents = await readAll(root, new Set(leftOut.map(latin1)), read);
    const searched = markers.map(([value, ...texts]) => ({
        needles: outside(needlesOf(value, texts), within.get(value)),
        places: new Set<string>(),
        further: new Set<string>(),
        exempt: new Set<string>(),
    }));
    /** Notes each needle that `isThere` finds, at a place of the file at `path`. */
    const note = (
        path: string,
        isOwn: boolean,
        at: string,
        isThere: (needle: Needle) => boolean,
    ) => {
        for (const { needles, ...found } of searched)
            for (const needle of needles.filter(isThere))
                found[isOwn ? "exempt" : needle.isFurther ? "further" : "places"].add(
                    `${spelled(path)}: ${at}: ${needle.form}`.replace(/\p{Cc}/gu, "?"),
                );
    };
    const seeIn = (path: string, isOwn: boolean) => (at: string, bytes: Uint8Array) =>
        note(
            path,
            isOwn,
            at,
            searchOf(Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength)),
        );
    const copies = noteFixtureRoot(mkdtempSync(join(dirname(root), "retention-scan-")));
    try {
        const bytesAt = (path: string) => {
            const bytes = contents.get(latin1(path));
            if (!bytes) throw new Error(`no file stands at ${path}`);
            return bytes;
        };
        const held: Held = {
            bytes: bytesAt,
            store: (path, use) => bytesAt(path) && withCopy(latin1(path), contents, copies, use),
        };
        for (const [name, text] of records(held))
            seeIn(latin1(name), false)("record", Buffer.from(text));
        for (const [path, bytes] of contents) {
            const isOwn = isExempt(Buffer.from(path, "latin1").toString());
            const see = seeIn(path, isOwn);
            see("name", Buffer.from(basename(path), "latin1"));
            // The kernel names an artifact by its digest, whose first two digits are the directory's name.
            const digest = /(?:^|\/)([0-9a-f]{2})\/([0-9a-f]{62})$/.exec(path);
            const whole = digest && Buffer.from(`${digest[1]}${digest[2]}`);
            if (whole)
                note(
                    path,
                    isOwn,
                    "name",
                    ({ bytes, isAt }) => whole.equals(bytes) && (isAt?.(whole, 0) ?? true),
                );
            if (!bytes) continue;
            see("bytes", bytes);
            if (isLog(bytes) && !isStore(contents.get(storeOf(path))))
                throw new Error(`the log ${spelled(path)} stands beside no store`);
            if (!isStore(bytes)) continue;
            try {
                withCopy(path, contents, copies, (store) => readCells(store, see));
            } catch (error) {
                throw new Error(`the store ${spelled(path)}: ${(error as Error).message}`);
            }
        }
    } finally {
        removeFixtureRoot(copies);
    }
    return searched.map(({ places, further, exempt }) => ({
        places: [...places].sort(),
        further: [...further].sort(),
        exempt: [...exempt].sort(),
    }));
}
