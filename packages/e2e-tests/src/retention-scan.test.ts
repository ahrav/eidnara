/**
 * The tests of `scan`, on stores and directories that each test writes. They hold the places of the daemon's own scan
 * (`PLACES` in `crates/daemon/tests/portable_isolation/scan.rs`), line for line, and its four failures. The planted value
 * is made up and stands in no message of anyone.
 */

import { Database } from "bun:sqlite";
import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import {
    appendFileSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    renameSync,
    rmSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { constants, deflateRawSync, inflateRawSync } from "node:zlib";
import { FORMS, type Held, INFLATED_BOUND, scan, scanEach } from "./retention-scan";

const VALUE = "a made up vermilion lantern";
const TEXT = "the harbor log says a made up vermilion lantern hangs by the gate";
const OTHER = "bring a made up vermilion lantern to the gate";
// `printf '%s' "$VALUE" | sha256sum`, and the same of `TEXT` and `OTHER`.
const VALUE_DIGEST = "2a25bf17ff4f0e0df85ad0f22e0b15c27cc0083638f0b72adfb02356e40fd2dd";
const TEXT_DIGEST = "5e52c818a91ea005f37f353809c6d74b818b56043ad9b0e1b96895cf335e444b";
const OTHER_DIGEST = "6c4db192b6998428b7910f1f0140634a76c1cad8439f69d706badb1dc0088067";

const NONE = { places: [], further: [], exempt: [] };

/** The daemon's table, by the test that plants each. */
const PLACES = {
    deflated: ["store: inflated cell pending.payload: value"],
    digests: [
        "store: bytes: hex digest",
        "store: bytes: raw digest",
        "store: cell cited.other_hex: hex digest",
        "store: cell cited.text_hex: hex digest",
        "store: cell cited.text_raw: raw digest",
        "store: cell cited.value_hex: hex digest",
        "store: cell cited.value_raw: raw digest",
    ],
    cells: ["store: cell fresh.text: value", "store: cell settled.text: value"],
    names: [
        "5e/52c818a91ea005f37f353809c6d74b818b56043ad9b0e1b96895cf335e444b: name: hex digest",
        "a made up vermilion lantern.sock: name: value",
        "a made up vermilion lantern.txt: name: value",
        "a made up vermilion lantern: name: value",
    ],
    schema: ['store: cell a "b".text: value', "store: cell sqlite_master.sql: value"],
};

let root = "";
beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "retention-scan-test-"));
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** The entries below the root, with what each regular file holds. */
const entries = (): [string, string][] =>
    readdirSync(root, { recursive: true, encoding: "utf8" })
        .sort()
        .map((name) => {
            const isFile = lstatSync(join(root, name)).isFile();
            return [name, isFile ? readFileSync(join(root, name), "latin1") : ""];
        });

/** The scan for `VALUE`, sent in `TEXT` and `OTHER`, which leaves every entry below the root as it stood. */
async function scanned() {
    const before = entries();
    const found = await scan(root, VALUE, [TEXT, OTHER]);
    expect(entries()).toEqual(before);
    return found;
}

/** A store whose name does not say what it is, as the memory store's `store.db` does not. */
const openStore = (...statements: string[]): Database => {
    const store = new Database(join(root, "store"), { create: true });
    for (const statement of statements) store.run(statement);
    return store;
};

describe("the scan of a run's directory", () => {
    it("finds a value in a deflated cell, and fails at one that inflates past the bound", async () => {
        const store = openStore("PRAGMA journal_mode = WAL", "CREATE TABLE pending(payload BLOB)");
        const put = (payload: Uint8Array) =>
            store.query("INSERT INTO pending VALUES (?1)").run(payload);
        const whole = deflateRawSync(TEXT);
        put(whole);
        put(deflateRawSync("a".repeat(INFLATED_BOUND)));
        put(deflateRawSync("a".repeat(INFLATED_BOUND + 1)));
        await expect(scanned()).rejects.toThrow("inflates past 2097152 bytes");
        store.run("DELETE FROM pending WHERE rowid = 3");
        store.close();
        expect((await scanned()).places).toEqual(PLACES.deflated);
    });

    it("finds a value in a deflated cell that was cut short", async () => {
        const store = openStore("CREATE TABLE pending(payload BLOB)");
        const whole = deflateRawSync(TEXT);
        store.query("INSERT INTO pending VALUES (?1)").run(whole.subarray(0, whole.length - 4));
        store.close();
        expect((await scanned()).places).toEqual(PLACES.deflated);
    });

    it("finds a value in a deflated cell ahead of a fault", async () => {
        const store = openStore("CREATE TABLE pending(payload BLOB)");
        // A last block of the fourth kind, which DEFLATE does not have.
        const ahead = deflateRawSync(TEXT, { finishFlush: constants.Z_SYNC_FLUSH });
        const faulty = Buffer.concat([ahead, Buffer.from([0x07, 0xff, 0xff])]);
        expect(() => inflateRawSync(faulty)).toThrow();
        store.query("INSERT INTO pending VALUES (?1)").run(faulty);
        store.close();
        expect((await scanned()).places).toEqual(PLACES.deflated);
    });

    it("reads a number as SQLite spells it, and of a text the bytes that are no UTF-8", async () => {
        const store = openStore("PRAGMA page_size = 4096", "CREATE TABLE held(text TEXT, number)");
        store.run("INSERT INTO held VALUES (NULL, 2.0), (NULL, 9007199254740993)");
        // Split across two pages of the file, so that the cell alone shows it whole.
        const long = `${"61".repeat(4_567)}${VALUE_DIGEST}${"61".repeat(4_075)}`;
        store.run(`INSERT INTO held(text) VALUES (CAST(x'${long}' AS TEXT))`);
        store.close();
        expect((await scan(root, VALUE, [])).places).toEqual(["store: cell held.text: raw digest"]);
        for (const number of ["2.0", "9007199254740993"])
            expect((await scan(root, number, [])).places).toEqual([
                "store: cell held.number: value",
            ]);
    });

    it("finds the digest of the value and of each text around it, and fails at a store beside a journal", async () => {
        openStore(
            "CREATE TABLE cited(text_hex TEXT, text_raw BLOB, value_hex TEXT, value_raw BLOB, other_hex TEXT)",
            `INSERT INTO cited VALUES ('sha256:${TEXT_DIGEST}', unhex('${TEXT_DIGEST}'),
                'sha256:${VALUE_DIGEST}', unhex('${VALUE_DIGEST}'), 'sha256:${OTHER_DIGEST}')`,
        ).close();
        expect(await scanned()).toMatchObject({ places: PLACES.digests, further: [] });
        writeFileSync(join(root, "store-journal"), "a journal");
        await expect(scanned()).rejects.toThrow(/^the store store: /);
    });

    it("finds a value that only a cell shows, split across pages and in the log alone", async () => {
        const long = (first: string) => `${first.padEnd(4_567, "a")}${VALUE}${"a".repeat(4_075)}`;
        const store = openStore("PRAGMA page_size = 4096", "CREATE TABLE settled(text TEXT)");
        store.query("INSERT INTO settled VALUES (?1)").run(long(""));
        store.run("PRAGMA journal_mode = WAL");
        store.run("PRAGMA wal_autocheckpoint = 0");
        store.run("CREATE TABLE fresh(text TEXT)");
        store.query("INSERT INTO fresh VALUES (?1)").run(long("in the log alone"));
        expect(readFileSync(join(root, "store"), "latin1")).not.toContain("in the log alone");
        expect((await scanned()).places).toEqual(PLACES.cells);
        store.close();
    });

    it("reads the schema and a table of any name, and fails at a table that cannot be read", async () => {
        const store = openStore(
            'PRAGMA encoding = "UTF-16le"',
            `CREATE TABLE "a ""b"""(text TEXT DEFAULT '${VALUE}', number REAL)`,
            'INSERT INTO "a ""b"""(number) VALUES (2)',
        );
        expect(await scanned()).toMatchObject({
            places: PLACES.schema,
            further: [
                "store: bytes: value as UTF-16",
                'store: cell a "b".text: value as UTF-16',
                "store: cell sqlite_master.sql: value as UTF-16",
            ],
        });
        store.run("CREATE VIRTUAL TABLE ghost USING fts5(text)");
        store.close();
        const file = join(root, "store");
        const module = (name: string) =>
            Buffer.from(`USING ${name}(`, "utf16le").toString("latin1");
        const bytes = readFileSync(file, "latin1").replaceAll(module("fts5"), module("none"));
        writeFileSync(file, bytes, "latin1");
        await expect(scanned()).rejects.toThrow("no such module: none");
    });

    it("finds a value and an artifact's digest in the names, and fails at a link that is not left out", async () => {
        const digestName = TEXT_DIGEST.slice(2);
        for (const directory of [VALUE, "a made up", TEXT_DIGEST.slice(0, 2), "zz"])
            mkdirSync(join(root, directory));
        for (const file of [
            `${VALUE}.txt`,
            `${VALUE}/other`,
            "a made up/ vermilion lantern",
            `${TEXT_DIGEST.slice(0, 2)}/${digestName}`,
            `zz/${digestName}`,
        ])
            writeFileSync(join(root, file), "");
        const server = createServer().listen(join(root, `${VALUE}.sock`));
        try {
            expect((await scanned()).places).toEqual(PLACES.names);
            symlinkSync("5e", join(root, "link"));
            await expect(scanned()).rejects.toThrow("link is a link");
            const leftOut = ["link", VALUE, `${VALUE}.sock`, `${VALUE}.txt`];
            // A path that is left out leaves no entry of its last name out that stands elsewhere.
            writeFileSync(join(root, "zz", `${VALUE}.txt`), "");
            const { places } = await scan(root, VALUE, [TEXT], { leftOut });
            expect(places).toEqual([PLACES.names[0], `zz/${VALUE}.txt: name: value`]);
        } finally {
            server.close();
        }
    });

    it.each([
        'payload BLOB, "" TEXT',
        '"" TEXT, payload BLOB',
        'payload BLOB, "" TEXT, last TEXT',
    ])("reads each column of a table in which one has no name: %s", async (columns) => {
        const store = openStore(`CREATE TABLE pending(${columns})`);
        store
            .query('INSERT INTO pending(payload, "") VALUES (?1, ?2)')
            .run(deflateRawSync(TEXT), `the nameless one holds ${VALUE}`);
        store.close();
        expect((await scanned()).places).toEqual([
            "store: bytes: value",
            "store: cell pending.: value",
            ...PLACES.deflated,
        ]);
    });

    it("finds a value outside a longer text that holds it, in each form, row and page", async () => {
        const longer = `row four was ${VALUE}`;
        const within = new Map([[VALUE, longer]]);
        const scanning = () => scan(root, VALUE, [], { within });
        const store = openStore("PRAGMA page_size = 4096", "CREATE TABLE tags(text TEXT)");
        const put = (text: string) => store.query("INSERT INTO tags VALUES (?1)").run(text);
        // An overflow page begins at the value, for one behind a number that ends in a space's byte, and at each place ahead.
        const putCut = () => {
            for (let n = 0; n < 40; n += 1)
                put(`${"a".repeat(4_564 + Math.max(0, n - 27))}${longer}`.padEnd(12_761, "a"));
        };
        const write = (text: string) => {
            writeFileSync(join(root, "cache.db"), text);
            writeFileSync(join(root, "utf16"), Buffer.from(text, "utf16le"));
            writeFileSync(join(root, "hex"), Buffer.from(text).toString("hex"));
            for (const ahead of ["", "x", "xy"]) {
                const coded = Buffer.from(`${ahead}${text}!`).toString("base64");
                writeFileSync(join(root, `64${ahead}`), coded);
            }
        };
        write(longer);
        // An overflow page begins with the value, and no page ends in what `longer` has ahead of it.
        put(longer.padEnd(4_200, "c"));
        put(`${"b".repeat(4_577)}${VALUE}`.padEnd(8_669, "b"));
        store.run("PRAGMA secure_delete = OFF");
        store.run("DELETE FROM tags WHERE text LIKE 'b%'");
        expect((await scanning()).places).toEqual(["store: bytes: value"]);
        store.run("VACUUM");
        putCut();
        expect(await scanning()).toEqual(NONE);
        store.run("PRAGMA journal_mode = WAL");
        store.run("PRAGMA wal_autocheckpoint = 0");
        putCut();
        expect(await scanning()).toEqual(NONE);
        put(`row nine was ${VALUE}`);
        write(`${longer}, and row nine ${VALUE}`);
        const places = ["cache.db: bytes", "store-wal: bytes", "store: cell tags.text"];
        const base64 = ["64", "64x", "64xy"].map((name) => `${name}: bytes: value as base64`);
        const further = [...base64, "hex: bytes: value as hex", "utf16: bytes: value as UTF-16"];
        const found = { places: places.map((at) => `${at}: value`), further, exempt: [] };
        expect(await scanning()).toEqual(found);
        store.run("PRAGMA wal_checkpoint(TRUNCATE)");
        expect((await scanning()).places).toContain("store: bytes: value");
        store.close();
    });

    it.each([
        "DELETE",
        "WAL",
    ])("leaves this process the locks of its own open store, mode %s", async (mode) => {
        const store = openStore(`PRAGMA journal_mode = ${mode}`, "CREATE TABLE held(text TEXT)");
        // Another process, since SQLite itself keeps two connections of one apart.
        const write = `
            const { Database } = require("bun:sqlite");
            const store = new Database(${JSON.stringify(join(root, "store"))});
            try { store.run("BEGIN IMMEDIATE"); console.log("began"); }
            catch (error) { console.log(error.code); }`;
        const other = () => Bun.spawnSync([process.execPath, "-e", write]).stdout.toString().trim();
        store.run("BEGIN IMMEDIATE");
        store.run(`INSERT INTO held VALUES ('${VALUE}')`);
        expect(other()).toBe("SQLITE_BUSY");
        // `scanned` reads the files itself as well, and so gives the locks up.
        expect(await scan(root, VALUE, [])).toEqual(NONE);
        expect(other()).toBe("SQLITE_BUSY");
        store.run("COMMIT");
        expect(other()).toBe("began");
        const { places } = await scan(root, VALUE, []);
        expect(places).toContain("store: cell held.text: value");
        store.close();
    });

    it("reads names that are no UTF-8 by their bytes, and spells two of them apart", async () => {
        const named = (...bytes: number[]) =>
            Buffer.concat([Buffer.from(`${root}/`), Buffer.from(bytes)]);
        writeFileSync(named(...Buffer.from(VALUE_DIGEST, "hex")), "");
        writeFileSync(named(0x61, 0xff), VALUE);
        writeFileSync(named(0x61, 0xfe), VALUE);
        for (const name of ["a\ufffd", "a\\xff"]) writeFileSync(join(root, name), VALUE);
        writeFileSync(join(root, "é"), VALUE);
        const { places } = await scan(root, VALUE, [], { leftOut: ["é"] });
        expect(places.filter((place) => place.endsWith(": raw digest"))).toHaveLength(1);
        expect(places.filter((place) => place.endsWith(": value"))).toEqual([
            "a\\\\xff: bytes: value",
            "a\\xfe: bytes: value",
            "a\\xff: bytes: value",
            "a\ufffd: bytes: value",
        ]);
    });

    it("searches the texts that it is given beside the files", async () => {
        writeFileSync(join(root, "own"), TEXT);
        openStore("CREATE TABLE held(text TEXT)", `INSERT INTO held VALUES ('${TEXT}')`).close();
        const records = ({ bytes, store }: Held) =>
            [
                ["the file", bytes("own").toString()],
                [
                    "the store",
                    store("store", (db) => String(db.query("SELECT * FROM held").values())),
                ],
            ] as const;
        const isExempt = (path: string) => path === "own" || path === "store";
        expect(await scan(root, VALUE, [], { records, isExempt })).toEqual({
            places: ["the file: record: value", "the store: record: value"],
            further: [],
            exempt: ["own: bytes: value", "store: bytes: value", "store: cell held.text: value"],
        });
        const gone = ({ bytes }: Held) => [["none", bytes("gone").toString()]] as const;
        const scanning = scan(root, VALUE, [], { records: gone });
        await expect(scanning).rejects.toThrow("no file stands at gone");
    });

    it("finds a value behind a null byte in a file and in a cell", async () => {
        writeFileSync(join(root, "log"), `ahead\0${VALUE}\0behind`);
        const store = openStore("CREATE TABLE tags(text TEXT)");
        store.query("INSERT INTO tags VALUES (?1)").run(`ahead\0${VALUE}`);
        store.close();
        expect((await scanned()).places).toEqual([
            "log: bytes: value",
            "store: bytes: value",
            "store: cell tags.text: value",
        ]);
    });

    it.each([
        [1, "log", 2],
        [Number.POSITIVE_INFINITY, undefined, 3],
    ])("reads the files again where one changes under %p of its passes, and fails where it does under each", async (changes, found, reads) => {
        writeFileSync(join(root, "log"), VALUE);
        let count = 0;
        const read = (file: Buffer) => {
            count += 1;
            const bytes = readFileSync(file);
            if (count <= changes) appendFileSync(file, "a");
            return bytes;
        };
        const scanning = scan(root, VALUE, [], { read });
        if (found) expect((await scanning).places).toEqual([`${found}: bytes: value`]);
        else await expect(scanning).rejects.toThrow("changed under each of three passes");
        expect(count).toBe(reads);
    });

    it("reads the files again where two took each other's name, with equal lengths and times", async () => {
        for (const [name, text] of [
            ["a", "b".repeat(VALUE.length)],
            ["b", VALUE],
        ] as const) {
            writeFileSync(join(root, name), text);
            utimesSync(join(root, name), 1, 1);
        }
        let count = 0;
        const read = (file: Buffer) => {
            const bytes = readFileSync(file);
            count += 1;
            if (count === 1)
                for (const [from, to] of [
                    ["a", "c"],
                    ["b", "a"],
                    ["c", "b"],
                ] as const)
                    renameSync(join(root, from), join(root, to));
            return bytes;
        };
        expect((await scan(root, VALUE, [], { read })).places).toEqual(["a: bytes: value"]);
        expect(count).toBe(4);
    });

    it("reads the files again where a directory took another name", async () => {
        writeFileSync(join(root, "log"), "");
        mkdirSync(join(root, "before"));
        let count = 0;
        const read = (file: Buffer) => {
            count += 1;
            if (count === 1) renameSync(join(root, "before"), join(root, VALUE));
            return readFileSync(file);
        };
        const { places } = await scan(root, VALUE, [], { read });
        expect(places).toEqual([`${VALUE}: name: value`]);
        expect(count).toBe(2);
    });

    it("reads the files again where one was gone, and where a checkpoint came behind the first read of a store", async () => {
        const store = openStore("CREATE TABLE settled(text TEXT)");
        store.query("INSERT INTO settled VALUES (?1)").run(VALUE);
        store.close();
        for (const [first, reads] of [
            [() => readFileSync(join(root, "gone")), 3],
            [
                () =>
                    Buffer.concat([
                        readFileSync(join(root, "store")).subarray(0, 100),
                        Buffer.alloc(9),
                    ]),
                4,
            ],
        ] as const) {
            let count = 0;
            const read = (file: Buffer) => {
                count += 1;
                return count === 1 ? first() : readFileSync(file);
            };
            const { places } = await scan(root, VALUE, [], { read });
            expect(places).toEqual(["store: bytes: value", "store: cell settled.text: value"]);
            expect(count).toBe(reads);
        }
    });

    it("reads a log twice with its store, and refuses one that stands beside none", async () => {
        const store = openStore("PRAGMA journal_mode = WAL", "PRAGMA wal_autocheckpoint = 0");
        store.run("CREATE TABLE pending(payload BLOB)");
        store.query("INSERT INTO pending VALUES (?1)").run(deflateRawSync(TEXT));
        let isTorn = true;
        const read = (file: Buffer) => {
            const bytes = readFileSync(file);
            if (!file.toString().endsWith("-wal") || !isTorn) return bytes;
            isTorn = false;
            return Buffer.concat([bytes.subarray(0, 32), Buffer.alloc(bytes.length - 32)]);
        };
        expect((await scan(root, VALUE, [], { read })).places).toEqual(PLACES.deflated);
        // Its first bytes are no store's any more, and the log holds the page that they are on.
        const damaged = (file: Buffer) => {
            const bytes = readFileSync(file);
            return file.toString().endsWith("/store") ? bytes.fill(0, 0, 16) : bytes;
        };
        const scanning = scan(root, VALUE, [], { read: damaged });
        await expect(scanning).rejects.toThrow("the log store-wal stands beside no store");
        store.close();
        rmSync(join(root, "store-wal"), { force: true });
        mkdirSync(join(root, "store-wal"));
        await expect(scanned()).rejects.toThrow("what stands at its -wal is no file");
    });

    it("searches for several values in one reading, a wide table's last column and a text's own bytes", async () => {
        const columns = Array.from({ length: 1_100 }, (_, n) => `c${n}`);
        const store = openStore('PRAGMA encoding = "UTF-16be"', `CREATE TABLE wide(${columns})`);
        // A UTF-16 text whose own bytes are the digest's, split across two pages.
        const long = `${"0061".repeat(3_000)}${VALUE_DIGEST}${"0061".repeat(1_990)}`;
        store.run(`INSERT INTO wide(c0, c1099) VALUES (CAST(x'${long}' AS TEXT), '${OTHER}')`);
        store.close();
        let count = 0;
        const read = (file: Buffer) => {
            count += 1;
            return readFileSync(file);
        };
        const inner = join(root, "inner");
        mkdirSync(inner);
        const found = await scanEach(`${inner}/..`, [[VALUE], ["to the gate"]], { read });
        expect(found.map(({ places }) => places)).toEqual([
            ["store: cell wide.c0: raw digest", "store: cell wide.c1099: value"],
            ["store: cell wide.c1099: value"],
        ]);
        expect(count).toBe(2);
        await expect(scan("/", VALUE, [])).rejects.toThrow("no directory beside it");
    });

    it("finds in a large file what it holds, also once it knows what the file lacks", async () => {
        const large = Buffer.alloc(16 * 1024 * 1024 + 99);
        large.write(TEXT, large.length - 80);
        writeFileSync(join(root, "program"), large);
        for (const [value, places] of [
            [OTHER, []],
            [VALUE, ["program: bytes: value"]],
            [OTHER, []],
            [VALUE, ["program: bytes: value"]],
        ] as const)
            expect((await scan(root, value, [])).places).toEqual([...places]);
        large.write(OTHER, 7);
        writeFileSync(join(root, "program"), large);
        expect((await scan(root, OTHER, [])).places).toEqual(["program: bytes: value"]);
    });

    it("finds the further forms in a group of their own", async () => {
        const quoted = 'a made up "vermilion" lantern';
        const sent = `the log says ${quoted}`;
        const hash = (algorithm: string, text: string) =>
            new Bun.CryptoHasher(algorithm as "sha1").update(text).digest("hex");
        const written: Record<string, string | Uint8Array> = {
            utf16: Buffer.from(sent, "utf16le"),
            hex: Buffer.from(sent).toString("hex"),
            json: JSON.stringify({ sent }),
            base64_0: Buffer.from(`xyz${quoted}!`).toString("base64"),
            base64_1: Buffer.from(`xyzx${quoted}!!`).toString("base64"),
            base64_2: Buffer.from(`xyzxy${quoted}`).toString("base64"),
            line: hash("sha256", `${sent}\n`),
            spelled: hash("md5", JSON.stringify(sent)),
            sha1: hash("sha1", sent),
        };
        for (const [name, text] of Object.entries(written)) writeFileSync(join(root, name), text);
        const found = await scan(root, quoted, [sent]);
        expect(found).toMatchObject({
            places: [],
            further: [
                "base64_0: bytes: value as base64",
                "base64_1: bytes: value as base64",
                "base64_2: bytes: value as base64",
                "hex: bytes: value as hex",
                "json: bytes: value as JSON",
                "line: bytes: hex digest, sha256 of a text with a line end",
                "sha1: bytes: hex digest, sha1 of a text",
                "spelled: bytes: hex digest, md5 of a text as JSON",
                "utf16: bytes: value as UTF-16",
            ],
        });
        // A run lists each form by the name that a place ends with, also the one that differs by an escape alone.
        for (const place of found.further) expect(FORMS).toContain(place.split(": ")[2]);
    });

    it("takes no base64 for the value's that differs in the bits beside it", async () => {
        const written = (text: string) =>
            writeFileSync(join(root, "log"), Buffer.from(text).toString("base64"));
        written("abcde");
        expect((await scan(root, "abcde", [])).further).toEqual(["log: bytes: value as base64"]);
        for (const near of ["abcdf", "x!bcde", "xx!bcde"]) {
            written(near);
            expect(await scan(root, "abcde", [])).toEqual(NONE);
        }
        // The value's own base64 is found behind one that is near.
        written("x!bcde");
        appendFileSync(join(root, "log"), `\n${Buffer.from("xabcde").toString("base64")}`);
        expect((await scan(root, "abcde", [])).further).toEqual(["log: bytes: value as base64"]);
        await expect(scan(root, "a", [])).rejects.toThrow("needs two bytes");
        // The name of an artifact that is 64 characters of the trimmed base64, and not the value's.
        mkdirSync(join(root, "93"));
        const value = `ow${"wow".repeat(15)}wo`;
        const trimmed = Buffer.from(`\0${value}`).toString("base64").slice(2, 66);
        expect(trimmed.slice(0, 2)).toBe("93");
        writeFileSync(join(root, "93", trimmed.slice(2)), "");
        expect(await scan(root, value, [])).toEqual(NONE);
    });
});
