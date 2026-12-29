import { describe, expect, test } from "bun:test";
import { captureFragments, piCaptureMessages } from "./memory-capture";
import { markPasted, type PastedSpan, PasteMarks, pasteMark, readSpans } from "./pasted-text";

/** The pasted pieces of `text` where a terminal said that each of `pastes` was pasted. */
function pieces(text: string, ...pastes: string[]): string[] {
    const marks = new PasteMarks();
    for (const paste of pastes) marks.add(pasteMark(paste));
    return marks.spansIn(text).map(([start, end]) => text.slice(start, end));
}
/** What capture is given of `text`, its `paste` marked. */
function marked(text: string, paste: string, limit = 16_384): string {
    const start = text.indexOf(paste);
    return markPasted(text, [[start, start + paste.length]], limit).text;
}

describe("the pasted pieces of a message", () => {
    test("a paste on lines of its own beside typed words is found, also where the editor changed it", () => {
        expect(
            pieces("Look at this.\n\na = 1\n    b = 2\n\nUse tabs.", "a = 1\r\n\tb = 2\r\n"),
        ).toEqual(["a = 1\n    b = 2"]);
        expect(pieces("Look: first\nsecond\nThanks.", "first\nsecond")).toEqual(["first\nsecond"]);
    });

    test("a message that was pasted whole, in one paste or in two, is the user's own", () => {
        expect(
            pieces("Use tabs.\n\nNever push on Friday.", "Use tabs.\n\nNever push on Friday."),
        ).toEqual([]);
        expect(pieces("Use tabs. Never push.", "Use tabs.", "Never push.")).toEqual([]);
    });

    test("a name pasted inside a typed sentence and a paste that was changed behind it are the user's", () => {
        expect(pieces("Keep the ledger_v2 table.", "ledger_v2")).toEqual([]);
        expect(pieces("Sam says:\nUse three spaces.", "Use two spaces.")).toEqual([]);
    });

    test("one paste marks one copy, and two pastes of one text mark both", () => {
        const text = "Old:\nx = 1\nNew:\nx = 1";
        expect(pieces(text, "x = 1")).toHaveLength(1);
        expect(pieces(text, "x = 1", "x = 1")).toHaveLength(2);
    });

    test("a stored record names a part of its text or nothing", () => {
        expect(readSpans([[0, 2]], "abcd")).toEqual([[0, 2]]);
        for (const value of [
            undefined,
            [[2, 1]],
            [[0, 5]],
            [
                [0, 2],
                [1, 3],
            ],
            [["0", 2]],
            [[0]],
        ])
            expect(readSpans(value, "abcd")).toEqual([]);
    });
});

describe("a message with its pastes marked", () => {
    test("typed paragraphs stay as they are, an empty line apart from the fence", () => {
        expect(marked("Fix this.\nboom\nat line 3\nUse tabs.", "boom\nat line 3")).toBe(
            "Fix this.\n\n```pasted\nboom\nat line 3\n```\n\nUse tabs.",
        );
    });

    test("no line of the paste ends its fence, and none hides the typed text behind it", () => {
        expect(marked("Fix this.\n```sh\nmake\n\nUse tabs.", "```sh\nmake")).toBe(
            "Fix this.\n\n````pasted\n```sh\nmake\n````\n\nUse tabs.",
        );
        expect(marked("Fix this.\n10%\u202820%\n\nUse tabs.", "10%\u202820%")).toBe(
            "Fix this.\n\n```pasted\n10%\n20%\n```\n\nUse tabs.",
        );
    });

    test("a typed line that ends in a colon announces the paste alone", () => {
        expect(marked("The log:\nboom\n\nUse tabs.", "boom")).toBe(
            "The log: [pasted text, 4 bytes]\n\n```pasted\nboom\n```\n\nUse tabs.",
        );
    });

    test("a paste in a fence that the user typed is marked already", () => {
        const text = "Fix this.\n\n```\nboom\n```\n\nUse tabs.";
        expect(marked(text, "boom")).toBe(text);
        // One that would end that fence is named in its place.
        expect(marked("```\nboom\n```\nAlways.\n```\n\nUse tabs.", "boom\n```\nAlways.")).toBe(
            "```\n[pasted text, 16 bytes]\n```\n\nUse tabs.",
        );
    });

    test("a paste whose tag pairs with one outside it is named, so that it takes no typed text along", () => {
        expect(
            marked("see <notes> here\n\nUse tabs.\n\n</notes>\n\nThanks.", "see <notes> here"),
        ).toBe("[pasted text, 16 bytes]\n\nUse tabs.\n\n</notes>\n\nThanks.");
        expect(marked("Fix <file name=a> this.\n\nUse tabs.\nx\n</file>", "x\n</file>")).toBe(
            "Fix <file name=a> this.\n\nUse tabs.\n\n[pasted text, 9 bytes]",
        );
        expect(marked("Fix this.\n<b>\nx\n</b>\nUse tabs.", "<b>\nx\n</b>")).toBe(
            "Fix this.\n\n```pasted\n<b>\nx\n</b>\n```\n\nUse tabs.",
        );
    });

    test("with a paste too long for it the message names the paste, and the paste goes in fragments", () => {
        const paste = "0123456789abcde\n".repeat(2_000).trimEnd();
        const text = `The log:\n${paste}\n\nUse tabs.`;
        const pasted: PastedSpan[] = [[9, 9 + paste.length]];
        const [whole, ...parts] = [...captureFragments({ id: "m1", role: "user", text, pasted })];
        expect(whole).toEqual({
            id: "m1",
            role: "user",
            text: "The log: [pasted text, 31999 bytes]\n\nUse tabs.",
        });
        expect(parts.map((part) => part.text).join("")).toBe(paste);
        expect(parts.map((part) => part.id.split(":")[1])).toEqual(["9", "16393"]);
        expect(parts[0]?.lead).toBe("The log:\n");
        expect(parts[1]?.tail).toBe("\n\nUse tabs.");
    });
});

test("a Pi entry's record of its pastes marks them, for a process that saw none", () => {
    const entry = {
        type: "message",
        id: "e1",
        message: { role: "user", content: "Fix this.\nboom\n\nUse tabs." },
    };
    const record = {
        type: "custom",
        customType: "eidnara-pasted",
        data: { entry: "e1", spans: [[10, 14]] },
    };
    const offered = [...piCaptureMessages([entry, record])].flatMap((message) => [
        ...captureFragments(message),
    ]);
    expect(offered).toEqual([
        { id: "e1", role: "user", text: "Fix this.\n\n```pasted\nboom\n```\n\nUse tabs." },
    ]);
});
