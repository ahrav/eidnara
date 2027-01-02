import { describe, expect, it } from "bun:test";
import { HostCallError } from "./host-client/errors";
import { parseReturnedArgs, type ReturnedInput, takeSessionBack } from "./returned-session";

const ELSEWHERE =
    "What a delete for other folders alone, or under another name, took stays out here too. For that, type /eidnara-memory-mark returned in one of those folders, under that name.";
const TAKEN_BACK = `## Eidnara Memory: Session Taken Back\n\nThe delete of this session keeps none of its messages out of memory here any more, also none that came ahead of it. Deleting it again ends that. ${ELSEWHERE}`;
const NOTHING_RELEASED = `## Eidnara Memory: Nothing Released Here\n\nEidnara's daemon found no delete of this session in this folder under this name, so it changed nothing. ${ELSEWHERE}`;

/** The answer where the daemon says `state`, with the order of the word and of the new offer. */
async function answered(state: unknown, input: Partial<ReturnedInput> = {}) {
    const order: string[] = [];
    const answer = await takeSessionBack({
        harness: "OpenCode",
        sessionId: "ses",
        projectRoot: "/project",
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

    it("hands the session's messages in again behind the daemon's yes, and says how many are queued", async () => {
        // Fails where the offer goes ahead of the word, which the daemon would answer with nothing stored, and where the
        // text takes a job for a message that was not read yet, or none for one that was not handed in.
        const { answer, order } = await answered("returned");
        expect(order).toEqual(["word", "offer"]);
        expect(answer).toEqual({
            kind: "returned",
            text: `${TAKEN_BACK}\n\n2 messages from its last 48 hours are queued to be read for memory now, or were known to Eidnara before. A long one counts as several.`,
        });
        for (const [taken, says] of [
            [
                1,
                "1 message from its last 48 hours is queued to be read for memory now, or was known to Eidnara before. It can be a part of a longer one.",
            ],
            [0, "None of its messages from the last 48 hours was queued just now."],
            [
                undefined,
                "The hand-in of its messages from the last 48 hours did not come to its end just now. Some of them may have been taken.",
            ],
        ] as const) {
            const offered = await answered("returned", { offerAgain: async () => taken });
            expect(offered.answer?.text).toStartWith(`${TAKEN_BACK}\n\n${says}`);
        }
        const inPi = await answered("returned", { harness: "Pi" });
        expect(inPi.answer?.text).toEndWith(
            "Older text of the agent's that is still in the conversation can be handed in with your next request.",
        );
    });

    it("offers nothing where the daemon found no delete to end, and does not say that none keeps a message out", async () => {
        const { answer, order } = await answered("not_deleted");
        expect(order).toEqual(["word"]);
        expect(answer).toEqual({ kind: "not_deleted", text: NOTHING_RELEASED });
    });

    it("offers the messages again at the line behind one with no answer, and where this process held the session itself", async () => {
        // The daemon can have taken the session back behind the lost answer. Fails where the next line goes by its
        // "not_deleted" alone, where a line of another session or folder is owed the offer, and where a clear no is.
        const text = `${NOTHING_RELEASED}\n\n2 messages from its last 48 hours`;
        const lost = async () => {
            throw new Error("the connection ended");
        };
        const unsent = async () => {
            throw new HostCallError("not_sent", "no connection");
        };
        const owes = async (input: Partial<ReturnedInput> = {}) =>
            (await answered("not_deleted", input)).order.includes("offer");
        await answered(undefined, { call: lost });
        expect([await owes({ sessionId: "another" }), await owes({ projectRoot: "/b" })]).toEqual([
            false,
            false,
        ]);
        for (const lose of [lost, async () => ({ state: "a later word" })]) {
            await answered(undefined, { call: lose });
            const { answer, order } = await answered("not_deleted");
            expect(order).toEqual(["word", "offer"]);
            expect(answer?.kind).toBe("not_deleted");
            expect(answer?.text).toStartWith(text);
            expect(await owes()).toBe(false);
        }
        await answered("store_failed");
        expect(await owes()).toBe(false);
        await answered(undefined, { call: unsent });
        expect(await owes()).toBe(false);
        await answered(undefined, { call: lost });
        await answered("returned");
        expect(await owes()).toBe(false);
        expect(await owes({ wasHeldHere: true })).toBe(true);
        // Another folder's or name's answer pays nothing of this one's, nor does a line that failed.
        await answered(undefined, { call: lost });
        expect(await owes({ projectRoot: "/b" })).toBe(false);
        expect(await owes({ person: "another" })).toBe(false);
        await answered("store_failed");
        expect(await owes()).toBe(true);
        await answered(undefined, { call: unsent, wasHeldHere: true });
        expect(await owes()).toBe(true);
        expect(await owes()).toBe(false);
        // However many others are owed one, and where the offer does not come to its end.
        for (let index = 0; index < 100; index += 1)
            await answered(undefined, { call: lost, sessionId: `ses-${index}` });
        expect(await owes({ sessionId: "ses-0" })).toBe(true);
        await answered(undefined, { call: lost });
        const unfinished = await answered("not_deleted", { offerAgain: async () => undefined });
        expect(unfinished.answer?.text).toContain("did not come to its end just now");
        expect(unfinished.answer?.text).not.toContain("offered again");
    });

    it("sends the word to each folder that a delete goes to, and says that the session is back where one had it", async () => {
        // Fails where the session's own folder answers for the others, and where one that failed behind another's yes leaves
        // the next line with nothing owed.
        const word = async (states: Record<string, unknown>) => {
            const asked: string[] = [];
            const call = async (root: string) => {
                asked.push(root);
                const state = states[root];
                if (state instanceof Error) throw state;
                return { state };
            };
            const { answer, order } = await answered(undefined, {
                call,
                otherRoots: ["/project/inner"],
            });
            return { asked, kind: answer?.kind, offers: order.length };
        };
        const asked = ["/project/inner", "/project"];
        const no = "not_deleted";
        for (const [inner, own, kind, offers] of [
            ["returned", no, "returned", 1],
            [no, "returned", "returned", 1],
            [no, no, "not_deleted", 0],
        ] as const)
            expect(await word({ "/project/inner": inner, "/project": own })).toEqual({
                asked,
                kind,
                offers,
            });
        for (const failure of ["store_failed", new HostCallError("not_sent", "no connection")]) {
            const failed = await word({ "/project/inner": "returned", "/project": failure });
            expect(failed).toEqual({ asked, kind: "failed", offers: 0 });
            const next = await word({ "/project/inner": no, "/project": no });
            expect(next).toEqual({ asked, kind: "not_deleted", offers: 1 });
        }
        const stops = await word({ "/project/inner": "store_failed", "/project": "returned" });
        expect(stops).toEqual({ asked: ["/project/inner"], kind: "failed", offers: 0 });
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
            expect(answer?.text).not.toContain("keeps none of its messages out");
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
