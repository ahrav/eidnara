import { describe, expect, it, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import fs, {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { stringify } from "comment-json";

import {
    parseJsoncObject,
    readJsoncConfig,
    readJsoncConfigForUpdate,
    readJsoncLenient,
    writeEmptyUserConfig,
} from "./jsonc-config";

describe("writeEmptyUserConfig", () => {
    /** The one member of the file is the id that the published schema gives itself. */
    const written = {
        $schema: JSON.parse(
            readFileSync(join(import.meta.dir, "../../../../assets/eidnara.schema.json"), "utf-8"),
        ).$id,
    };

    it("creates the file and its directory, and leaves whatever stands at the path as it is", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-create-"));
        const created = join(directory, "config", "eidnara.jsonc");
        const saved = join(directory, "saved.jsonc");
        const link = join(directory, "link.jsonc");
        const target = join(directory, "target.jsonc");
        const settings = '{ "memory": { "enabled": false } } // mine\n';
        // An editor saved this one after doctor found no configuration.
        writeFileSync(saved, settings);
        symlinkSync(target, link);

        try {
            writeEmptyUserConfig(created);
            expect(JSON.parse(readFileSync(created, "utf-8"))).toEqual(written);
            expect(() => writeEmptyUserConfig(saved)).toThrow(saved);
            expect(readFileSync(saved, "utf-8")).toBe(settings);
            expect(() => writeEmptyUserConfig(link)).toThrow(link);
            expect(readlinkSync(link)).toBe(target);
            expect(existsSync(target)).toBe(false);
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("leaves nothing behind where the text cannot be written, and creates the file on the next call", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-create-"));
        const path = join(directory, "eidnara.jsonc");
        const script = `
            import { writeEmptyUserConfig } from ${JSON.stringify(join(import.meta.dir, "jsonc-config.ts"))};
            try {
                writeEmptyUserConfig(${JSON.stringify(path)});
            } catch (error) {
                console.log(error.code);
            }`;

        try {
            // A process that may open a file and may write no byte to it, as on a full disk.
            const printed = execFileSync(
                "sh",
                ["-c", 'trap "" XFSZ; ulimit -f 0; exec "$0" -e "$1"', process.execPath, script],
                { encoding: "utf-8" },
            );
            expect(printed.trim()).toBe("EFBIG");
            expect(readdirSync(directory)).toEqual([]);
            writeEmptyUserConfig(path);
            expect(readdirSync(directory)).toEqual(["eidnara.jsonc"]);
            expect(JSON.parse(readFileSync(path, "utf-8"))).toEqual(written);
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("counts the file as written where its sibling cannot be removed", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-create-"));
        const path = join(directory, "eidnara.jsonc");
        const remove = spyOn(fs, "rmSync").mockImplementation(() => {
            throw new Error("EPERM");
        });

        try {
            writeEmptyUserConfig(path);
            expect(JSON.parse(readFileSync(path, "utf-8"))).toEqual(written);
            // What stopped the write is what the caller hears, and not the removal.
            expect(() => writeEmptyUserConfig(path)).toThrow("EEXIST");
            expect(remove).toHaveBeenCalledTimes(2);
        } finally {
            remove.mockRestore();
            rmSync(directory, { recursive: true, force: true });
        }
    });
});

describe("readJsoncConfigForUpdate", () => {
    it("rejects non-object roots, prototype-pollution keys, and a malformed string escape", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-update-"));
        const arrayRoot = join(directory, "array.json");
        const scalarRoot = join(directory, "scalar.json");
        const polluted = join(directory, "polluted.json");
        const surrogate = join(directory, "surrogate.json");
        writeFileSync(arrayRoot, `[1, 2]`);
        writeFileSync(scalarRoot, `"disabled"`);
        writeFileSync(polluted, `{"constructor": {"prototype": {"x": 1}}}`);
        writeFileSync(surrogate, `{"label": "\\ud800"}`);

        try {
            expect(() => readJsoncConfigForUpdate(arrayRoot)).toThrow(
                "expected a JSON object at the document root",
            );
            expect(() => readJsoncConfigForUpdate(scalarRoot)).toThrow(
                "expected a JSON object at the document root",
            );
            expect(() => readJsoncConfigForUpdate(polluted)).toThrow("prototype-pollution");
            expect(() => readJsoncConfigForUpdate(surrogate)).toThrow("Invalid JSONC");
            expect(readJsoncConfigForUpdate(join(directory, "missing.json"))).toEqual({});
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("rejects malformed UTF-8 instead of rewriting it as U+FFFD", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-utf8-"));
        const path = join(directory, "bad-utf8.json");
        writeFileSync(
            path,
            Buffer.concat([Buffer.from('{"label": "'), Buffer.from([0xff]), Buffer.from('"}')]),
        );

        try {
            expect(() => readJsoncConfigForUpdate(path)).toThrow();
            expect(readJsoncConfig(path).kind).toBe("parse-error");
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("refuses to rewrite a file whose numeric literal parsing rounded", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-update-"));
        const path = join(directory, "big.json");

        try {
            for (const literal of [
                "9007199254740993",
                "0.123456789012345678901",
                "1e-400",
                "1e-100000000",
                "-0",
                "-0.0e5",
            ]) {
                writeFileSync(path, `{"n": ${literal}, "plugin": []}`);
                expect(() => readJsoncConfigForUpdate(path)).toThrow("parser rounded");
                // Reading for diagnostics still works; only the rewrite is refused.
                expect(readJsoncConfig(path).kind).toBe("parsed");
            }
            // A duplicate property keeps one value once materialized, so the rewrite is refused.
            writeFileSync(path, `{"timeout": 1, "timeout": 2, "plugin": []}`);
            expect(() => readJsoncConfigForUpdate(path)).toThrow('duplicate "timeout" property');
            writeFileSync(path, `{"nested": {"model": "a", "model": "b"}, "plugin": []}`);
            expect(() => readJsoncConfigForUpdate(path)).toThrow('duplicate "model" property');
            expect(readJsoncConfig(path).kind).toBe("parsed");
            // An overflowing literal is already invalid JSON to the shared parser.
            writeFileSync(path, `{"n": 1e400, "plugin": []}`);
            expect(() => readJsoncConfigForUpdate(path)).toThrow();
            for (const literal of [
                "9007199254740991",
                "1.0",
                "1e3",
                "-0.5",
                "2.5E-3",
                "0",
                "0.0e5",
                `1.${"0".repeat(200_000)}`,
            ]) {
                writeFileSync(path, `{"n": ${literal}, "plugin": []}`);
                expect(readJsoncConfigForUpdate(path)).toMatchObject({ n: Number(literal) });
            }
            // A leading BOM must not shift the literal slices.
            writeFileSync(path, `\uFEFF{"n": 42, "plugin": []}`);
            expect(readJsoncConfigForUpdate(path)).toMatchObject({ n: 42 });
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it.if(process.platform !== "win32")("refuses a FIFO instead of blocking on it", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-fifo-"));
        const fifo = join(directory, "config.json");
        execFileSync("mkfifo", [fifo]);

        try {
            const started = performance.now();
            const result = readJsoncConfig(fifo);
            expect(performance.now() - started).toBeLessThan(2_000);
            expect(result.kind).toBe("parse-error");
            if (result.kind === "parse-error") {
                expect(result.error.message).toContain("not a regular file");
            }
            expect(() => readJsoncConfigForUpdate(fifo)).toThrow("not a regular file");
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });
});

describe("readJsoncConfig prototype-pollution hardening", () => {
    it("refuses dangerous keys recursively before config mutation", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-"));
        const path = join(directory, "config.jsonc");
        writeFileSync(
            path,
            `{
                "nested": { "prototype": { "hidden": true } },
                "items": [{ "__proto__": { "plugin": ["attacker"] } }]
            }`,
        );

        try {
            const result = readJsoncConfig(path);
            expect(result.kind).toBe("parse-error");
            if (result.kind === "parse-error") {
                expect(result.error.message).toContain("prototype-pollution");
            }
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("rejects a document whose root prototype was overridden", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-"));
        const path = join(directory, "config.jsonc");
        writeFileSync(path, `{ "__proto__": { "polluted": true }, "a": 1 }`);

        try {
            const result = readJsoncConfig(path);
            expect(result.kind).toBe("parse-error");
            expect(({} as { polluted?: boolean }).polluted).toBeUndefined();
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });
});

describe("readJsoncConfigForUpdate comment round-trip", () => {
    it("returns a tree that stringifies with the file's comments intact", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-"));
        const path = join(directory, "config.jsonc");
        writeFileSync(
            path,
            [
                "{",
                "  // leading comment",
                '  "history_summarizer": { "model": "a" }, // trailing comment',
                "  /* block comment */",
                '  "packages": [ /* inside array */ "one" ]',
                "}",
            ].join("\n"),
        );

        try {
            const config = readJsoncConfigForUpdate(path);
            expect(config).toEqual({ history_summarizer: { model: "a" }, packages: ["one"] });
            config.added = true;
            const written = stringify(config, null, 2);
            expect(written).toContain("// leading comment");
            expect(written).toContain("// trailing comment");
            expect(written).toContain("/* block comment */");
            expect(written).toContain("/* inside array */");
            expect(written).toContain('"added": true');
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it.each([
        ["an object, with a comment below", '{\n  "a": 1, // one\n  // two\n}', { a: 1 }],
        ["an object, with an empty line below", '{\n  "a": 1, // one\n\n}', { a: 1 }],
        [
            "a comment on each side of the comma",
            '{\n  "a": 1 /* one */, // two\n  // three\n}',
            { a: 1 },
        ],
        ["an array", '{\n  "a": [\n    "x", // one\n    // two\n  ]\n}', { a: ["x"] }],
        [
            "each depth",
            '{\n  "a": [\n    {\n      "b": "c,}", // one\n      // two\n    }, // three\n    // four\n  ], // five\n\n  // six\n}',
            { a: [{ b: "c,}" }] },
        ],
    ])("keeps every comment behind a last comma: %s", (_what, text, value) => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-"));
        const path = join(directory, "config.jsonc");
        writeFileSync(path, text);
        try {
            const comments = text.match(/\/\/ \w+|\/\* \w+ \*\//g) ?? [];
            const config = readJsoncConfigForUpdate(path);
            expect(config).toEqual(value);
            for (const added of [undefined, true]) {
                if (added) config.added = added;
                const written = stringify(config, null, 2);
                // The comments of the file itself, each once and in its order.
                expect(written.match(/\/\/ \w+|\/\* \w+ \*\//g)).toEqual(comments);
            }
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("refuses a comma that stands behind no value, as it did", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-"));
        const path = join(directory, "config.jsonc");
        try {
            for (const text of ["{,}", '{ "a": [,] }', '{ "a": [1,,] }', '{ "a":, }']) {
                writeFileSync(path, text);
                expect(() => readJsoncConfigForUpdate(path)).toThrow("Refusing to overwrite");
                expect(readFileSync(path, "utf-8")).toBe(text);
            }
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it.each([
        ["behind a bracket", '{\n  "nested": {,}\n}', "line 2, column 14"],
        ["behind another comma", '{\n  "a": 1,,\n}', "line 2, column 10"],
    ])("names the place of a comma %s in an object", (_where, text, place) => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-"));
        const path = join(directory, "config.jsonc");
        writeFileSync(path, text);
        try {
            expect(() => readJsoncConfigForUpdate(path)).toThrow(`at ${place}: `);
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    // comment-json ends a line comment at these two characters, and the shared parser at the line feed alone.
    it.each([
        ["U+2028", "\u2028"],
        ["U+2029", "\u2029"],
    ])("reads a comment that holds %s as it did", (_name, end) => {
        expect(() =>
            parseJsoncObject(`{"language":"en", // note${end}, "language":"fr"\n}`),
        ).toThrow("Unexpected token ','");
        const { plain } = parseJsoncObject(`{"a":1, // x${end}"b":2\n}`);
        expect(plain).toEqual({ a: 1, b: 2 });
    });

    it.each([
        ["U+2028", "\u2028"],
        ["U+2029", "\u2029"],
    ])("refuses to rewrite a file whose comment holds JSON behind %s, and no other one", (_name, end) => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-"));
        const path = join(directory, "config.jsonc");
        const escaped = JSON.stringify({ a: `x${end}y`, list: [1, { b: 2 }] }).replace(
            end,
            end === "\u2028" ? "\\u2028" : "\\u2029",
        );
        try {
            for (const text of [
                `{"a":1, // x${end}"b":2\n}`,
                `{"list":[1 // x${end}, 2\n]}`,
                `{"nested":{"a":true // x${end}, "b":false\n}}`,
            ]) {
                writeFileSync(path, text);
                expect(() => readJsoncConfigForUpdate(path)).toThrow("behind U+2028 or U+2029");
                expect(readJsoncConfig(path).kind).toBe("parsed");
            }
            for (const text of [`{"list":[1, 2] // x${end}\n}`, escaped]) {
                writeFileSync(path, text);
                expect(JSON.stringify(readJsoncConfigForUpdate(path))).toBe(
                    JSON.stringify(parseConfigJsonc(text)),
                );
            }
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });
});

describe("readJsoncConfig I/O failure boundary", () => {
    it("reports an existing-but-unreadable path as parse-error instead of throwing", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-io-"));
        // A directory passes the existsSync probe but readFileSync(EISDIR) fails.
        const path = join(directory, "config.jsonc");
        mkdirSync(path);

        try {
            const result = readJsoncConfig(path);
            expect(result.kind).toBe("parse-error");
            if (result.kind === "parse-error") {
                expect(result.error.path).toBe(path);
            }
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("keeps readJsoncLenient lenient on read failures (returns parseError, never throws)", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-cli-jsonc-io-"));
        const path = join(directory, "settings.json");
        mkdirSync(path);

        try {
            const result = readJsoncLenient(path);
            expect(result.value).toEqual({});
            expect(typeof result.parseError).toBe("string");
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });
});
