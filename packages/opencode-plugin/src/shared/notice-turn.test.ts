import { afterEach, describe, expect, test } from "bun:test";
import { movedTurnClock } from "../testing/turn-clock";
import { __blankScreenForTest, endTurns, holdScreen, inTurn, type Turn } from "./notice-turn";

const STAND = 60;
const BEHIND: Turn = { isAhead: false, holds: () => true };
const AHEAD: Turn = { isAhead: true, holds: () => true };

afterEach(() => __blankScreenForTest());

/** One instance's client, and what was shown and when, on a clock that stands until the test moves it. */
function screen() {
    const clock = movedTurnClock();
    const client = {};
    const shown: [name: string, at: number][] = [];
    const show =
        (name: string, forMs: number | undefined = STAND) =>
        () => {
            shown.push([name, clock.now()]);
            return holdScreen(forMs);
        };
    return { client, clock, show, shown };
}

describe("a notice that comes once", () => {
    test("waits until the one before it has had its time, and one that says what is lost goes ahead", async () => {
        const { client, clock, show, shown } = screen();
        const told = [
            inTurn(client, BEHIND, show("first")),
            inTurn(client, BEHIND, show("second")),
            inTurn(client, AHEAD, show("lost")),
            inTurn(client, AHEAD, show("lost too")),
        ];
        // The first one waits for nothing, and it comes ahead of whatever its caller does next.
        expect(shown).toEqual([["first", 0]]);
        for (const step of [STAND - 1, 1, STAND, STAND]) await clock.move(step);
        expect(shown).toEqual([
            ["first", 0],
            ["lost", STAND],
            ["lost too", 2 * STAND],
            ["second", 3 * STAND],
        ]);
        expect(await Promise.all(told)).toEqual([true, true, true, true]);
    });

    test("leaves its time to the next where it was not shown, and says so", async () => {
        const { client, show, shown } = screen();
        const none = [
            inTurn(client, BEHIND, () => false),
            inTurn(client, BEHIND, async () => false),
            inTurn(client, BEHIND, () => {
                throw new Error("no terminal");
            }),
            inTurn(client, BEHIND, async () => Promise.reject(new Error("no terminal"))),
        ];
        const next = inTurn(client, BEHIND, show("next", 0));
        expect(await Promise.all(none)).toEqual([false, false, false, false]);
        expect(await next).toBe(true);
        // The queue goes on behind a pause.
        expect(await inTurn(client, BEHIND, show("later"))).toBe(true);
        expect(shown).toEqual([
            ["next", 0],
            ["later", 0],
        ]);
    });

    test("is asked at its turn whether it still holds, and dropped where it does not", async () => {
        const { client, clock, show, shown } = screen();
        let isSo = true;
        holdScreen(STAND);
        const told = [
            inTurn(client, { isAhead: true, holds: () => isSo }, show("over")),
            inTurn(client, { isAhead: false, holds: () => !isSo }, show("so by then")),
        ];
        isSo = false;
        await clock.move(STAND);
        expect(await Promise.all(told)).toEqual([false, true]);
        expect(shown).toEqual([["so by then", STAND]]);
    });

    test("stays untold at the end of its instance, as does each that comes later, and leaves the others theirs", async () => {
        const { client, clock, show, shown } = screen();
        const other = {};
        void inTurn(client, BEHIND, show("first"));
        const told = [inTurn(client, BEHIND, show("second")), inTurn(client, AHEAD, show("lost"))];
        const others = inTurn(other, BEHIND, show("another instance's"));
        endTurns(client);
        // The clock stands, so this waits for no turn.
        expect(await Promise.all(told)).toEqual([false, false]);
        expect(await inTurn(client, AHEAD, show("later"))).toBe(false);
        await clock.move(STAND);
        expect(await others).toBe(true);
        expect(shown).toEqual([
            ["first", 0],
            ["another instance's", STAND],
        ]);
    });

    test("waits for one that came without a turn, also where that came while it waited", async () => {
        const { client, clock, show, shown } = screen();
        holdScreen(STAND);
        const told = inTurn(client, BEHIND, show("once"));
        await clock.move(STAND / 2);
        holdScreen(STAND);
        await clock.move(STAND - 1);
        expect(shown).toEqual([]);
        await clock.move(1);
        expect(await told).toBe(true);
        expect(shown).toEqual([["once", STAND * 1.5]]);
    });

    test("leaves the one before it its time also behind a toast that is muted", async () => {
        const { client, clock, show, shown } = screen();
        void inTurn(client, BEHIND, show("first"));
        void inTurn(client, BEHIND, show("next"));
        // `toast_duration_ms` is 0, so our terminal shows no word on a command at work.
        holdScreen(0);
        await clock.move(STAND - 1);
        expect(shown).toHaveLength(1);
        await clock.move(1);
        expect(shown).toEqual([
            ["first", 0],
            ["next", STAND],
        ]);
    });

    test("waits for a notice of another directory's instance, which the same terminals show", async () => {
        const { client, clock, show, shown } = screen();
        const other = {};
        void inTurn(client, BEHIND, show("one project's"));
        void inTurn(other, BEHIND, show("another's"));
        void inTurn(other, AHEAD, show("another's loss"));
        for (const step of [STAND - 1, 1, STAND]) await clock.move(step);
        expect(shown).toEqual([
            ["one project's", 0],
            ["another's loss", STAND],
            ["another's", 2 * STAND],
        ]);
    });

    test("has five seconds where it names no time, as OpenCode gives it", async () => {
        const { client, clock, show, shown } = screen();
        holdScreen();
        void inTurn(client, BEHIND, show("next"));
        await clock.move(4_999);
        expect(shown).toEqual([]);
        await clock.move(1);
        expect(shown).toEqual([["next", 5_000]]);
    });

    test("comes by itself on the clock of the process", async () => {
        const began = performance.now();
        holdScreen(STAND);
        expect(await inTurn({}, BEHIND, () => true)).toBe(true);
        // A slow host makes it later still, so the least time alone is asked for.
        expect(performance.now() - began).toBeGreaterThanOrEqual(STAND - 1);
    });
});
