// Tests of the outside seat h449's reduction. Each oracle is a rule written here, the expected set is worked by hand,
// and the two properties that the reduction promises are held against the rule itself for every letter.
import { describe, expect, test } from "bun:test";
import { reduce, type Trial } from "./reduce";

/** An arm's answer from a rule on the set that is off and a saving a letter, with a count of the arms lived. */
function arms(keeps: (off: string) => boolean, saving: Record<string, number> = {}) {
    const lived: { round: number; off: string }[] = [];
    const live = async (round: number, off: string): Promise<Trial> => {
        lived.push({ round, off });
        const saved = [...off].reduce((sum, letter) => sum + (saving[letter] ?? 0), 0);
        return { off, keeps: keeps(off), cost: 1000 - saved };
    };
    return { live, lived };
}

/** The reduction's two promises: the set can be off, and no further letter can go off beside it. */
function expectReduced(letters: string[], off: string, keeps: (off: string) => boolean) {
    expect(keeps(off)).toBe(true);
    for (const letter of letters)
        if (!off.includes(letter)) expect(keeps([...off, letter].sort().join(""))).toBe(false);
}

describe("the reduction of the defaults", () => {
    test("four defaults that each hold an answer stay on, and the other nine go together in 18 arms", () => {
        const letters = [..."abcdefghijklm"];
        const keeps = (off: string) => ![..."hikl"].some((letter) => off.includes(letter));
        const { live, lived } = arms(keeps);
        return reduce(letters, live).then((off) => {
            expect(off).toBe("abcdefgjm");
            expectReduced(letters, off, keeps);
            // One arm a letter, one for the nine together, one for each of the four that are left.
            expect(lived).toHaveLength(13 + 1 + 4);
        });
    });

    test("of two defaults that are two roads to one answer, the one with the larger saving goes and the other stays", () => {
        // An answer comes back by g or by k, and h holds another. Each of g, k and x can go alone; g and k cannot
        // go together. By saving the order is g (5), k (3), x (1): g goes, k then turns the answer and stays, x goes.
        const letters = ["g", "h", "k", "x"];
        const keeps = (off: string) =>
            !(off.includes("g") && off.includes("k")) && !off.includes("h");
        const { live, lived } = arms(keeps, { g: 5, k: 3, x: 1 });
        return reduce(letters, live).then((off) => {
            expect(off).toBe("gx");
            expectReduced(letters, off, keeps);
            // Four alone, the three together, k and x beside g, and the two that are left beside the set.
            expect(lived.map(({ round }) => round)).toEqual([1, 1, 1, 1, 2, 2, 2, 3, 3]);
        });
    });

    test("a default that can go only once another has gone joins the set in a further round", () => {
        // p turns an answer while q is on, and none once q is off.
        const letters = ["p", "q", "r"];
        const keeps = (off: string) => !off.includes("p") || off.includes("q");
        const { live } = arms(keeps);
        return reduce(letters, live).then((off) => {
            expect(off).toBe("pqr");
            expectReduced(letters, off, keeps);
        });
    });

    test("where nothing can go, the set is empty", () => {
        const letters = ["a", "b"];
        const keeps = (off: string) => off === "";
        const { live, lived } = arms(keeps);
        return reduce(letters, live).then((off) => {
            expect(off).toBe("");
            expect(lived).toHaveLength(2 + 1 + 2);
        });
    });
});
