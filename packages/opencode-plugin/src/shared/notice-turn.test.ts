import { afterEach, describe, expect, test } from "bun:test";
import { __longestTurnForTest, endTurns, holdScreen, inTurn, type Turn } from "./notice-turn";

const STAND = 60;
const BEHIND: Turn = { isAhead: false, holds: () => true };
const AHEAD: Turn = { isAhead: true, holds: () => true };

afterEach(() => {
    __longestTurnForTest.ms = Number.POSITIVE_INFINITY;
});

/** What was shown on one client's screen, and how long each stood until the next one came. */
function screen() {
    const client = {};
    const shown: { name: string; at: number }[] = [];
    const show = (name: string) => () => {
        shown.push({ name, at: performance.now() });
        return holdScreen(client, STAND);
    };
    return {
        client,
        show,
        names: () => shown.map(({ name }) => name),
        stood: () => shown.slice(1).map(({ at }, index) => at - (shown[index]?.at ?? 0)),
    };
}

describe("a notice that comes once", () => {
    test("waits until the one before it has had its time, and one that says what is lost goes ahead", async () => {
        const { client, show, names, stood } = screen();
        const told = [
            inTurn(client, BEHIND, show("first")),
            inTurn(client, BEHIND, show("second")),
            inTurn(client, AHEAD, show("lost")),
            inTurn(client, AHEAD, show("lost too")),
        ];
        // The first one waits for nothing, and it comes ahead of whatever its caller does next.
        expect(names()).toEqual(["first"]);
        expect(await Promise.all(told)).toEqual([true, true, true, true]);
        expect(names()).toEqual(["first", "lost", "lost too", "second"]);
        for (const time of stood()) expect(time).toBeGreaterThanOrEqual(STAND - 1);
    });

    test("leaves its time to the next where it was not shown, and says so", async () => {
        const { client, show, names } = screen();
        const none = [
            inTurn(client, BEHIND, () => false),
            inTurn(client, BEHIND, async () => false),
            inTurn(client, BEHIND, () => {
                throw new Error("no terminal");
            }),
            inTurn(client, BEHIND, async () => Promise.reject(new Error("no terminal"))),
        ];
        const next = inTurn(client, BEHIND, show("next"));
        const before = performance.now();
        expect(await Promise.all(none)).toEqual([false, false, false, false]);
        expect(await next).toBe(true);
        expect(names()).toEqual(["next"]);
        expect(performance.now() - before).toBeLessThan(STAND);
        // The queue goes on behind a pause.
        expect(await inTurn(client, BEHIND, show("later"))).toBe(true);
    });

    test("is asked at its turn whether it still holds, and dropped where it does not", async () => {
        const { client, show, names } = screen();
        let isSo = true;
        holdScreen(client, STAND);
        const told = [
            inTurn(client, { isAhead: true, holds: () => isSo }, show("over")),
            inTurn(client, { isAhead: false, holds: () => !isSo }, show("so by then")),
        ];
        isSo = false;
        expect(await Promise.all(told)).toEqual([false, true]);
        expect(names()).toEqual(["so by then"]);
    });

    test("stays untold at the end of its instance, and so does each that comes later", async () => {
        const { client, show, names } = screen();
        void inTurn(client, BEHIND, show("first"));
        const told = [inTurn(client, BEHIND, show("second")), inTurn(client, AHEAD, show("lost"))];
        endTurns(client);
        const began = performance.now();
        expect(await Promise.all(told)).toEqual([false, false]);
        expect(performance.now() - began).toBeLessThan(STAND);
        expect(await inTurn(client, AHEAD, show("later"))).toBe(false);
        await Bun.sleep(STAND + 5);
        expect(names()).toEqual(["first"]);
    });

    test("waits for one that came without a turn, also where that came while it waited", async () => {
        const { client, show, names } = screen();
        const began = performance.now();
        holdScreen(client, STAND);
        const told = inTurn(client, BEHIND, show("once"));
        await Bun.sleep(STAND / 2);
        holdScreen(client, STAND);
        expect(names()).toEqual([]);
        await told;
        expect(performance.now() - began).toBeGreaterThanOrEqual(STAND * 1.5 - 2);
    });

    test("leaves the one before it its time also behind a toast that is muted", async () => {
        const { client, show, names, stood } = screen();
        void inTurn(client, BEHIND, show("first"));
        const next = inTurn(client, BEHIND, show("next"));
        // `toast_duration_ms` is 0, so our terminal shows no word on a command at work.
        holdScreen(client, 0);
        expect(await next).toBe(true);
        expect(names()).toEqual(["first", "next"]);
        for (const time of stood()) expect(time).toBeGreaterThanOrEqual(STAND - 1);
    });

    test("waits for no notice of another client", async () => {
        const one = screen();
        const other = screen();
        holdScreen(one.client, 60_000);
        void inTurn(one.client, BEHIND, one.show("held"));
        expect(await inTurn(other.client, BEHIND, other.show("free"))).toBe(true);
        expect([one.names(), other.names()]).toEqual([[], ["free"]]);
    });

    test("has five seconds where it names no time, as OpenCode gives it", async () => {
        const { client, show, names } = screen();
        holdScreen(client);
        void inTurn(client, BEHIND, show("next"));
        await Bun.sleep(STAND);
        expect(names()).toEqual([]);
    });
});
