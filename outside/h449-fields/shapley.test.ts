// Tests of the outside seat h449's division of a lattice's outcome among its switches. The expected values are
// worked by hand or are the textbook's: none comes from the functions under test.
import { describe, expect, test } from "bun:test";
import { bitsOf, dividends, shares, sharesByOrders } from "./shapley";

/** A function on the subsets of `k` players, from a rule on the set of players that are on. */
function game(k: number, worth: (on: (player: number) => boolean) => number): number[] {
    return Array.from({ length: 1 << k }, (_, mask) =>
        worth((player) => Boolean(mask & (1 << player))),
    );
}

describe("the shares of a lattice", () => {
    test("the glove game of the textbooks: two left gloves and one right one", () => {
        // A pair is worth 1. Players 0 and 1 hold a left glove each and player 2 the right one. The Shapley value is
        // 1/6, 1/6 and 2/3: the right glove is first in 2 of 6 orders and then gains nothing, and gains 1 in the other 4.
        const f = game(3, (on) => (on(2) && (on(0) || on(1)) ? 1 : 0));
        const expected = [1 / 6, 1 / 6, 2 / 3];
        for (const found of [shares(f, 3), sharesByOrders(f, 3)]) {
            expect(found).toHaveLength(3);
            for (const [i, share] of found.entries())
                expect(share).toBeCloseTo(expected[i] as number, 12);
        }
        // What the pairs earn together, and what the three lose for holding one pair twice over.
        expect(dividends(f, 3)).toEqual([0, 0, 0, 0, 0, 1, 1, -1]);
    });

    test("an answer that two switches earn only together is divided between them in halves", () => {
        // Players 0 and 1 earn 2 together and nothing apart; player 2 earns 4 alone; player 3 earns nothing.
        const f = game(4, (on) => (on(0) && on(1) ? 2 : 0) + (on(2) ? 4 : 0));
        expect(shares(f, 4)).toEqual([1, 1, 4, 0]);
        // One switch off says 2, 2, 4 and 0, which is 8 for a difference of 6; one switch on says 0, 0, 4 and 0.
        const full = 15;
        expect(
            [0, 1, 2, 3].map((i) => (f[full] as number) - (f[full ^ (1 << i)] as number)),
        ).toEqual([2, 2, 4, 0]);
        expect([0, 1, 2, 3].map((i) => (f[1 << i] as number) - (f[0] as number))).toEqual([
            0, 0, 4, 0,
        ]);
    });

    test("an answer that either of two switches earns is divided between them, where one switch off credits neither", () => {
        const f = game(2, (on) => (on(0) || on(1) ? 1 : 0));
        expect(shares(f, 2)).toEqual([0.5, 0.5]);
        expect(dividends(f, 2)).toEqual([0, 1, 1, -1]);
        expect([0, 1].map((i) => (f[3] as number) - (f[3 ^ (1 << i)] as number))).toEqual([0, 0]);
    });

    test("the shares add up to what all switches on have over all off, also where a switch takes away", () => {
        // Token counts of eight arms, written down by hand: no rule behind them.
        const f = [1000, 1700, 900, 1650, 1200, 1500, 1100, 1425];
        const total = shares(f, 3).reduce((a, b) => a + b, 0);
        expect(total).toBeCloseTo(425, 9);
        // By hand, each player's gains over the sets of the other two (none, the lower one, the higher one, both),
        // weighted 1/3, 1/6, 1/6 and 1/3: player 0 gains 700, 750, 300 and 325; player 1 loses 100, 50, 100 and 75;
        // player 2 gains 200, loses 200, gains 200 and loses 225.
        const expected = [
            700 / 3 + 750 / 6 + 300 / 6 + 325 / 3,
            -(100 / 3 + 50 / 6 + 100 / 6 + 75 / 3),
            200 / 3 - 200 / 6 + 200 / 6 - 225 / 3,
        ];
        for (const found of [shares(f, 3), sharesByOrders(f, 3)]) {
            expect(found).toHaveLength(3);
            for (const [i, share] of found.entries())
                expect(share).toBeCloseTo(expected[i] as number, 9);
        }
    });

    test("an arm's bits put the free switches where they stand and every other switch on", () => {
        expect(bitsOf([1, 2, 3, 4], 0)).toBe("000011");
        expect(bitsOf([1, 2, 3, 4], 0b0101)).toBe("101011");
        expect(bitsOf([3, 5], 0b10)).toBe("110111");
        expect(bitsOf([1, 2, 3, 4, 5, 6], 63)).toBe("111111");
    });
});
