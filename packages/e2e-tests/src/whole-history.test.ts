import { describe, expect, it } from "bun:test";
import {
    buried,
    endOf,
    type Held,
    headings,
    isApplied,
    numbersUnder,
    ranges,
    type Segment,
    strangers,
    untold,
} from "./whole-history";

const branch: Held[] = Array.from({ length: 20 }, (_, index) => ({
    id: `m${index + 1}`,
    n: index + 1,
}));
/** Rows of five messages each, numbered from 1, the first of which begins at message `first`. */
const rows = (count: number, first = 1): Segment[] =>
    Array.from({ length: count }, (_, row) => ({
        range: `${5 * row + 1}-${5 * row + 5}`,
        start: `m${first + 5 * row}#0`,
        end: `m${first + 5 * row + 4}#3`,
    }));
const history = (...shown: string[]): string =>
    `<session-history>\n${shown.map((range) => `## ${range} · a title\na body`).join("\n\n")}\n</session-history>`;
/** What Pi sends for its own compaction row, whose summary Eidnara wrote. */
const piRow = (...shown: string[]): string =>
    `The conversation history before this point was compacted into the following summary:\n\n<summary>\n${history(...shown)}\n</summary>`;
const raw = (from: number, to = 20): Set<number> =>
    new Set(branch.map(({ n }) => n).filter((n) => from <= n && n <= to));

describe("the messages that a request does not tell", () => {
    it("are none where each stands in it or under a summary that it shows", () => {
        const request = { texts: [history("1-5", "6-10")], raw: raw(11) };
        expect(untold(branch, request, rows(2))).toEqual([]);
        expect(untold(branch, { texts: [], raw: raw(1) }, [])).toEqual([]);
    });

    it("are none under a summary that stands in the message behind the history", () => {
        const since = `<session-history-since>\n<new-history_segments>\n## 6-10 · a title\na body\n</new-history_segments>\n</session-history-since>`;
        const texts = [history("1-5"), since];
        expect(untold(branch, { texts, raw: raw(11) }, rows(2))).toEqual([]);
        expect(strangers(branch, { texts, raw: raw(11) }, rows(1))).toEqual(["6-10"]);
        // The user can write such a heading too.
        const typed = [history("1-5"), since.replace("<session-history-since>", "I read:")];
        expect(untold(branch, { texts: typed, raw: raw(11) }, rows(2))).toEqual([6, 7, 8, 9, 10]);
        expect(headings({ texts: ["message 1 body", since], raw: raw(1) })).toEqual([]);
    });

    it("are those ahead of a window that nothing covers", () => {
        expect(untold(branch, { texts: [history()], raw: raw(4) }, [])).toEqual([1, 2, 3]);
    });

    it("are told by the ids of a summary and not by its numbers", () => {
        // The daemon met the conversation at message 8 and calls it message 1.
        const request = { texts: [history("1-5")], raw: raw(13) };
        expect(untold(branch, request, rows(1, 8))).toEqual([1, 2, 3, 4, 5, 6, 7]);
    });

    it("are not those under older summaries than the oldest shown, and are those under a later one", () => {
        const request = (...shown: string[]) => ({ texts: [history(...shown)], raw: raw(16) });
        expect(untold(branch, request("6-10", "11-15"), rows(3))).toEqual([]);
        expect(untold(branch, request("1-5", "11-15"), rows(3))).toEqual([6, 7, 8, 9, 10]);
    });

    it("are not those under a summary of low importance that enough newer ones stand behind", () => {
        const told = (newer: number, late = 0) => {
            const talk = Array.from({ length: newer + 2 }, (_, at) => ({
                id: `m${at + 1}`,
                n: at + 1,
            }));
            const stored = talk.map(({ id, n }) => ({
                range: `${n}-${n}`,
                start: `${id}#0`,
                end: `${id}#0`,
                importance: n === 1 ? 100 : n === 2 ? 1 : 50,
            }));
            const rendered = stored.slice(0, stored.length - late);
            const shown = rendered.map(({ range }) => range).filter((range) => range !== "2-2");
            const raw = new Set(talk.slice(talk.length - late).map(({ n }) => n));
            return untold(talk, { texts: [history(...shown)], raw }, stored);
        };
        // The daemon shows a row of importance 1 for the last time with 159 newer ones behind it.
        expect(told(159)).toEqual([2]);
        expect(told(160)).toEqual([]);
        // The 160th was stored behind the request, so the daemon left the row out with 159.
        expect(told(160, 1)).toEqual([2]);
    });

    it("are all that is not in it where it shows no summary, whatever the store holds", () => {
        expect(untold(branch, { texts: [history()], raw: raw(6) }, rows(1))).toEqual([
            1, 2, 3, 4, 5,
        ]);
    });

    it("are not covered by a summary whose messages are on another branch", () => {
        const edited = branch.map((held) => (held.n === 5 ? { id: "x", n: 5 } : held));
        const request = { texts: [history("1-5")], raw: raw(5) };
        expect(untold(edited, request, rows(1))).toEqual([1, 2, 3, 4]);
    });

    it("are those of an archive, which no request shows", () => {
        const [first, ...others] = rows(3) as [Segment, ...Segment[]];
        const request = { texts: [history("6-10", "11-15")], raw: raw(16) };
        expect(untold(branch, request, [{ ...first, archive: true }, ...others])).toEqual([
            1, 2, 3, 4, 5,
        ]);
    });

    describe("behind a compaction of the harness", () => {
        const tells = [1, 2, 3, 4, 5, 6];
        /** The harness kept messages 7 to 20 behind a summary of its own, which is message 21. */
        const compacted = (...own: Held[]): Held[] => [
            ...branch.slice(0, 6),
            ...own,
            ...branch.slice(6),
        ];
        const own = { id: "own", n: 21, tells };
        const kept = raw(7);

        it("are told by its summary, and lost with it", () => {
            const talk = compacted(own);
            const held = new Set([...kept, 21]);
            expect(untold(talk, { texts: [history()], raw: held }, [])).toEqual([]);
            expect(untold(talk, { texts: [history()], raw: kept }, [])).toEqual(tells);
        });

        it("are told by a segment that begins on its summary, with an id or without a block", () => {
            const request = { texts: [history("1-5")], raw: raw(11) };
            const over = (start: string): Segment[] => [{ range: "1-5", start, end: "m10#0" }];
            expect(untold(compacted(own), request, over("own#0"))).toEqual([]);
            const row = { ...own, id: "" };
            expect(untold(compacted(row, own), request, over(""))).toEqual([]);
        });

        it("are lost where a segment over its summary and the newest messages leaves out what lies between", () => {
            const request = { texts: [history("1-5")], raw: new Set<number>() };
            const over = [{ range: "1-5", start: "own#0", end: "m20#0" }];
            expect(ranges(untold(compacted(own), request, over))).toBe("7-16");
        });

        it("are told by the segments from before it, which tell nothing of its summary", () => {
            const talk = compacted(own);
            const across = { texts: [history("6-10")], raw: raw(11) };
            expect(untold(talk, across, rows(2).slice(1))).toEqual([1, 2, 3, 4, 5]);
            const all = { texts: [history("1-5", "6-10")], raw: raw(11) };
            expect(untold(talk, all, rows(2))).toEqual([]);
        });

        it("are its summary itself where that tells no other", () => {
            const talk = [{ id: "", n: 21, tells: [] }, { id: "own", n: 21, tells: [] }, ...branch];
            expect(untold(talk, { texts: [history()], raw: raw(1) }, [])).toEqual([21]);
            expect(untold(talk, { texts: [], raw: new Set([...raw(1), 21]) }, [])).toEqual([]);
        });

        it("are told by an older summary that a newer one tells", () => {
            const newer = { id: "newer", n: 22, tells: [21, 7, 8] };
            const talk = [...branch.slice(0, 6), own, ...branch.slice(6, 8), newer];
            expect(untold(talk, { texts: [], raw: new Set([22]) }, [])).toEqual([]);
        });

        it("are not told by the headings in Pi's row, but by what the row was found to tell", () => {
            const request = { texts: [piRow("1-5"), "message 7 body"], raw: kept };
            expect(untold(branch, request, rows(1))).toEqual(tells);
        });
    });

    it("stand under a segment by its two ids, and under none that names another branch", () => {
        expect(numbersUnder(branch, rows(1, 8))).toEqual([8, 9, 10, 11, 12]);
        expect(numbersUnder(branch, [{ range: "1-5", start: "x#0", end: "m5#0" }])).toEqual([]);
    });
});

it("knows a request that a pass was applied to", () => {
    expect(isApplied({ texts: [history()], raw: raw(1) })).toBe(true);
    expect(isApplied({ texts: ["message 1 body", history()], raw: raw(1) })).toBe(false);
    expect(isApplied({ texts: [piRow("1-5")], raw: raw(6) })).toBe(false);
});

it("writes numbers as ranges", () => {
    expect(ranges([1, 2, 3, 7, 9, 10])).toBe("1-3, 7, 9-10");
    expect(ranges([])).toBe("");
});

it("names a shown summary that begins or ends on no message of the branch", () => {
    const talk: Held[] = [1, 2, 3, 4, 9].map((n) => ({ id: `m${n}`, n }));
    const stored: Segment[] = [
        { range: "1-2", start: "m1#0", end: "m2#1" },
        { range: "3-5", start: "m3#0", end: "m5#0" },
        { range: "6-9", start: "m6#0", end: "m9#0" },
    ];
    const shows = (...shown: string[]) => ({
        texts: [
            `<session-history>\n${shown.map((range) => `## ${range} · x\n`).join("")}</session-history>`,
        ],
        raw: new Set<number>(),
    });
    expect(strangers(talk, shows("1-2"), stored)).toEqual([]);
    expect(strangers(talk, shows("1-2", "3-5", "6-9"), stored)).toEqual(["3-5", "6-9"]);
    // One that the daemon stores no more.
    expect(strangers(talk, shows("1-2", "3-4"), stored)).toEqual(["3-4"]);
    expect(strangers(talk, { texts: ["## 3-5 · x"], raw: new Set() }, stored)).toEqual([]);
    expect(stored.map((segment) => endOf(talk, segment)?.n)).toEqual([2, undefined, 9]);
    expect(endOf(talk, undefined)).toBeUndefined();
});

it("names the stored summaries of another branch that one of this branch stands above", () => {
    const talk: Held[] = [1, 2, 3, 4, 9].map((n) => ({ id: `m${n}`, n }));
    const own: Segment = { range: "1-2", start: "m1#0", end: "m2#1" };
    const other: Segment = { range: "3-5", start: "m3#0", end: "m5#0" };
    const newer: Segment = { range: "6-7", start: "m4#0", end: "m9#0" };
    expect(buried(talk, [])).toEqual([]);
    expect(buried(talk, [own, newer])).toEqual([]);
    // Right behind a return the newest one is of the branch that was left. The daemon removes it.
    expect(buried(talk, [own, other])).toEqual([]);
    expect(buried(talk, [own, other, newer])).toEqual(["3-5"]);
    expect(buried(talk, [other, { ...other, range: "6-8" }, newer])).toEqual(["3-5", "6-8"]);
});
