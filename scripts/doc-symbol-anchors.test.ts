import { describe, expect, test } from "bun:test";

import { checkAnchors, type FileChange, findAnchors, type Hunk, type Repository } from "./check-doc-anchors";
import {
    checkSymbolAnchors,
    convertAsWritten,
    convertDocument,
    findSymbolAnchors,
    type Item,
    locateSymbol,
    nameOf,
    namedItems,
    resolveSymbol,
    rustItems,
} from "./doc-symbol-anchors";

// The line of each entry is its index plus one. The expected items below are worked by hand from these lines,
// and the syn crate's parser gives the same twenty-one for this text.
const SOURCE = [
    "//! Module docs.",
    "use std::fmt;",
    "",
    "/// A pool.",
    "#[derive(Debug)]",
    "pub struct Pool<'a> {",
    "    name: &'a str,",
    "    open: char,",
    "}",
    "",
    "impl<'a> Pool<'a> {",
    "    /// Takes one.",
    "    pub(crate) async fn take(&self) -> char {",
    "        let brace = '{';",
    "        let quotes = ['\\'', '\\\\'];",
    '        let text = "}";',
    '        let raw = r#"}"#;',
    "        /* a } in a comment */",
    "        fn inner() {}",
    "        log!(fn not_an_item() {});",
    "        brace",
    "    }",
    "}",
    "",
    "impl fmt::Display for Pool<'_> {",
    "    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {",
    "        f.write_str(self.name)",
    "    }",
    "}",
    "",
    "impl fmt::LowerHex for Pool<'_> {",
    "    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }",
    "}",
    "",
    "pub struct Wrapper(u8);",
    "",
    "pub trait Reader {",
    "    const LIMIT: usize = 4;",
    "    fn read(&self) -> usize;",
    "    fn twice(&self) -> usize {",
    "        self.read() * 2",
    "    }",
    "}",
    "",
    "const TABLE: [u8; 2] = [",
    "    1,",
    "    2,",
    "];",
    "",
    "thread_local! {",
    "    static SLOT: u8 = 0;",
    "}",
    "",
    "macro_rules! twice {",
    "    ($x:expr) => { $x * 2 };",
    "}",
    "",
    'extern "C" {',
    "    fn abort();",
    "}",
    "",
    "#[cfg(test)]",
    "mod tests {",
    "    use super::*;",
    "",
    "    #[test]",
    "    fn takes() {",
    "        assert_eq!(1, 1);",
    "    }",
    "}",
    "",
    "#[cfg(windows)]",
    "::targets::link!(\"k.dll\" fn open());",
    "",
    "impl ::std::fmt::Debug for Buffer<{ SIZE }> {",
    "    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }",
    "}",
    "",
    "fn declared(dest: &mut [u8]) -> usize;",
    "",
].join("\n");

function listed(items: Item[]): string[] {
    return items.map((item) => `${item.kind} ${item.path} | ${item.qualified} ${item.start}-${item.end}`);
}

describe("rustItems", () => {
    test("names each item with the lines of its doc comment, its attributes and its body", () => {
        // A scanner that counts the brace of a char literal, a string, a raw string or a comment ends `take`
        // at another line; one that reads a macro's tokens reports `not_an_item`, `SLOT` or `abort`; one that
        // takes `{ SIZE }` for the block's body ends `Buffer` at line 75 and loses its `fmt`; one that starts a
        // macro at its path's first name gives `link!` line 73 alone; and `declared`, with no body, is no item.
        expect(listed(rustItems(SOURCE))).toEqual([
            "struct Pool | Pool 4-9",
            "impl Pool | Pool 11-23",
            "fn Pool::take | Pool::take 12-22",
            "fn Pool::take::inner | Pool::take::inner 19-19",
            "impl Pool | <Pool as Display> 25-29",
            "fn Pool::fmt | <Pool as Display>::fmt 26-28",
            "impl Pool | <Pool as LowerHex> 31-33",
            "fn Pool::fmt | <Pool as LowerHex>::fmt 32-32",
            "struct Wrapper | Wrapper 35-35",
            "trait Reader | Reader 37-43",
            "const Reader::LIMIT | Reader::LIMIT 38-38",
            "fn Reader::read | Reader::read 39-39",
            "fn Reader::twice | Reader::twice 40-42",
            "const TABLE | TABLE 45-48",
            "macro thread_local! | thread_local! 50-52",
            "macro twice | twice 54-56",
            "mod tests | tests 62-70",
            "fn tests::takes | tests::takes 66-69",
            "macro link! | link! 72-73",
            "impl Buffer | <Buffer as Debug> 75-77",
            "fn Buffer::fmt | <Buffer as Debug>::fmt 76-76",
        ]);
    });
});

describe("names", () => {
    const items = rustItems(SOURCE);
    const item = (qualified: string, kind: Item["kind"]) => items.find((entry) => entry.qualified === qualified && entry.kind === kind) as Item;

    test("an item takes its short name where that names it alone, and the name with the trait where not", () => {
        expect(nameOf(items, item("Pool::take", "fn"))).toBe("Pool::take");
        expect(nameOf(items, item("<Pool as Display>::fmt", "fn"))).toBe("Pool@Display::fmt");
        expect(nameOf(items, item("<Pool as LowerHex>", "impl"))).toBe("impl-Pool@LowerHex");
        expect(nameOf(items, item("Pool", "struct"))).toBe("Pool");
        expect(nameOf(items, item("thread_local!", "macro"))).toBe("thread_local!");
        // The inherent block shares `impl-Pool` with the two trait blocks and has no other name.
        expect(nameOf(items, item("Pool", "impl"))).toBeUndefined();
        expect(namedItems(items, "Pool::fmt")).toHaveLength(2);
    });

    test("an anchor resolves to the item's lines, or to lines counted from its first line", () => {
        expect(resolveSymbol(items, { name: "Pool::take" })).toMatchObject({ start: 12, end: 22 });
        expect(resolveSymbol(items, { name: "Pool::take", first: 3, last: 4 })).toMatchObject({ start: 14, end: 15 });
        expect(resolveSymbol(items, { name: "TABLE", first: 4 })).toMatchObject({ start: 48, end: 48 });
        expect(resolveSymbol(items, { name: "TABLE", first: 5 })).toEqual({ error: "cites past the end of TABLE (4 lines)" });
        expect(resolveSymbol(items, { name: "Pool::fmt" })).toEqual({ error: "names 2 items" });
        expect(resolveSymbol(items, { name: "Pool::give" })).toEqual({ error: "names no item" });
    });
});

describe("findSymbolAnchors", () => {
    test("reads a name, a name with lines, a block and a macro, and leaves a line anchor alone", () => {
        const text = "`a/pool.rs::Pool::take:3-4`, pool.rs::impl-Pool@Display, b.rs::thread_local! and c.rs:7 and x.ts::y.\n";
        expect(findSymbolAnchors(text).map(({ path, name, first, last }) => ({ path, name, first, last }))).toEqual([
            { path: "a/pool.rs", name: "Pool::take", first: 3, last: 4 },
            { path: "pool.rs", name: "impl-Pool@Display", first: undefined, last: undefined },
            { path: "b.rs", name: "thread_local!", first: undefined, last: undefined },
        ]);
    });

    test("an anchor ends before a colon that starts no further name or line", () => {
        // A listing writes `file.rs::item:3:` before the line's text; an anchor that was not read there would
        // pass the check unread.
        const read = findSymbolAnchors("pool.rs::Pool::take:3:    let brace; see pool.rs::TABLE: the table; not a.rs::b::<T> or a.rs::c:4x.\n");
        expect(read.map(({ name, first }) => ({ name, first }))).toEqual([
            { name: "Pool::take", first: 3 },
            { name: "TABLE", first: undefined },
        ]);
    });

    test("the line check reads no line anchor in a symbol anchor", () => {
        expect(findAnchors("`a/pool.rs::Pool::take:3-4` and pool.rs::TABLE:2\n")).toEqual([]);
    });
});

// Six lines go in above `Pool` (after line 3): everything below moves down by six.
const ABOVE: Hunk[] = [{ oldStart: 3, oldCount: 0, newStart: 4, newCount: 6 }];
const SHIFTED = SOURCE.split("\n").toSpliced(3, 0, "// one", "// two", "// three", "// four", "// five", "// six").join("\n");
// One line goes in inside `take`, after its line 14 (`let brace`).
const INSIDE: Hunk[] = [{ oldStart: 14, oldCount: 0, newStart: 15, newCount: 1 }];
const GROWN = SOURCE.split("\n").toSpliced(14, 0, "        let more = 1;").join("\n");
// Line 16 (`let text`) is rewritten in place.
const EDIT: Hunk[] = [{ oldStart: 16, oldCount: 1, newStart: 16, newCount: 1 }];
const EDITED = SOURCE.replace('let text = "}";', 'let text = "{}";');

describe("convertAsWritten", () => {
    test("a range keeps its lines of the item when lines go in above the item", () => {
        expect(convertAsWritten(SOURCE, SHIFTED, ABOVE, "pool.rs", 15, 16)).toEqual({ anchor: "pool.rs::Pool::take:4-5" });
    });

    test("a range follows its text when a line goes in above it inside the item", () => {
        // Lines 15 and 16 were lines 4 and 5 of `take`; with one line more above them they are 5 and 6.
        expect(convertAsWritten(SOURCE, GROWN, INSIDE, "pool.rs", 15, 16)).toEqual({ anchor: "pool.rs::Pool::take:5-6" });
        expect(convertAsWritten(SOURCE, GROWN, INSIDE, "pool.rs", 12, 22)).toEqual({ kept: "lines edited" });
    });

    test("a range whose lines were edited, and one whose item lost its name, are kept", () => {
        expect(convertAsWritten(SOURCE, EDITED, EDIT, "pool.rs", 15, 16)).toEqual({ kept: "lines edited" });
        expect(convertAsWritten(SOURCE, SOURCE.replace("fn take", "fn give"), [{ oldStart: 13, oldCount: 1, newStart: 13, newCount: 1 }], "pool.rs", 15, 16)).toEqual({
            kept: "name lost",
        });
        expect(convertAsWritten(SOURCE, SOURCE, [], "pool.rs", 2, 2)).toEqual({ kept: "unnamed" });
    });
});

function repository(files: Record<string, string>, baseFiles: Record<string, string>, hunks: Record<string, Hunk[]>): Repository {
    const changes = new Map<string, FileChange>(Object.keys(hunks).map((path) => [path, { kind: "modified", base: path }]));
    return {
        tracked: new Set(Object.keys(files)),
        text: (path) => files[path] ?? "",
        baseText: (path) => baseFiles[path] ?? "",
        changes,
        removed: new Map(),
        hunks: (_base, head) => hunks[head] ?? [],
    };
}

function messages(entries: { doc: string; line: number; message: string }[]): string[] {
    return entries.map(({ doc, line, message }) => `${doc}:${line}: ${message}`);
}

describe("checkSymbolAnchors", () => {
    const bySymbol = "The pool takes one at `src/pool.rs::Pool::take:4-5`.\n";
    const byLine = "The pool takes one at `src/pool.rs:15-16`.\n";
    const run = (doc: string, head: string, hunks: Hunk[]) => {
        const repo = repository({ "docs/a.md": doc, "src/pool.rs": head }, { "docs/a.md": doc, "src/pool.rs": SOURCE }, { "src/pool.rs": hunks });
        return { symbol: checkSymbolAnchors(repo), line: checkAnchors(repo) };
    };

    test("lines that go in above the item move a line anchor and leave a symbol anchor as it is", () => {
        expect(run(bySymbol, SHIFTED, ABOVE).symbol).toEqual({ findings: [], notices: [] });
        expect(messages(run(byLine, SHIFTED, ABOVE).line.notices)).toEqual(["docs/a.md:1: src/pool.rs:15-16 cites lines that moved to src/pool.rs:21-22"]);
    });

    test("an item that lost its name fails a document the change left alone, where the line check says nothing", () => {
        const renamed = SOURCE.replace("fn take", "fn give");
        const hunk: Hunk[] = [{ oldStart: 13, oldCount: 1, newStart: 13, newCount: 1 }];
        expect(messages(run(bySymbol, renamed, hunk).symbol.findings)).toEqual(["docs/a.md:1: src/pool.rs::Pool::take:4-5 names no item in src/pool.rs"]);
        expect(run(byLine, renamed, hunk).line).toEqual({ findings: [], notices: [] });
    });

    test("lines that moved inside their item are reported with the lines they stand at", () => {
        expect(messages(run(bySymbol, GROWN, INSIDE).symbol.notices)).toEqual([
            "docs/a.md:1: src/pool.rs::Pool::take:4-5 cites lines that moved to src/pool.rs::Pool::take:5-6",
        ]);
    });

    test("edited lines are reported for an anchor with lines and not for an anchor of the whole item", () => {
        expect(messages(run(bySymbol, EDITED, EDIT).symbol.notices)).toEqual(["docs/a.md:1: src/pool.rs::Pool::take:4-5 cites lines this change edits"]);
        expect(run("See `src/pool.rs::Pool::take`.\n", EDITED, EDIT).symbol).toEqual({ findings: [], notices: [] });
    });

    test("an anchor past its item's end fails with no change at all", () => {
        const repo = repository({ "docs/a.md": "See pool.rs::Pool::take:12.\n", "src/pool.rs": SOURCE }, {}, {});
        expect(messages(checkSymbolAnchors(repo).findings)).toEqual(["docs/a.md:1: pool.rs::Pool::take:12 cites past the end of Pool::take (11 lines) in src/pool.rs"]);
    });
});

describe("locateSymbol", () => {
    const anchor = findSymbolAnchors("pool.rs::Pool::take")[0];
    const items = (texts: Record<string, string>) => (path: string) => rustItems(texts[path] ?? "");

    test("a file name that several files share names the one file that holds the item", () => {
        if (anchor === undefined) throw new Error("no anchor");
        const texts = { "a/pool.rs": SOURCE, "b/pool.rs": "fn other() {}\n" };
        expect(locateSymbol(new Set(Object.keys(texts)), items(texts), anchor)).toMatchObject({ file: "a/pool.rs", start: 12, end: 22 });
        const both = { "a/pool.rs": SOURCE, "b/pool.rs": SOURCE };
        expect(locateSymbol(new Set(Object.keys(both)), items(both), anchor)).toEqual({ error: "names an item in 2 files of that name" });
    });
});

describe("convertDocument", () => {
    test("converts a range, a list of ranges and a range that takes its path, and counts what it keeps", () => {
        const doc = [
            "\`src/pool.rs:15-16\` then \`:19\` and \`src/pool.rs:12-13,15\` and \`src/pool.rs:2\`,",
            "\`src/pool.rs:14,2\` and notes.md:3 and [x](../src/pool.rs#L4-L9)",
            "",
        ].join("\n");
        const tracked = new Set(["docs/a.md", "docs/notes.md", "src/pool.rs"]);
        const converted = convertDocument("docs/a.md", doc, tracked, { head: () => SHIFTED, then: () => SOURCE, hunks: () => ABOVE });
        expect(converted.text.split("\n")).toEqual([
            "\`src/pool.rs::Pool::take:4-5\` then \`src/pool.rs::Pool::take::inner\` and \`src/pool.rs::Pool::take:1-2, src/pool.rs::Pool::take:4\` and \`src/pool.rs:2\`,",
            "\`src/pool.rs:14,2\` and notes.md:3 and [x](../src/pool.rs#L4-L9)",
            "",
        ]);
        expect(converted.counts).toEqual({
            converted: 4,
            "kept: unnamed": 2,
            "kept: beside a range of its list that was kept": 1,
            "kept: no Rust file": 1,
            "kept: a link": 1,
        });
    });
});
