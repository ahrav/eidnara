import { describe, expect, it } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { setJsoncValue } from "./jsonc-edit";
import {
    blankTrailingCommas,
    isJsoncEmpty,
    parseConfigJsonc,
    parseJsoncTree,
    readJsoncFile,
    repeatedKeyPaths,
    sanitizeParsedJson,
} from "./jsonc-parser";

describe("parseConfigJsonc prototype-pollution hardening", () => {
    it("rejects dangerous keys recursively, including inside arrays", () => {
        const rejected: string[] = [];
        const parsed = parseConfigJsonc<Record<string, unknown>>(
            `{
                "safe": 1,
                "constructor": { "hidden": true },
                "nested": { "prototype": { "hidden": true }, "safe": 2 },
                "items": [
                    { "__proto__": { "polluted": true }, "safe": 3 },
                    { "safe": 4 }
                ]
            }`,
            { onRejectedKey: (path) => rejected.push(path.join(".")) },
        );

        expect(rejected).toEqual(["constructor", "nested.prototype", "items.0.__proto__"]);
        expect(Object.hasOwn(parsed, "constructor")).toBe(false);

        const nested = parsed.nested as Record<string, unknown>;
        expect(nested).toEqual({ safe: 2 });
        expect(Object.getPrototypeOf(nested)).toBe(Object.prototype);

        const items = parsed.items as Array<Record<string, unknown>>;
        expect(items).toEqual([{ safe: 3 }, { safe: 4 }]);
        expect(Object.getPrototypeOf(items[0])).toBe(Object.prototype);
        expect("polluted" in items[0]).toBe(false);
        expect(({} as Record<string, unknown>).polluted).toBeUndefined();
    });

    it("reports a primitive-valued __proto__ key like any other rejected key", () => {
        const rejected: string[] = [];
        const parsed = parseConfigJsonc<Record<string, unknown>>('{"__proto__": 5, "a": 1}', {
            onRejectedKey: (path) => rejected.push(path.join(".")),
        });

        expect(rejected).toEqual(["__proto__"]);
        expect(parsed).toEqual({ a: 1 });
    });

    it("does not report benign documents", () => {
        const rejected: string[] = [];
        parseConfigJsonc(
            `{
                // comment
                "a": [1, { "b": [true, null] }], /* block */
                "c": { "d": "e" },
            }`,
            { onRejectedKey: (path) => rejected.push(path.join(".")) },
        );

        expect(rejected).toEqual([]);
    });

    it("rebuilds a null-prototype object with a plain prototype and reports it", () => {
        const rejected: string[] = [];
        const raw = Object.create(null) as Record<string, unknown>;
        raw.a = 1;
        const sanitized = sanitizeParsedJson(raw, {
            onRejectedKey: (path) => rejected.push(path.join(".")),
        });

        expect(rejected).toEqual(["__proto__"]);
        expect(Object.getPrototypeOf(sanitized)).toBe(Object.prototype);
        expect(sanitized).toEqual({ a: 1 });
    });
});

describe("parseConfigJsonc grammar", () => {
    it("returns primitives for scalar-root documents", () => {
        expect(parseConfigJsonc("false")).toBe(false);
        expect(parseConfigJsonc("2")).toBe(2);
        expect(parseConfigJsonc('"deny"')).toBe("deny");
        expect(parseConfigJsonc("null")).toBe(null);
    });

    it("accepts comments, trailing commas, CRLF, lone-CR line endings, and a leading BOM", () => {
        expect(parseConfigJsonc('{\r\n// c\r\n"a": 1,\r\n}')).toEqual({ a: 1 });
        expect(parseConfigJsonc('{\r// comment\r"permission": "deny"\r}')).toEqual({
            permission: "deny",
        });
        expect(parseConfigJsonc('\uFEFF{"model": "a/b"}')).toEqual({ model: "a/b" });
        expect(parseConfigJsonc('{"a": 1 /*c*/, "b": [1, 2,],}')).toEqual({ a: 1, b: [1, 2] });
    });

    it("rejects array elision instead of inserting null", () => {
        expect(() => parseConfigJsonc('{"allowedTools": ["read",, "write"]}')).toThrow();
    });

    it("rejects an unterminated block comment and other malformed input", () => {
        expect(() => parseConfigJsonc('{"model": "a/b"}\n/* TODO')).toThrow();
        expect(() => parseConfigJsonc('{"a": 1/*c*/2}')).toThrow();
        expect(() => parseConfigJsonc("")).toThrow();
        expect(() => parseConfigJsonc("// only a comment")).toThrow();
        expect(() => parseConfigJsonc('{"a": 1} {"b": 2}')).toThrow();
    });

    it("rejects a number literal outside the double range, as serde does", () => {
        expect(() => parseConfigJsonc('{"a": 1e400}')).toThrow(SyntaxError);
        expect(() => parseConfigJsonc('{"a": [-1e999]}')).toThrow(SyntaxError);
        expect(parseConfigJsonc('{"a": 1e308}')).toEqual({ a: 1e308 });
    });

    it("rejects an unpaired surrogate escape in a string or key, as serde does", () => {
        expect(() => parseConfigJsonc('{"model": "\\ud800"}')).toThrow(SyntaxError);
        expect(() => parseConfigJsonc('{"\\udc00": 1}')).toThrow(SyntaxError);
        expect(parseConfigJsonc('{"a": "\\ud83d\\ude00"}')).toEqual({ a: "\u{1F600}" });
    });

    it("keeps the last duplicate key, matching JSON.parse", () => {
        const text = '{"permission": {"bash": "deny"}, "permission": {"bash": "allow"}}';

        expect(parseConfigJsonc(text)).toEqual(JSON.parse(text));
    });

    it("accepts exactly the documents the editor accepts", () => {
        const documents = [
            '\uFEFF{"model": "a/b"}',
            '{\r// c\r"a": 1\r}',
            '{"a": 1}\n/* TODO',
            '{"a": [1,,2]}',
            '{"a": 1/*c*/2}',
            '{"a": [1, 2,],}',
            '{"a": 1e400}',
        ];

        for (const document of documents) {
            const readerAccepts = (() => {
                try {
                    parseConfigJsonc(document);
                    return true;
                } catch {
                    return false;
                }
            })();
            const editorAccepts = (() => {
                try {
                    setJsoncValue(document, ["zzz"], 1);
                    return true;
                } catch {
                    return false;
                }
            })();
            expect({ document, readerAccepts }).toEqual({ document, readerAccepts: editorAccepts });
        }
    });
});

describe("readJsoncFile", () => {
    const directory = mkdtempSync(join(tmpdir(), "jsonc-parser-test-"));

    function write(name: string, content: string): string {
        const path = join(directory, name);
        writeFileSync(path, content, "utf-8");
        return path;
    }

    it("reads the same grammar as parseConfigJsonc", () => {
        expect(readJsoncFile(write("bom.jsonc", '\uFEFF{"model": "a/b"}'))).toEqual({
            model: "a/b",
        });
        expect(readJsoncFile(write("cr.jsonc", '{\r// c\r"permission": "deny"\r}'))).toEqual({
            permission: "deny",
        });
    });

    it("returns null for a missing or malformed file and forwards sanitizer options", () => {
        const rejected: string[] = [];

        expect(readJsoncFile(join(directory, "missing.jsonc"))).toBeNull();
        expect(readJsoncFile(write("bad.jsonc", '{"a": [1,,2]}'))).toBeNull();
        expect(
            readJsoncFile(write("proto.jsonc", '{"__proto__": {"x": 1}, "a": 1}'), {
                onRejectedKey: (path) => rejected.push(path.join(".")),
            }),
        ).toEqual({ a: 1 });
        expect(rejected).toEqual(["__proto__"]);
    });

    it("returns null for malformed UTF-8 instead of substituting U+FFFD", () => {
        const path = join(directory, "bad-utf8.jsonc");
        writeFileSync(
            path,
            Buffer.concat([Buffer.from('{"model": "'), Buffer.from([0xff]), Buffer.from('"}')]),
        );

        expect(readJsoncFile(path)).toBeNull();
        expect(readJsoncFile(write("emoji.jsonc", '{"model": "\u{1F600}"}'))).toEqual({
            model: "\u{1F600}",
        });
    });
});

describe("isJsoncEmpty", () => {
    it("treats empty, whitespace, and comment-only text as holding no value", () => {
        for (const text of [
            "",
            "   \n",
            "// c\n",
            "/* b */\n// c\n",
            "\ufeff// after a byte-order mark\n",
        ]) {
            expect(isJsoncEmpty(text), JSON.stringify(text)).toBe(true);
        }
    });

    it("treats any value or stray token as non-empty", () => {
        for (const text of [
            "{}",
            "// c\n{}",
            "[]",
            '"x"',
            "null",
            "0",
            "[",
            '{"a":',
            "// c\n  garbage",
        ]) {
            expect(isJsoncEmpty(text), JSON.stringify(text)).toBe(false);
        }
    });
});

describe("repeatedKeyPaths", () => {
    // Rejects a walk that goes to any depth: each of these objects would cost a copy of a path of 4,000 steps.
    it("tells of the repeated keys down to the eighth level, and looks no deeper", () => {
        const at = (depth: number, inner: string) =>
            `${'{"b":'.repeat(depth)}${inner}${"}".repeat(depth)}`;
        const paths = (text: string) => repeatedKeyPaths(parseJsoncTree(text));
        const twice = '{"a": 1, "a": 2}';
        expect(paths(at(7, twice))).toEqual([[..."bbbbbbb", "a"]]);
        expect(paths(at(8, twice))).toEqual([]);
        const deep = `{"disabled_hooks": ${"[".repeat(4_000)}${Array(20_000).fill(twice).join(",")}${"]".repeat(4_000)}, ${twice.slice(1)}`;
        const tree = parseJsoncTree(deep);
        const began = performance.now();
        expect(repeatedKeyPaths(tree)).toEqual([["a"]]);
        expect(performance.now() - began).toBeLessThan(1_000);
    });
});

describe("blankTrailingCommas", () => {
    it("puts a space in place of the comma behind the last value, at any depth, and nothing else", () => {
        for (const [text, blanked] of [
            ['{"a":1,}', '{"a":1 }'],
            ["[1,2,]", "[1,2 ]"],
            [
                '{"a":[{"b":null,},[true,],"c",],"d":{"e":-1.5,},}',
                '{"a":[{"b":null },[true ],"c" ],"d":{"e":-1.5 } }',
            ],
            ['{"a":1, // x,}\n\n/* ,] */}', '{"a":1  // x,}\n\n/* ,] */}'],
            ['{"a":"x,}",\r\n}', '{"a":"x,}" \r\n}'],
        ]) {
            expect(blankTrailingCommas(text)).toBe(blanked);
            expect(blanked).toHaveLength(text.length);
        }
    });

    it("leaves a comma that no closing bracket follows", () => {
        for (const text of ["", "{}", '{"a":1,"b":[2,3]}', '["x,]', "[1, // ,]", "[1,"]) {
            expect(blankTrailingCommas(text)).toBe(text);
        }
    });

    it("leaves a comma behind no value", () => {
        for (const text of ["{,}", "[,]", "[1,,]", '{"a":,}', '{"a":[,],"b":{}}']) {
            expect(blankTrailingCommas(text)).toBe(text);
        }
    });

    it("leaves a text that holds U+2028 or U+2029", () => {
        for (const text of ['{"a":1, // x\u2028\n}', '{"a":"\u2029",}']) {
            expect(blankTrailingCommas(text)).toBe(text);
        }
    });
});
