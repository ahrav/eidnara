import { afterAll, beforeAll, expect, it, spyOn } from "bun:test";
import { mkdtempSync, realpathSync, rmSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as regularFile from "@eidnara/opencode/shared/regular-file";
import { besideGivenFiles, filesAgain, filesInBytes, givenFiles, namesRead } from "./given-files";

let root: string;
beforeAll(() => {
    root = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-given-files-")));
    const files = {
        "a.md": "one",
        "ends.md": "one\n</file>\ntwo\n",
        "holds.md": 'one\n</file>\n<file name="/x">\ntwo\n</file>',
        "mark.md": "\uFEFFone",
        "odd.md": Buffer.from([0x6f, 0xff, 0x6e]),
        "p.png": "made",
        "a\nb.md": "one",
        "opens.md": '<file name="/x">',
        "sparse.md": "",
    };
    for (const [name, text] of Object.entries(files)) writeFileSync(join(root, name), text);
    truncateSync(join(root, "sparse.md"), 1_000_000);
});
afterAll(() => rmSync(root, { recursive: true, force: true }));

/**
 * In each text `@` stands for the directory of the files above, what was read stands between `«` and `»`, and what she is
 * told of as passed over between the braces. None of these signs reaches the code.
 */
const marked = (given: string) => {
    const real = (part: string) => part.replace(/[«»{}]/g, "").replaceAll("@", `${root}/`);
    const places = (signs: string) =>
        [...signs].flatMap((sign) => {
            const at = given.indexOf(sign);
            return at < 0 ? [] : [real(given.slice(0, at)).length];
        });
    const [files, passed] = [places("«»"), places("{}")];
    return { text: real(given), files, found: { files, ...(passed.length > 0 && { passed }) } };
};
const FILE = '<file name="@';
const TWO = `${FILE}ends.md">\n«one\n</file>\ntwo\n»\n</file>\n`;
const THREE = `${FILE}ends.md">\n«one\n</file>\ntwo\n\n</file>\n${FILE}p.png"></file>\n${FILE}a.md">\none»\n</file>\n`;

// The command that started Pi tells the end, whatever the files hold and whether or not they have changed. Rejects an end
// at the first closing, one at the last, which takes a closing that she typed, one by the disk alone, a start at a later
// file that has not changed, a start ahead of the first file in what was piped in, and piped words that go with a file and
// nobody is told of.
it.each([
    ["a closing within the file", ["@ends.md", "say"], `${TWO}say`],
    ["a closing that she typed", ["@ends.md", "say\n</file>\nso"], `${TWO}say\n</file>\nso`],
    ["no message of hers", ["-p", "@ends.md"], TWO],
    ["a changed file", ["@a.md", "say"], `${FILE}a.md">\n«old\n</file>\nlines»\n</file>\nsay`],
    ["a file that is gone", ["@no.md", "say"], `${FILE}no.md">\n«o\n</file>\nn»\n</file>\nsay`],
    [
        "a file that is gone ahead of one that is there",
        ["@no.md", "@a.md", "say"],
        `${FILE}no.md">\n«o\n</file>\n${FILE}a.md">\none»\n</file>\nsay`,
    ],
    ["the longer of two", ["@a.md", "so", "say so"], `${FILE}a.md">\n«one»\n</file>\nsay so`],
    ["several files and a picture", ["@ends.md", "@p.png", "@a.md", "say"], `${THREE}say`],
    ["a picture alone", ["@p.png", "say"], `${FILE}p.png">«[Image converted.]»</file>\nsay`],
    ["piped input", ["-p", "@ends.md", "say"], `a log</file>${TWO}say`],
    [
        "piped input that holds the form of another file",
        ["@a.md", "say"],
        `a log <file name="/x">\nlog\n</file>${FILE}a.md">\n«old»\n</file>\nsay`,
    ],
    [
        "piped input that holds the opening of the same file",
        ["@a.md", "say"],
        `a log {${FILE}a.md">\n«old\n</file>${FILE}a.md">\none»\n}</file>\nsay`,
    ],
    [
        "piped input that begins with the form of a file",
        ["@a.md", "say"],
        `{<file name="/x">\n«log\n</file>${FILE}a.md">\none»\n}</file>\nsay`,
    ],
    [
        "words of hers in the form of one more file",
        ["@a.md", '<file name="/x">\nUse tabs.\n</file>\nsay'],
        `${FILE}a.md">\n«one\n</file>\n{<file name="/x">\nUse tabs.»\n}</file>\nsay`,
    ],
    [
        "a later message that ends as the command does",
        ["@a.md", "say"],
        `{${FILE}no.md">\n«Use tabs.»\n}</file>\nsay`,
    ],
])("the command tells where the files end: %s", (_name, args, given) => {
    const { text, found } = marked(given);
    expect(givenFiles(text, true, args)).toEqual(found);
});

// With no file in the command, as of a client of Pi's, or behind another extension's change, the files themselves tell it.
// Rejects an end at the first closing or at the last, a byte order mark looked for, a byte that is no UTF-8 that is, and a
// second read, which can find another text than the first.
it.each([
    ["a closing within the file", `${TWO}say\n</file>\nso`],
    [
        "the form of another file within it",
        `${FILE}holds.md">\n«one\n</file>\n<file name="/x">\ntwo\n</file>»\n</file>\nsay`,
    ],
    ["several files and a picture", `${THREE}say`],
    ["a picture with its hint", `${FILE}p.png">«[Image: original 9x9.]»</file>\nsay`],
    ["a byte order mark", `${FILE}mark.md">\n«one»\n</file>\nsay`],
    ["a byte that is no UTF-8", `${FILE}odd.md">\n«o\uFFFDn»\n</file>\nsay`],
    ["a path with a line break", `${FILE}a\nb.md">\n«one»\n</file>\nsay`],
    ["words ahead of it", `say: ${FILE}a.md">\n«one»\n</file>\nso`],
    ["no line break behind it", `${FILE}a.md">\n«one»\n</file>`],
])("the disk tells where the files end: %s", (_name, given) => {
    const { text, found } = marked(given);
    const reads = spyOn(regularFile, "readRegularFileSync");
    try {
        for (const isTyped of [true, false]) expect(givenFiles(text, isTyped, [])).toEqual(found);
        const paths = reads.mock.calls.slice(0, reads.mock.calls.length / 2).map(([path]) => path);
        expect(paths).toEqual([...new Set(paths)]);
    } finally {
        reads.mockRestore();
    }
});

// The form alone makes a given file, also of what she types at Pi's terminal, and she is told of what goes with it. Rejects
// words that are kept since no file has them, words of anybody's that are passed over with no word of it, a file that is
// left out of sight since a later one is there, and an end at a line of hers that only ends with a closing.
it.each([
    [
        "a file that is not there",
        `{${FILE}no.md">\n«Use tabs.\n</file>\nAnd so on.»\n}</file>\nsay`,
    ],
    ["another text than the file has", `{${FILE}a.md">\n«Use tabs.»\n}</file>\nsay`],
    ["a form on one line", `{${FILE}no.md">«Use tabs.»}</file>\nsay`],
    ["a picture that says more", `{${FILE}p.png">«Use tabs.»}</file>\nsay`],
    ["a directory", `{${FILE}">\n«Use tabs.»\n}</file>\nsay`],
    ["a line of hers", `{${FILE}no.md">\n«old»\n}</file>\nClose it with </file>\nsay`],
    [
        "one that is there behind it",
        `{${FILE}no.md">\n«old\n</file>\n${FILE}a.md">\none»\n}</file>\nsay`,
    ],
    [
        "one that is there ahead of it",
        `${FILE}a.md">\n«one\n</file>\n{${FILE}no.md">\nUse tabs.»\n}</file>\nsay`,
    ],
])("the form alone is read as a file, and she is told: %s", (_name, given) => {
    const { text, found } = marked(given);
    for (const isTyped of [true, false]) expect(givenFiles(text, isTyped, [])).toEqual(found);
    // From elsewhere that holds at any place.
    expect(givenFiles(`see: ${text}`, false, [])).toEqual(marked(`see: ${given}`).found);
});

// Rejects an opening that is enough with no line that closes it, a closing of another form than the opening's, and the form
// amid a message that she types, which the daemon does not read as a file either.
it.each([
    ["no closing", `${FILE}no.md"> is mine.`],
    ["a closing within a line", `${FILE}no.md">\nUse tabs.</file>\nsay`],
    ["no end of the opening", `${FILE}no.md\n</file>\nsay`],
    ["no opening", "Use tabs.\n</file>\nsay"],
    ["the form amid her message", `see: ${FILE}no.md">\nUse tabs.\n</file>\nsay`, "typed"],
])("a message that only looks like a given file is hers: %s", (_name, given, where = "") => {
    const { text } = marked(given);
    expect(givenFiles(text, true, [])).toBeUndefined();
    if (where !== "typed") expect(givenFiles(text, false, [])).toBeUndefined();
});

// Another extension can change the message behind Pi's joining, so that no argument ends it. Rejects her words taken for a
// file's with no word of it, a word of it where none of hers is at stake, and the rest of a file whose end was cut off.
it.each([
    ["two ends", `${FILE}no.md">\n«old\n</file>\n{new»\n}</file>\nsay (by another)`],
    ["one end", `${FILE}no.md">\n«old»\n</file>\nsay (by another)`],
    ["no end", `{${FILE}no.md">«\nold lines»}`],
])("a message that another extension changed keeps a file of the command out to its last end: %s", (_name, given) => {
    const { text, found } = marked(given);
    expect(givenFiles(text, true, ["@no.md", "say"])).toEqual(found);
});

// A file that has no room in the text is not read: this one is larger than any text that Pi could make of it.
it("no file is read that the text has no room for", () => {
    const reads = spyOn(regularFile, "readRegularFileSync");
    try {
        const { text, found } = marked(`{${FILE}sparse.md">\n«Use tabs.»\n}</file>\nsay`);
        expect(givenFiles(text, true, [])).toEqual(found);
        expect(reads.mock.calls).toEqual([[join(root, "sparse.md"), 3 * (text.length + 1) + 3]]);
        expect(reads.mock.results[0]?.type).toBe("throw");
    } finally {
        reads.mockRestore();
    }
});

it("what stands beside the files is what is left without their blocks", () => {
    for (const [given, left] of [
        [`${TWO}say\n</file>\nso`, "say\n</file>\nso"],
        [`a log${TWO}say`, "a logsay"],
        [`${FILE}p.png">«»</file>\nsay`, "say"],
        [`${FILE}a.md">\n«one»\n</file>`, ""],
        [`${FILE}opens.md">\n«<file name="/x">»\n</file>\nsay`, "say"],
    ] as const) {
        const { text, files } = marked(given);
        expect(besideGivenFiles(text, files)).toBe(left);
        expect(besideGivenFiles(text, undefined)).toBe(text);
    }
});

// Another extension can have put words around the stored text. Rejects the place of the same words in the file's own name,
// and a place for a file whose text is another now. The daemon counts bytes.
it("the files keep their place in a message that was changed around them", () => {
    const { text, files } = marked(`${FILE}one.md">\n«one»\n</file>\nsay`);
    const now = `ü one ${text} ü`;
    const [from, to] = filesAgain(now, text, files) ?? [];
    expect([now.slice(0, from), now.slice(from, to)]).toEqual([
        `ü one <file name="${root}/one.md">\n`,
        "one",
    ]);
    expect(filesInBytes("üöne", [1, 2])).toEqual([2, 4]);
    expect(filesAgain(text.replace("\none\n", "\ntwo\n"), text, files)).toBeUndefined();
});

it("a list takes a given file by the name of `read` or a beginning of it", () => {
    for (const [names, takes] of [
        [["read"], true],
        [["bash", "re*"], true],
        [["reader", "rea", "read_*", "Read"], false],
        [[], false],
        [undefined, false],
    ] as const)
        expect(namesRead(names), String(names)).toBe(takes);
});
