import { describe, expect, it } from "bun:test";
import { Screen } from "./terminal";

/** What an 8 by 3 screen shows behind `chunks`, and what has left it. */
function shown(...chunks: string[]): { text: string; above: string[] } {
    const screen = new Screen(8, 3);
    for (const chunk of chunks) screen.feed(chunk);
    return { text: screen.text(), above: screen.above };
}

describe("the screen of the proof's terminal", () => {
    it.each([
        ["lines, and one drawn over", ["one\r\ntwo\rT"], "one\nTwo"],
        ["a word put at a place", ["\x1b[2;3Hab\x1b[1;1Hc"], "c\n  ab"],
        ["a line that is longer than the screen", ["123456789"], "12345678\n9"],
        ["an erased rest of a line", ["abcdef\x1b[3D\x1b[K"], "abc"],
        ["a screen that is cleared", ["abc\x1b[2J\x1b[Hd"], "d"],
        ["a sequence cut in two by its chunks", ["a\x1b[3", "1mb\x1b[0m"], "ab"],
        ["a title, which is not drawn", ["\x1b]0;title\x07a\x1b]8;;http://x\x1b\\b"], "ab"],
        ["a wide sign, which takes two columns", ["漢\x1b[3Ga"], "漢a"],
        [
            "the screen from before a program that had its own",
            ["sh\x1b[?1049hTUI\x1b[?1049l"],
            "sh",
        ],
        ["lines pushed down", ["a\r\nb\x1b[1;1H\x1b[Lc"], "c\na\nb"],
    ])("shows %s", (_what, chunks, text) => {
        expect(shown(...chunks).text).toBe(text);
    });

    it("keeps what leaves it at the top, but not from a program's own screen", () => {
        expect(shown("1\r\n2\r\n3\r\n4")).toEqual({ text: "2\n3\n4", above: ["1"] });
        expect(shown("\x1b[?1049h1\r\n2\r\n3\r\n4").above).toEqual([]);
    });

    it("answers a program that asks where the cursor is and which colours it has", () => {
        const answers: string[] = [];
        const screen = new Screen(8, 3, (answer) => answers.push(answer));
        screen.feed("ab\x1b[6n\x1b]11;?\x07\x1b[?2026$p");
        expect(answers).toEqual([
            "\x1b[1;3R",
            "\x1b]11;rgb:0000/0000/0000\x1b\\",
            "\x1b[?2026;0$y",
        ]);
    });
});
