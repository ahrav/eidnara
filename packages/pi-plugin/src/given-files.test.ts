import { afterAll, beforeAll, expect, it, spyOn } from "bun:test";
import { mkdtempSync, realpathSync, rmSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as regularFile from "@eidnara/opencode/shared/regular-file";
import { besideGivenFiles, filesAgain, givenFiles, namesRead } from "./given-files";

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
        "sparse.md": "",
    };
    for (const [name, text] of Object.entries(files)) writeFileSync(join(root, name), text);
    truncateSync(join(root, "sparse.md"), 1_000_000);
});
afterAll(() => rmSync(root, { recursive: true, force: true }));

/**
 * In each text `@` stands for the directory of the files above, what was read stands between `«` and `»`, and what is told
 * of as passed over between the braces. None of these signs reaches the code.
 */
const marked = (text: string) => {
    const whole = text.replaceAll("@", `${root}/`);
    const plain = (part: string) => part.replace(/[«»{}]/g, "");
    const files = ["«", "»"].flatMap((sign) => {
        const at = whole.indexOf(sign);
        return at < 0 ? [] : [plain(whole.slice(0, at)).length];
    });
    const passed = /\{([\s\S]*)\}/.exec(whole)?.[1];
    const told = passed === undefined ? {} : { passed: plain(passed) };
    return { text: plain(whole), files, found: { files, ...told } };
};
const FILE = '<file name="@';
const TWO = `${FILE}ends.md">\n«one\n</file>\ntwo\n»\n</file>\n`;
const THREE = `${FILE}ends.md">\n«one\n</file>\ntwo\n\n</file>\n${FILE}p.png"></file>\n${FILE}a.md">\none»\n</file>\n`;

// The command that started Pi tells the end, whatever the files hold and whether or not they have changed. Rejects an end
// at the first closing, one at the last, which takes a closing that she typed, one by the disk alone, and a start at an
// opening that was piped in.
it.each([
    ["a closing within the file", ["@ends.md", "say"], `${TWO}say`],
    ["a closing that she typed", ["@ends.md", "say\n</file>\nso"], `${TWO}say\n</file>\nso`],
    ["no message of hers", ["-p", "@ends.md"], TWO],
    ["a changed file", ["@a.md", "say"], `${FILE}a.md">\n«old\n</file>\nlines»\n</file>\nsay`],
    ["a file that is gone", ["@no.md", "say"], `${FILE}no.md">\n«o\n</file>\nn»\n</file>\nsay`],
    [
        "a name that the command spells in another way",
        ["@file:///n%20o.md", "say"],
        `${FILE}n o.md">\n«o\n</file>\nn»\n</file>\nsay`,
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
        `a log ${FILE}a.md">\nold\n</file>${FILE}a.md">\n«one»\n</file>\nsay`,
    ],
    [
        "piped input that holds the opening of the same file, which is gone",
        ["@no.md", "say"],
        `a log ${FILE}no.md">\n«log\n</file>\n{more${FILE}no.md">\nold»\n}</file>\nsay`,
    ],
])("the command tells where the files end: %s", (_name, args, given) => {
    const { text, found } = marked(given);
    expect(givenFiles(text, true, args)).toEqual(found);
});

// With no file in the command, as of a client of Pi's, or behind another extension's change, the files themselves tell it.
// Rejects an end at the first closing or at the last, a byte order mark looked for, a byte that is no UTF-8 that is, and an
// end at the text's last line break alone.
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
    for (const isTyped of [true, false]) expect(givenFiles(text, isTyped, [])).toEqual(found);
});

// What is no file's text is hers where she typed it at Pi's terminal, and from elsewhere nobody can tell. Rejects her words
// taken for a file's by their form, and words of anybody's that are passed over with no word of it.
it.each([
    [
        "a file that is not there",
        `{${FILE}no.md">\n«Use tabs.\n</file>\nAnd so on.»\n}</file>\nsay`,
    ],
    ["another text than the file has", `{${FILE}a.md">\n«Use tabs.»\n}</file>\nsay`],
    ["a form on one line", `{${FILE}no.md">«Use tabs.»}</file>\nsay`],
    ["a picture that says more", `{${FILE}p.png">«Use tabs.»}</file>\nsay`],
    ["a directory", `{${FILE}">\n«Use tabs.»\n}</file>\nsay`],
])("the form alone is a file's only where somebody else can have written it: %s", (_name, given) => {
    const { text, found } = marked(given);
    expect(givenFiles(text, true, [])).toEqual({ files: [] });
    expect(givenFiles(text, false, [])).toEqual(found);
    // Pi closes each block.
    expect(givenFiles(text.replaceAll("</file>", ""), false, [])).toEqual({ files: [] });
});

it("what follows a file of the disk in its form is hers, and anybody's from elsewhere", () => {
    const given = (place: string, words: string) =>
        `${FILE}a.md">\n«one${place}\n</file>\n${FILE}no.md">\n${words}</file>\nsay`;
    const hers = marked(given("»", "Use tabs.\n"));
    expect(givenFiles(hers.text, true, [])).toEqual(hers.found);
    const { text, files } = marked(given("", "Use tabs.»\n"));
    const passed = `<file name="${root}/no.md">\nUse tabs.\n`;
    expect(givenFiles(text, false, [])).toEqual({ files, passed });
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
        const { text } = marked(`${FILE}sparse.md">\n«Use tabs.»\n</file>\nsay`);
        expect(givenFiles(text, true, [])).toEqual({ files: [] });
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
    ] as const) {
        const { text, files } = marked(given);
        expect(besideGivenFiles(text, files)).toBe(left);
        expect(besideGivenFiles(text, [])).toBe(text);
        expect(besideGivenFiles(text)).toBe(text);
    }
});

// The daemon counts bytes, and a handler ahead of the plugin's can have put words around the stored text.
it("the place in a changed message is that of the same bytes", () => {
    const { text, files } = marked(`é ${FILE}a.md">\n«öne»\n</file>\nsay`);
    const [from = 0, to = 0] = filesAgain(`ü ${text} ü`, text, files);
    expect(Buffer.from(`ü ${text} ü`).subarray(from, to).toString()).toBe("öne");
    expect(filesAgain(text, text, [])).toEqual([]);
    const cut = `${FILE.replace("@", "/")}n">\nö\n</file>\nsay`;
    const again = filesAgain(cut, text, files);
    expect(
        Buffer.from(cut)
            .subarray(...(again as [number, number]))
            .toString(),
    ).toBe("ö");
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
