import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { z } from "zod";
import {
    DAEMON_ONLY_SETTINGS,
    pastedTextReadingOf,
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
            expect([row.why, pastedTextReadingOf(row.document)]).toEqual([row.why, row.reading]);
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

describe("readPastedTextReading", () => {
    test("reads the document under the base in this process's own view of the file system", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-reading-"));
        try {
            const base = join(dir, "eidnara", "eidnara");
            expect(readPastedTextReading(base, dir)).toBe("on");
            mkdirSync(join(dir, "eidnara"));
            expect(readPastedTextReading(base, dir)).toBe("on");
            // eidnara.json alone, then eidnara.jsonc beside it, which is read first.
            writeFileSync(`${base}.json`, OPT_OUT);
            expect(readPastedTextReading(base, dir)).toBe("opted_out");
            writeFileSync(`${base}.jsonc`, "{}");
            expect(readPastedTextReading(base, dir)).toBe("on");
            // A name that is no regular file, a link at the name, and a file over the bound.
            rmSync(`${base}.jsonc`);
            mkdirSync(`${base}.jsonc`);
            expect(readPastedTextReading(base, dir)).toBe("off");
            rmSync(`${base}.jsonc`, { recursive: true });
            writeFileSync(join(dir, "elsewhere.jsonc"), "{}");
            symlinkSync(join(dir, "elsewhere.jsonc"), `${base}.jsonc`);
            expect(readPastedTextReading(base, dir)).toBe("off");
            rmSync(`${base}.jsonc`);
            writeFileSync(`${base}.jsonc`, " ".repeat(1024 * 1024 + 1));
            expect(readPastedTextReading(base, dir)).toBe("off");
            // A variable holding U+FFFD, and no base at all.
            expect(readPastedTextReading(base, `${dir}/\uFFFD/..`)).toBe("off");
            expect(readPastedTextReading(undefined, undefined)).toBe("on");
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
            expect(readPastedTextReading(base, xdg)).toBe("on");
            writeFileSync(join(target, "eidnara.jsonc"), OPT_OUT);
            expect(readPastedTextReading(base, xdg)).toBe("opted_out");
            rmSync(target, { recursive: true });
            expect(readPastedTextReading(base, xdg)).toBe("off");
            // A missing directory with no link on the way holds no document.
            expect(readPastedTextReading(join(dir, "missing", "eidnara", "eidnara"), dir)).toBe(
                "on",
            );
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });
});
