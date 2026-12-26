import { describe, expect, it } from "bun:test";
import type { Held, Request, Segment } from "./whole-history";
import { movesBetween, Pairs, stateOf, Walk } from "./whole-history-walks";

/** Messages by the letter of their branch and their place: `talk("a1-4", "b5-6")`. */
const talk = (...parts: string[]): Held[] =>
    parts.flatMap((part) => {
        const [, branch = "", from = 0, to = 0] = /^([a-z])(\d+)-(\d+)$/.exec(part) ?? [];
        return Array.from({ length: Number(to) - Number(from) + 1 }, (_, index) => {
            const n = Number(from) + index;
            return { id: `${branch}${n}`, n };
        });
    });
const segment = (range: string, start: string, end: string): Segment => ({
    range,
    start: `${start}#0`,
    end: `${end}#1`,
});
const showing = (...ranges: string[]): Request => ({
    texts: [
        `<session-history>\n${ranges.map((range) => `## ${range} · a title\na body`).join("\n\n")}\n</session-history>`,
    ],
    raw: new Set(),
});
const FIRST = segment("1-2", "a1", "a2");
const SECOND = segment("3-4", "a3", "a4");
const row: Held = { id: "own", n: 99, tells: [1, 2] };

describe("the state behind a request", () => {
    it("goes by the branch of the newest summary shown and of the one stored behind it", () => {
        const states = (held: Held[], shown: string[], stored: Segment[]) => {
            const { shown: end, behind, compacted } = stateOf(held, showing(...shown), stored);
            return [end, behind, compacted];
        };
        const all = [FIRST, SECOND];
        expect(states(talk("a1-6"), [], [])).toEqual(["none", "none", false]);
        expect(states(talk("a1-6"), [], [FIRST])).toEqual(["none", "here", false]);
        expect(states(talk("a1-6"), ["1-2"], all)).toEqual(["here", "here", false]);
        expect(states(talk("a1-6"), ["1-2", "3-4"], all)).toEqual(["here", "none", false]);
        // The third message is another one here, so the second summary is of the branch that was left.
        const edited = talk("a1-2", "b3-6");
        expect(states(edited, ["1-2"], all)).toEqual(["here", "away", false]);
        expect(states(edited, ["1-2", "3-4"], all)).toEqual(["away", "none", false]);
        // A summary behind one of another branch, which is how messages get lost.
        const late = segment("5-6", "b5", "b6");
        expect(states(edited, ["1-2", "3-4", "5-6"], [...all, late])).toEqual([
            "mixed",
            "none",
            false,
        ]);
        expect(states([row, ...talk("a3-6")], [], [])).toEqual(["none", "none", true]);
    });
});

describe("the move between two requests", () => {
    const known = new Set(talk("a1-6", "b3-6").map(({ id }) => id));
    const moves = (from: Held[], to: Held[], end?: string) =>
        movesBetween(from, to, known, end).join(", ");

    it("is a turn, an edit or a return, by what stands there and whether the summary still ends in it", () => {
        expect(moves(talk("a1-6"), talk("a1-6", "c7-8"), "a4")).toBe("turn");
        expect(moves(talk("a1-6"), talk("a1-4", "c5-5"), "a4")).toBe("late edit");
        expect(moves(talk("a1-6"), talk("a1-4", "c5-5"))).toBe("late edit");
        expect(moves(talk("a1-6"), talk("a1-3"), "a4")).toBe("early edit");
        expect(moves(talk("a1-2", "b3-6"), talk("a1-6", "c7-7"), "a2")).toBe("late return");
        expect(moves(talk("a1-2", "b3-6"), talk("a1-6", "c7-7"), "b4")).toBe("early return");
    });

    it("is a compaction where a row comes for messages, and an undone one where it goes", () => {
        const compacted = [...talk("a1-2"), row, ...talk("a3-6")];
        expect(moves(talk("a1-6"), compacted, "a4")).toBe("compaction");
        expect(moves(compacted, talk("a1-6"), "a4")).toBe("undone compaction");
        // The undo of a compaction takes what stands behind it along, and so does an edit ahead of it.
        const wentOn = [...compacted, ...talk("c7-8")];
        expect(moves(wentOn, talk("a1-6", "d7-7"), "a4")).toBe("late edit, undone compaction");
        expect(moves(wentOn, talk("a1-2", "b3-4"), "a4")).toBe("early return, undone compaction");
        expect(moves(compacted, [...compacted, ...talk("c7-8")], "a4")).toBe("turn");
    });
});

describe("the pairs that walks took", () => {
    const line = (pairs: Pairs, state: string) =>
        pairs
            .table()
            .split("\n")
            .find((found) => found.startsWith(state))
            ?.split("|")
            .slice(1)
            .map((count) => count.trim())
            .join(" ");

    it("tell a return with a summary on the branch that was left from one without", () => {
        const back = (ownSummary: boolean) => {
            const pairs = new Pairs();
            const walk = new Walk(pairs);
            const own = segment("3-4", "b3", "b4");
            walk.request(talk("a1-6"), showing("1-2"), [FIRST]);
            const stored = ownSummary ? [FIRST, own] : [FIRST];
            const shown = ownSummary ? showing("1-2", "3-4") : showing("1-2");
            walk.request(talk("a1-2", "b3-6"), shown, stored);
            walk.request(talk("a1-7"), showing("1-2"), stored);
            return line(pairs, "shown here, behind it none, whole");
        };
        // turn, late edit, early edit, late return, early return, and the others
        expect(back(false)).toBe("- 1 - 1 - - - - - - - -");
        expect(back(true)).toBe("- 1 - - 1 - - - - - - -");
    });

    it("count a start anew by itself, and beside an edit", () => {
        const pairs = new Pairs();
        const walk = new Walk(pairs);
        walk.told("harness anew");
        walk.request(talk("a1-2"), showing(), []);
        walk.told("harness anew");
        walk.told("daemon anew");
        walk.request(talk("a1-4"), showing(), []);
        walk.told("daemon anew");
        walk.request(talk("a1-2", "b3-4"), showing(), []);
        walk.request(talk("a1-2", "b3-6"), showing(), []);
        expect(line(pairs, "shown none, behind it none, whole")).toBe("1 1 - - - - - 1 2 - - -");
        expect(pairs.table()).toContain("never stood in: shown none, behind it none, compacted;");
    });
});
