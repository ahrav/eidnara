import { describe, expect, test } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    readSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { z } from "zod";
import { userConfigFields } from "./config-paths";
import {
    DAEMON_ONLY_SETTINGS,
    pastedTextReadingOf,
    readingAt,
    readingUnder,
    readPastedTextReading,
} from "./pasted-text-reading";
import { EidnaraConfigSchema } from "./schema/eidnara";

const OPT_OUT = '{ "memory": { "pasted_text": { "enabled": false } } }';

describe("pastedTextReadingOf", () => {
    test("reads every document of the table it shares with the daemon's reader as the table says", () => {
        const table = JSON.parse(
            readFileSync(
                join(import.meta.dir, "__fixtures__", "pasted-text-readings.json"),
                "utf8",
            ),
        ) as { rows: { document: string; reading: string; why: string }[] };
        expect(table.rows.length).toBeGreaterThanOrEqual(90);
        for (const row of table.rows) {
            expect([row.document, pastedTextReadingOf(row.document)]).toEqual([
                row.document,
                row.reading,
            ]);
        }
    });

    test("reads only a clean false of the key as the user's opt-out, and every other doubt as off", () => {
        const rows: [string, string][] = [
            ["{}", "on"],
            ['{ "memory": { "pasted_text": { "enabled": true } } }', "on"],
            [OPT_OUT, "opted_out"],
            [
                '// opted out\n{ "memory": { "enabled": false, "pasted_text": { "enabled": false } } }',
                "opted_out",
            ],
            ['{ "memory": { "pasted_text": { "enabled": "false" } } }', "off"],
            ['{ "memory": { "pasted_text": { "enabled": false, "enabled": false } } }', "off"],
            ['{ "memory": { "pasted_text": { "enabled": false, "why": 1 } } }', "off"],
            ['{ "memory": { "pasted_txt": { "enabled": false } } }', "off"],
            ['{ "pasted_text_enabled": false }', "off"],
            ['{ "memory": { "pastedText": false } }', "off"],
            ['{ "memory": { "enabled": false } }', "off"],
            ['{ "{env:MEMORY}": { "pasted_text": { "enabled": false } } }', "off"],
            ['{ "compaction": { "enabled": "yes" } }', "off"],
            ['{ "memory": { "pasted_text": { "enabled": false } } ', "off"],
            ["[]", "off"],
            // A daemon setting the schema does not name, a removed key, a name the user chooses.
            ['{ "memory_classifier": { "inject_docs": true } }', "on"],
            ['{ "memory_classifier": { "inject_docz": true } }', "off"],
            ['{ "transform_mode": "rust" }', "on"],
            ['{ "command": { "my-pasted-text-helper": { "template": "go" } } }', "on"],
            ['{ "command": { "deploy": { "template": "go", "pasted_txt": false } } }', "off"],
            ['{ "memory": { "auto_search": { "enabled": false } } }', "on"],
        ];
        for (const [document, reading] of rows) {
            expect([document, pastedTextReadingOf(document)]).toEqual([document, reading]);
        }
    });

    test("names as daemon settings only pointers the plugins' schema does not reach", () => {
        const schema = z.toJSONSchema(EidnaraConfigSchema, { io: "input" }) as {
            properties?: Record<string, { properties?: Record<string, unknown> }>;
        };
        for (const pointer of DAEMON_ONLY_SETTINGS) {
            const [block, member] = pointer.slice(1).split("/");
            const reached =
                block !== undefined && member !== undefined
                    ? schema.properties?.[block]?.properties?.[member]
                    : undefined;
            expect([pointer, reached]).toEqual([pointer, undefined]);
        }
    });
});

/** The places of one base that is not written with a `..`. */
const at = (folded: string | undefined, variable: string | undefined) => ({
    folded,
    written: undefined,
    variable,
});

describe("readPastedTextReading", () => {
    test("reads the document under the base in this process's own view of the file system", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-reading-"));
        try {
            const base = join(dir, "eidnara", "eidnara");
            expect(readPastedTextReading(at(base, dir))).toBe("on");
            mkdirSync(join(dir, "eidnara"));
            expect(readPastedTextReading(at(base, dir))).toBe("on");
            // eidnara.json alone, then eidnara.jsonc beside it, which is read first.
            writeFileSync(`${base}.json`, OPT_OUT);
            expect(readPastedTextReading(at(base, dir))).toBe("opted_out");
            writeFileSync(`${base}.jsonc`, "{}");
            expect(readPastedTextReading(at(base, dir))).toBe("on");
            // A selected variable holding U+FFFD reads off though the document reads on.
            expect(readPastedTextReading(at(base, `${dir}/\uFFFD/..`))).toBe("off");
            // A name that is no regular file, and a link at the name.
            rmSync(`${base}.jsonc`);
            mkdirSync(`${base}.jsonc`);
            expect(readPastedTextReading(at(base, dir))).toBe("off");
            rmSync(`${base}.jsonc`, { recursive: true });
            writeFileSync(join(dir, "elsewhere.jsonc"), "{}");
            symlinkSync(join(dir, "elsewhere.jsonc"), `${base}.jsonc`);
            expect(readPastedTextReading(at(base, dir))).toBe("off");
            // A document that would read on, over the bound and at it.
            rmSync(`${base}.jsonc`);
            writeFileSync(`${base}.jsonc`, `{}${" ".repeat(1024 * 1024 - 1)}`);
            expect(readPastedTextReading(at(base, dir))).toBe("off");
            writeFileSync(`${base}.jsonc`, `{}${" ".repeat(1024 * 1024 - 2)}`);
            expect(readPastedTextReading(at(base, dir))).toBe("on");
            expect(readPastedTextReading(at(undefined, undefined))).toBe("on");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("reads off for a document not found behind a link whose target is gone", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-reading-"));
        try {
            const target = join(dir, "target");
            mkdirSync(target);
            writeFileSync(join(target, "eidnara.jsonc"), "{}");
            const xdg = join(dir, "xdg");
            mkdirSync(xdg);
            symlinkSync(target, join(xdg, "eidnara"));
            const base = join(xdg, "eidnara", "eidnara");
            expect(readPastedTextReading(at(base, xdg))).toBe("on");
            writeFileSync(join(target, "eidnara.jsonc"), OPT_OUT);
            expect(readPastedTextReading(at(base, xdg))).toBe("opted_out");
            rmSync(target, { recursive: true });
            expect(readPastedTextReading(at(base, xdg))).toBe("off");
            // A missing directory with no link on the way holds no document.
            expect(readPastedTextReading(at(join(dir, "missing", "eidnara", "eidnara"), dir))).toBe(
                "on",
            );
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("reads off when the last look for eidnara.jsonc meets a link whose target is gone", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-reading-"));
        try {
            const target = join(dir, "target");
            mkdirSync(target);
            const base = join(dir, "xdg", "eidnara", "eidnara");
            mkdirSync(join(dir, "xdg"));
            symlinkSync(target, join(dir, "xdg", "eidnara"));
            for (const [document, reading] of [
                ["{}", "on"],
                [OPT_OUT, "opted_out"],
            ] as const) {
                writeFileSync(join(target, "eidnara.json"), document);
                // The control: the link still resolves at the last look.
                expect(readingUnder(base)).toBe(reading);
                // The link's target goes after eidnara.json is read.
                const moved = join(dir, "moved");
                expect(
                    readingUnder(base, () => {
                        rmSync(moved, { recursive: true, force: true });
                        // Move the target away and back after the look, for the next row.
                        renameSync(target, moved);
                    }),
                ).toBe("off");
                renameSync(moved, target);
            }
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("reads off when a read returns another length than the size the open found", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-reading-"));
        try {
            const file = join(dir, "eidnara.jsonc");
            writeFileSync(file, "{}");
            expect(readingAt(file)).toBe("on");
            // One byte more than the file's size: a whitespace byte that keeps the text JSONC.
            const longer = (
                fd: number,
                buffer: Buffer,
                offset: number,
                length: number,
                position: number,
            ) => {
                const count = readSync(fd, buffer, offset, length, position);
                if (count === 0 && offset < buffer.length) {
                    buffer[offset] = 0x20;
                    return 1;
                }
                return count;
            };
            expect(readingAt(file, longer)).toBe("off");
            // One byte fewer.
            const shorter = (
                fd: number,
                buffer: Buffer,
                offset: number,
                length: number,
                position: number,
            ) => (offset === 0 ? readSync(fd, buffer, offset, Math.min(length, 1), position) : 0);
            expect(readingAt(file, shorter)).toBe("off");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("reads both places of a base written with a `..`, as the daemon does", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-reading-"));
        const saved = { xdg: process.env.XDG_CONFIG_HOME, home: process.env.HOME };
        try {
            // XDG_CONFIG_HOME is <dir>/link/.. with link -> <dir>/real/sub: the plugins fold it
            // to <dir>, and the file system resolves it to <dir>/real.
            mkdirSync(join(dir, "real", "sub"), { recursive: true });
            symlinkSync(join(dir, "real", "sub"), join(dir, "link"));
            mkdirSync(join(dir, "eidnara"));
            mkdirSync(join(dir, "real", "eidnara"));
            process.env.XDG_CONFIG_HOME = `${dir}/link/..`;
            const fields = () => userConfigFields();
            // Neither place holds a document.
            expect(fields()).toEqual({
                user_config_base: join(dir, "eidnara", "eidnara"),
                pasted_text_reading: "on",
            });
            // A clean false at the written place alone.
            writeFileSync(join(dir, "real", "eidnara", "eidnara.jsonc"), OPT_OUT);
            expect(fields().pasted_text_reading).toBe("opted_out");
            // The control: both places read on.
            writeFileSync(join(dir, "real", "eidnara", "eidnara.jsonc"), "{}");
            writeFileSync(join(dir, "eidnara", "eidnara.jsonc"), "{}");
            expect(fields().pasted_text_reading).toBe("on");
            // A clean false at the folded place.
            writeFileSync(join(dir, "eidnara", "eidnara.jsonc"), OPT_OUT);
            expect(fields().pasted_text_reading).toBe("opted_out");
        } finally {
            for (const [name, value] of [
                ["XDG_CONFIG_HOME", saved.xdg],
                ["HOME", saved.home],
            ] as const) {
                if (value === undefined) delete process.env[name];
                else process.env[name] = value;
            }
            rmSync(dir, { recursive: true, force: true });
        }
    });
});
