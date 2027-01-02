import { describe, expect, it } from "bun:test";
import { parseReturnedArgs, type ReturnedInput, takeSessionBack } from "./returned-session";

const TAKEN_BACK =
    "## Eidnara Memory: Session Taken Back\n\nEidnara takes memory from this session again, also from what was said in it ahead of its delete. Deleting it again ends that.";

/** The answer where the daemon says `state`, with the order of the word and of the new offer. */
async function answered(state: unknown, input: Partial<ReturnedInput> = {}) {
    const order: string[] = [];
    const answer = await takeSessionBack({
        harness: "OpenCode",
        call: async () => {
            order.push("word");
            return { state, session_id: "ses" };
        },
        offerAgain: async () => {
            order.push("offer");
            return 2;
        },
        isCancelled: () => false,
        ...input,
    });
    return { answer, order };
}

describe("returned", () => {
    it("reads its one word alone and leaves the other forms to their own", () => {
        expect(parseReturnedArgs(" Returned ")).toEqual({ ok: true });
        for (const other of ["", "list returned", "drop-waiting", "mark_stale returned"])
            expect(parseReturnedArgs(other)).toBeUndefined();
        // A word behind it could be an id that the user means to name, and the line takes the session that it is typed in.
        for (const wrong of ["returned ses-1", "returned --yes"])
            expect(parseReturnedArgs(wrong)).toEqual({
                ok: false,
                message: "Usage: /eidnara-memory-mark returned",
            });
    });

    it("hands the session's messages in again behind the daemon's yes, and says how many may be read", async () => {
        // Fails where the offer goes ahead of the word, which the daemon would answer with nothing stored.
        const { answer, order } = await answered("returned");
        expect(order).toEqual(["word", "offer"]);
        expect(answer).toEqual({
            kind: "returned",
            text: `${TAKEN_BACK}\n\n2 messages from its last 48 hours may now be read for memory. A long one counts as several.`,
        });
        for (const [taken, says] of [
            [
                1,
                "1 message from its last 48 hours may now be read for memory. It can be a part of a longer one.",
            ],
            [0, "None of its messages from the last 48 hours was left to hand in."],
            [undefined, "Its messages were not handed in just now."],
        ] as const) {
            const offered = await answered("returned", { offerAgain: async () => taken });
            expect(offered.answer?.text).toStartWith(`${TAKEN_BACK}\n\n${says}`);
        }
        const inPi = await answered("returned", { harness: "Pi" });
        expect(inPi.answer?.text).toEndWith(
            "What the agent said in it is handed in with your next request.",
        );
    });

    it("says that nothing was held back, and offers nothing, where the daemon keeps nothing out", async () => {
        const { answer, order } = await answered("not_deleted");
        expect(order).toEqual(["word"]);
        expect(answer?.kind).toBe("not_deleted");
        expect(answer?.text).toStartWith(
            "## Eidnara Memory: Nothing Was Held Back\n\nNo delete of this session holds its messages back in this folder under this name, so nothing was changed.",
        );
    });

    it("claims nothing where no answer says so, and names the line to type again", async () => {
        const fails = async () => {
            throw new Error("the daemon is gone");
        };
        for (const { answer, order } of [
            await answered("store_failed"),
            await answered("a later word"),
            await answered(undefined, { call: fails }),
        ]) {
            expect(order).not.toContain("offer");
            expect(answer?.kind).toBe("failed");
            expect(answer?.text).toContain("\n/eidnara-memory-mark returned");
            expect(answer?.text).not.toContain("takes memory from this session again");
        }
    });

    it("says nothing to a session that is gone, and sends nothing for one", async () => {
        const gone = await answered("returned", { isCancelled: () => true });
        expect(gone).toEqual({ answer: undefined, order: [] });
        let asked = 0;
        const left = await answered("returned", { isCancelled: () => asked++ > 0 });
        expect(left).toEqual({ answer: undefined, order: ["word"] });
    });
});
