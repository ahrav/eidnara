import { describe, expect, it } from "bun:test";

import { createPiLines, type PiAnchor } from "./pi-lines";

/**
 * A session of five entries in one line, `a` to `e`, and a second child `x` of `c` with `y` behind it:
 *
 *     a - b - c - d - e
 *               \
 *                 x - y
 *
 * The expected keys are read off the drawing: `d` is the first child of `c`, so `a..e` has no mark, and `x` is the mark
 * of `a b c x y`.
 */
const ENTRIES = [
    { id: "a", parentId: null },
    { id: "b", parentId: "a" },
    { id: "c", parentId: "b" },
    { id: "d", parentId: "c" },
    { id: "e", parentId: "d" },
    { id: "x", parentId: "c" },
    { id: "y", parentId: "x" },
];
const FIRST = ["a", "b", "c", "d", "e"];
const SECOND = ["a", "b", "c", "x", "y"];

function reader(path: string[]) {
    return {
        getLeafId: () => path.at(-1),
        getBranch: () => ENTRIES.filter((entry) => path.includes(entry.id)),
        getEntries: () => ENTRIES,
    };
}
/** A daemon that lists `held[key]` as the ends of the key's summaries, and writes down what it was asked. */
function daemon(held: Record<string, string[]>) {
    const asked: string[] = [];
    const anchors = async (key: string): Promise<PiAnchor[]> => {
        asked.push(key);
        return (held[key] ?? []).map((mid) => ({ mid }));
    };
    return { asked, anchors };
}

describe("the key of a line of a Pi session's tree", () => {
    it("is the session's id for the first line, whatever the daemon holds for it", async () => {
        const lines = createPiLines();
        const { asked, anchors } = daemon({ s: ["y"] });
        expect(await lines.choose("s", reader(FIRST), anchors)).toBe("s");
        expect(asked).toEqual(["s"]);
        expect(lines.keyOf("s", reader(FIRST))).toBe("s");
    });

    it("is the key of the line she left while every summary of that key ends on her path", async () => {
        const lines = createPiLines();
        // The one summary ends on `b`, ahead of the point where the lines part.
        const { asked, anchors } = daemon({ s: ["b"] });
        expect(await lines.choose("s", reader(SECOND), anchors)).toBe("s");
        expect(asked).toEqual(["s~x", "s"]);
    });

    it("is the line's own key where no summary of the line she left ends on her path", async () => {
        const lines = createPiLines();
        // The one summary ends on `d`, which the second line does not hold; a rewritten id names the same entry.
        const { anchors } = daemon({ s: ["eidnara:custom:d"] });
        expect(await lines.choose("s", reader(SECOND), anchors)).toBe("s~x");
        expect(lines.keyOf("s", reader(SECOND))).toBe("s~x");
        // The first line keeps its own key and what the daemon holds for it.
        expect(await lines.choose("s", reader(FIRST), anchors)).toBe("s");
    });

    it("shares the key where one summary ends on her path and another off it, and leaves it under the eager rule", async () => {
        const held = { s: ["b", "d"] };
        expect(await createPiLines().choose("s", reader(SECOND), daemon(held).anchors)).toBe("s");
        expect(await createPiLines(true).choose("s", reader(SECOND), daemon(held).anchors)).toBe(
            "s~x",
        );
    });

    it("goes by the session's id where the daemon holds no summary for any candidate, and by its own under the eager rule", async () => {
        expect(await createPiLines().choose("s", reader(SECOND), daemon({}).anchors)).toBe("s");
        expect(await createPiLines(true).choose("s", reader(SECOND), daemon({}).anchors)).toBe(
            "s~x",
        );
    });

    it("prefers the line's own key once the daemon holds summaries for it", async () => {
        const lines = createPiLines();
        const { asked, anchors } = daemon({ s: ["b"], "s~x": ["x"] });
        expect(await lines.choose("s", reader(SECOND), anchors)).toBe("s~x");
        expect(asked).toEqual(["s~x"]);
    });

    it("asks once for a line, and again once she has come to it anew", async () => {
        const lines = createPiLines();
        const held: Record<string, string[]> = { s: ["b"] };
        const { asked, anchors } = daemon(held);
        const second = reader(SECOND);
        expect(await lines.choose("s", second, anchors)).toBe("s");
        expect(await lines.choose("s", second, anchors)).toBe("s");
        expect(asked).toEqual(["s~x", "s"]);
        // Meanwhile the first line went on, and the one summary that its key holds now ends on `e`.
        held.s = ["e"];
        lines.forget("s", second);
        expect(await lines.choose("s", second, anchors)).toBe("s~x");
    });
});
