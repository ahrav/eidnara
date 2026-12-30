/**
 * The tests of the scan, on stores and directories that each test writes. The planted value is made up and stands in no
 * message of anyone. They hold each case of the daemon's own scan, in `crates/daemon/tests/portable_isolation/scan.rs`.
 */

import { Database } from "bun:sqlite";
import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import {
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { deflateRawSync } from "node:zlib";
import { INFLATED_BOUND, lineOf, type Place, scan as scanAll } from "./retention-scan";

const VALUE = "a made up vermilion lantern";
const TEXT = "the harbor log says a made up vermilion lantern hangs by the gate";
const OTHER = "bring a made up vermilion lantern to the gate";

/** `printf '%s' "$VALUE" | sha256sum`, and the same of `TEXT` and `OTHER`. */
const VALUE_DIGEST = "2a25bf17ff4f0e0df85ad0f22e0b15c27cc0083638f0b72adfb02356e40fd2dd";
const TEXT_DIGEST = "5e52c818a91ea005f37f353809c6d74b818b56043ad9b0e1b96895cf335e444b";
const OTHER_DIGEST = "6c4db192b6998428b7910f1f0140634a76c1cad8439f69d706badb1dc0088067";

/** `TEXT` as the memory store's encoder deflates it: `flate2` 1.1.10 at `Compression::fast()`, as in `compress_bytes`. */
const DEFLATED_TEXT =
    "15cb410ec0200804c0afecd7d694a8094203b489bf6fbdcfd4100c46f3807a47722788c54bf0dc7825d6d4e906a59584fdd67aa26d9cd859f201";

/** The places that the scan finds, by the test that plants them: `PLACES` of the daemon's test, line by line. */
const PLACES: Record<number, string[]> = {
    1: ["store: inflated cell pending.payload: value"],
    2: [
        "store: bytes: hex digest",
        "store: bytes: raw digest",
        "store: cell cited.other_hex: hex digest",
        "store: cell cited.text_hex: hex digest",
        "store: cell cited.text_raw: raw digest",
        "store: cell cited.value_hex: hex digest",
        "store: cell cited.value_raw: raw digest",
    ],
    3: ["store: cell fresh.text: value", "store: cell settled.text: value"],
    4: [
        "5e/52c818a91ea005f37f353809c6d74b818b56043ad9b0e1b96895cf335e444b: name: hex digest",
        "a made up vermilion lantern.sock: name: value",
        "a made up vermilion lantern.txt: name: value",
        "a made up vermilion lantern: name: value",
    ],
    5: ['store: cell a "b".text: value', "store: cell sqlite_master.sql: value"],
};

/** An entry of a tree: its path, its length and the time of its write, and a file's bytes. */
const treeOf = (root: string) =>
    readdirSync(root, { recursive: true, encoding: "utf8" })
        .sort()
        .map((name) => {
            const stat = lstatSync(join(root, name), { bigint: true });
            const bytes = stat.isFile() ? readFileSync(join(root, name)).toString("base64") : null;
            return [name, stat.size, stat.mtimeNs, bytes] as const;
        });

describe("the scan for a planted value", () => {
    let own: string;
    let root: string;

    beforeEach(() => {
        own = mkdtempSync(join(tmpdir(), "retention-scan-"));
        root = join(own, "root");
        mkdirSync(root);
    });
    afterEach(() => rmSync(own, { recursive: true, force: true }));

    /** A store whose name does not say what it is, as the memory store's `store.db` does not. */
    const openStore = () => new Database(join(root, "store"));

    /** The scan for one value, sent in `texts`. */
    async function scan(value: string, texts: string[], options?: Parameters<typeof scanAll>[2]) {
        const [found] = await scanAll(root, [[value, texts]], options);
        return found as NonNullable<typeof found>;
    }

    /** The scan for `VALUE`, sent in `TEXT` and `OTHER`, which leaves every entry as it stood and no copy behind. */
    async function scanned(): Promise<{ places: string[]; further: string[] }> {
        const before = treeOf(root);
        const { places, further } = await scan(VALUE, [TEXT, OTHER]);
        expect(treeOf(root)).toEqual(before);
        expect(readdirSync(own)).toEqual(["root"]);
        const lines = (found: readonly Place[]) => found.map(lineOf);
        return { places: lines(places), further: lines(further) };
    }

    it("finds a value in a deflated cell, whole or cut short, and fails past the bound", async () => {
        const store = openStore();
        store.exec("PRAGMA journal_mode = WAL; CREATE TABLE pending(payload BLOB)");
        const put = (payload: Uint8Array) =>
            store.query("INSERT INTO pending VALUES (?)").run(payload);
        const whole = Buffer.from(DEFLATED_TEXT, "hex");
        put(whole.subarray(0, -4));
        expect((await scanned()).places).toEqual(PLACES[1]);
        store.exec("DELETE FROM pending");
        put(whole);
        put(deflateRawSync("a".repeat(INFLATED_BOUND)));
        expect((await scanned()).places).toEqual(PLACES[1]);
        put(deflateRawSync("a".repeat(INFLATED_BOUND + 1)));
        await expect(scan(VALUE, [])).rejects.toThrow(
            "the store store: the cell pending.payload inflates past 2097152 bytes",
        );
        store.exec("DELETE FROM pending WHERE rowid = 3");
        store.close();
        expect((await scanned()).places).toEqual(PLACES[1]);
    });

    it("finds the digest of a carrying text, and fails on a store beside the journal of a write half done", async () => {
        const store = openStore();
        store.exec(
            `CREATE TABLE cited(text_hex TEXT, text_raw BLOB, value_hex TEXT, value_raw BLOB, other_hex TEXT);
             INSERT INTO cited VALUES ('sha256:${TEXT_DIGEST}', unhex('${TEXT_DIGEST}'),
                 'sha256:${VALUE_DIGEST}', unhex('${VALUE_DIGEST}'), 'sha256:${OTHER_DIGEST}')`,
        );
        store.close();
        expect((await scanned()).places).toEqual(PLACES[2]);
        writeFileSync(join(root, "store-journal"), "a journal");
        await expect(scan(VALUE, [])).rejects.toThrow(/^the store store: /);
    });

    /**
     * The value stands across the end of the first overflow page of each long text: in a page of 4,096 bytes the text's
     * first 485 stand beside the row, and an overflow page takes 4,092. The second text's row stands in the log alone.
     */
    it("finds a value that only a cell shows, also one in the log alone", async () => {
        const store = openStore();
        const long = (first: string) => `${first.padEnd(4_567, "a")}${VALUE}${"a".repeat(4_075)}`;
        store.exec("PRAGMA page_size = 4096; CREATE TABLE settled(text TEXT)");
        store.query("INSERT INTO settled VALUES (?)").run(long(""));
        store.exec(
            "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0; CREATE TABLE fresh(text TEXT)",
        );
        store.query("INSERT INTO fresh VALUES (?)").run(long("in the log alone"));
        const holds = (file: string, text: string) => readFileSync(join(root, file)).includes(text);
        expect([
            holds("store", "in the log alone"),
            holds("store-wal", "in the log alone"),
        ]).toEqual([false, true]);
        expect([holds("store", VALUE), holds("store-wal", VALUE)]).toEqual([false, false]);
        expect((await scanned()).places).toEqual(PLACES[3]);

        // A checkpoint behind the store's first read leaves its length and the time of its last write.
        let reads = 0;
        const { places } = await scan(VALUE, [], {
            read: (path) => {
                const bytes = readFileSync(path);
                if (path.endsWith("/store") && reads++ === 0) bytes.fill(0, 100);
                return bytes;
            },
        });
        expect(places.map(lineOf)).toEqual(PLACES[3]);
        expect(reads).toBe(4);
        store.close();
    });

    /** The cases of `a_search_that_lost_a_file_is_made_again_and_fails_at_the_third` of the daemon's own tests. */
    describe("beside a process that writes", () => {
        // Two texts of one length.
        const [needle, other] = ["a file that holds the needle", "a file that holds other text"];
        const at = (name: string) => join(root, name);
        /** The files that hold the needle where `change` runs ahead of the first read of `listed`, or of each. */
        async function held(change: (path: string) => void): Promise<string[]> {
            writeFileSync(at("listed"), other);
            const read = (path: string) => {
                if (path === at("listed")) change(path);
                return readFileSync(path);
            };
            return (await scan("needle", [], { read })).places.map(({ file }) => file);
        }
        const once = (change: (path: string) => void) => {
            let isDone = false;
            return (path: string) => {
                if (!isDone) change(path);
                isDone = true;
            };
        };

        it.each([
            ["stays", false],
            ["goes", true],
        ])("finds a file that came during the read, where the one that it reads %s", async (_, goes) => {
            writeFileSync(at("ahead"), needle);
            const change = once((path) => {
                writeFileSync(at("new"), needle);
                if (goes) rmSync(path);
            });
            expect(await held(change)).toEqual(["ahead", "new"]);
        });

        it.each([
            ["length", needle, false],
            ["time", "the needle", true],
        ])("reads a file again that keeps its %s behind a write", async (_, text, keepsItsTime) => {
            const date = () => utimesSync(at("ahead"), 1, 1);
            writeFileSync(at("ahead"), other);
            date();
            const change = once(() => {
                writeFileSync(at("ahead"), text);
                if (keepsItsTime) date();
            });
            expect(await held(change)).toEqual(["ahead"]);
        });

        it("reads a file that is still being written once it rests", async () => {
            let began: number | undefined;
            let writes = 1;
            const change = () => {
                began ??= performance.now();
                if (performance.now() - began < 200)
                    writeFileSync(at("ahead"), needle.repeat(++writes));
            };
            expect(await held(change)).toEqual(["ahead"]);
        });

        it("reads a store again that was gone at its second read", async () => {
            const store = openStore();
            store.exec("CREATE TABLE kept(text TEXT); INSERT INTO kept VALUES ('the needle')");
            store.close();
            let reads = 0;
            const { places } = await scan("needle", [], {
                read: (path) => {
                    reads += 1;
                    if (reads === 2) throw Object.assign(new Error("gone"), { code: "ENOENT" });
                    return readFileSync(path);
                },
            });
            expect(places.map(lineOf)).toContain("store: cell kept.text: value");
        });

        it("fails where the third pass still loses a file, and at once where one cannot be read", async () => {
            writeFileSync(at("listed"), other);
            for (const [code, passes, reason] of [
                ["ENOENT", 3, "the files changed under each of three passes"],
                ["EACCES", 1, "refused"],
            ] as const) {
                let reads = 0;
                const failing = scan("needle", [], {
                    read: () => {
                        reads += 1;
                        throw Object.assign(new Error("refused"), { code });
                    },
                });
                await expect(failing).rejects.toThrow(reason);
                expect(reads).toBe(passes);
            }
        });
    });

    it("finds a value in a file's name, and an artifact's digest in two, and fails on a link or a name that is no text", async () => {
        writeFileSync(join(root, `${VALUE}.txt`), "");
        const socket = Bun.listen({
            unix: join(root, `${VALUE}.sock`),
            socket: { data: () => undefined },
        });
        mkdirSync(join(root, VALUE));
        writeFileSync(join(root, VALUE, "other"), "");
        mkdirSync(join(root, "a made up"));
        writeFileSync(join(root, "a made up", " vermilion lantern"), "");
        for (const directory of [TEXT_DIGEST.slice(0, 2), "zz"]) {
            mkdirSync(join(root, directory));
            writeFileSync(join(root, directory, TEXT_DIGEST.slice(2)), "");
        }
        expect((await scanned()).places).toEqual(PLACES[4]);
        // The root as another spelling of it: a place in a name alone shows where the path is cut.
        for (const spelled of [`${root}/`, relative(process.cwd(), root)]) {
            const [found] = await scanAll(spelled, [[VALUE, [TEXT, OTHER]]]);
            expect(found?.places.map(lineOf)).toEqual(PLACES[4]);
        }
        symlinkSync("5e", join(root, "link"));
        await expect(scan(VALUE, [])).rejects.toThrow("/link is a link");
        // One that the caller made is not followed.
        const { places } = await scan(VALUE, [TEXT], { links: [join(root, "link")] });
        expect(places.map(lineOf)).toEqual(PLACES[4]);
        socket.stop(true);
        rmSync(join(root, "link"));
        const unreadable = Buffer.concat([
            Buffer.from(`${root}/`),
            Buffer.from(VALUE_DIGEST, "hex"),
        ]);
        writeFileSync(unreadable, "");
        await expect(scan(VALUE, [])).rejects.toThrow("has a name that is no UTF-8");
    });

    it("reads the schema, a table of any name and a number, and fails on a table that it cannot read", async () => {
        const store = openStore();
        store.exec(
            `PRAGMA encoding = "UTF-16le";
             CREATE TABLE "a ""b"""(text TEXT DEFAULT '${VALUE}', number REAL, whole INTEGER);
             INSERT INTO "a ""b"""(number, whole) VALUES (2, 4077);
             INSERT INTO "a ""b"""(text) VALUES ('behind a null byte ' || char(0) || 'an umber kettle');`,
        );
        const { places, further } = await scanned();
        expect(places).toEqual(PLACES[5]);
        expect(further).toEqual(["store: bytes: UTF-16 value"]);
        for (const [held, column] of [
            ["2.0", "number"],
            ["4077", "whole"],
            ["an umber kettle", "text"],
        ] as const)
            expect((await scan(held, [])).places.map(lineOf)).toEqual([
                `store: cell a "b".${column}: value`,
            ]);
        // A module that no build has: SQLite makes no such table, so its name is changed in the file.
        store.exec("CREATE VIRTUAL TABLE ghost USING fts5(text)");
        store.close();
        const file = join(root, "store");
        const [known, absent] = ["USING fts5(", "USING none("].map((sql) =>
            Buffer.from(sql, "utf16le"),
        );
        const bytes = readFileSync(file);
        bytes.set(absent as Buffer, bytes.indexOf(known as Buffer));
        writeFileSync(file, bytes);
        await expect(scan(VALUE, [])).rejects.toThrow("no such module: none");
    });

    /** The bytes are those that `base64`, `xxd`, `sha1sum`, `md5sum` and `sha256sum` give for the value and `TEXT`. */
    it("tells the further forms of a value apart from the places that the daemon's scan finds too", async () => {
        const plant = (name: string, text: string | Buffer) =>
            writeFileSync(join(root, name), text);
        plant("base64-0", "YSBtYWRlIHVwIHZlcm1pbGlvbiBsYW50ZXJuIGFuZCBvbg==");
        plant("base64-1", "eGEgbWFkZSB1cCB2ZXJtaWxpb24gbGFudGVybiBhbmQgb24=");
        plant("base64-2", "eHlhIG1hZGUgdXAgdmVybWlsaW9uIGxhbnRlcm4gYW5kIG9u");
        plant("hex", "61206d616465207570207665726d696c696f6e206c616e7465726e");
        plant("md5", "45f1461d1f477b50de5cf3dfc7cfa1fb");
        plant("md5-raw", Buffer.from("1ceccf261aae5ff56a716c520ae7117b", "hex"));
        plant("sha1-hex", "1f96ef79b47c5eb70dc71b248291bdc27ca132fb");
        plant("sha1", Buffer.from("0103fd3d71e3e45ae924a408f5b528d12fc53efa", "hex"));
        plant("sha256-line", "526d49b466234c2301753076052661a4457c8659a7ee2b3338ac4f8349e8dd2f");
        plant("sha256-json", "b34e422c03e45cea7e351b8be732726265089a715324954fd81d13c84599c1b8");
        plant("another", "a made up vermilion lamp, and no digest of the lantern");
        expect(await scanned()).toEqual({
            places: [],
            further: [
                "base64-0: bytes: base64 value",
                "base64-1: bytes: base64 value",
                "base64-2: bytes: base64 value",
                "hex: bytes: hex value",
                "md5-raw: bytes: raw MD5",
                "md5: bytes: hex MD5",
                "sha1-hex: bytes: hex SHA-1",
                "sha1: bytes: raw SHA-1",
                "sha256-json: bytes: hex SHA-256",
                "sha256-line: bytes: hex SHA-256",
            ],
        });
        // The alphabet for addresses, by the value whose base64 is `Pj4+Pz8/`.
        plant("address", "Pj4-Pz8_");
        const both = await scanAll(root, [
            [VALUE, [TEXT, OTHER]],
            [">>>???", []],
        ]);
        expect(both.map(({ further }) => further.length)).toEqual([10, 1]);
        expect(both[1]?.further.map(lineOf)).toEqual(["address: bytes: base64 value"]);
    });

    it("takes base64 for the value only where it decodes to all of it", async () => {
        // `printf 'xq made up vermilion lantern and on' | base64`: the value but for four bits of its first byte.
        writeFileSync(join(root, "near"), "eHEgbWFkZSB1cCB2ZXJtaWxpb24gbGFudGVybiBhbmQgb24=");
        expect(await scanned()).toEqual({ places: [], further: [] });
        // A value of one byte: `printf '>' | base64`.
        writeFileSync(join(root, "one"), "Pg==");
        expect((await scan(">", [])).further.map(lineOf)).toEqual(["one: bytes: base64 value"]);
    });

    it("reads a text cell's bytes that are no text, and the cells beside a column without a name", async () => {
        const store = openStore();
        store.exec(
            `PRAGMA page_size = 4096; CREATE TABLE raw(text TEXT);
             CREATE TABLE wide(first BLOB, "" BLOB, last TEXT)`,
        );
        // The digest stands across the end of the first overflow page, so the file's bytes do not hold it whole.
        const digest = Buffer.from(VALUE_DIGEST, "hex");
        const long = Buffer.concat([Buffer.alloc(4_567, "a"), digest, Buffer.alloc(4_075, "a")]);
        store.query("INSERT INTO raw VALUES (CAST(? AS TEXT))").run(long);
        const deflated = Buffer.from(DEFLATED_TEXT, "hex");
        store.query("INSERT INTO wide VALUES (?, ?, 'last')").run(deflated, deflated);
        store.close();
        expect((await scanned()).places).toEqual([
            "store: cell raw.text: raw digest",
            "store: inflated cell wide.: value",
            "store: inflated cell wide.first: value",
        ]);
    });

    it("finds a value that JSON escapes, once or within a JSON text again", async () => {
        writeFileSync(join(root, "once"), String.raw`{"said":"a \"made up\" lantern"}`);
        writeFileSync(join(root, "twice"), String.raw`"{\"said\":\"a \\\"made up\\\" lantern\"}"`);
        const { places, further } = await scan('a "made up" lantern', []);
        expect([places, further.map(lineOf)]).toEqual([
            [],
            ["once: bytes: JSON-escaped value", "twice: bytes: JSON-escaped value"],
        ]);
    });
});
