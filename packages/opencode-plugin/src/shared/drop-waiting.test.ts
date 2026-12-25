import { describe, expect, it } from "bun:test";
import { type DropWaitingInput, dropWaitingMessages, parseDropWaitingArgs } from "./drop-waiting";
import { parseMemoryListArgs } from "./memory-list";

/** A daemon in whose queues `here` and `elsewhere` messages wait. */
function daemon(here: number, elsewhere: number) {
    const sent: Array<{ all: boolean; preview: boolean }> = [];
    const call = async (body: { all: boolean; preview: boolean }) => {
        sent.push(body);
        const answer = body.all
            ? { count: here + elsewhere, elsewhere: 0 }
            : { count: here, elsewhere };
        if (!body.preview) {
            here = 0;
            if (body.all) elsewhere = 0;
        }
        return { state: body.preview ? "waiting" : "dropped", ...answer };
    };
    return { sent, call };
}

async function answerTo(line: string, input: Partial<DropWaitingInput>) {
    const parsed = parseDropWaitingArgs(line);
    if (!parsed?.ok) throw new Error(`not parsed: ${line}`);
    return dropWaitingMessages({
        args: parsed.args,
        harness: "Pi",
        call: async () => ({}),
        isCancelled: () => false,
        ...input,
    });
}

describe("drop-waiting", () => {
    it("reads its two words once each and leaves the other forms alone", () => {
        for (const [line, all, confirmed] of [
            ["drop-waiting", false, false],
            [" Drop_Waiting  --yes ", false, true],
            ["drop-waiting all", true, false],
            ["drop-waiting --yes all", true, true],
        ] as const) {
            expect(parseDropWaitingArgs(line)).toEqual({ ok: true, args: { all, confirmed } });
            expect(parseMemoryListArgs(line)).toBeUndefined();
        }
        for (const line of ["drop-waiting al", "drop-waiting all all", "drop-waiting mem_1"]) {
            expect(parseDropWaitingArgs(line)).toMatchObject({ ok: false });
        }
        for (const line of ["", "list drop-waiting", "drop", "mark_stale drop-waiting"]) {
            expect(parseDropWaitingArgs(line)).toBeUndefined();
        }
    });

    it("counts first, drops nothing without a yes, and names the line that is one", async () => {
        const { sent, call } = daemon(3, 5);
        const asked = await answerTo("drop-waiting", { call });
        expect(asked).toEqual({
            kind: "needs_confirmation",
            text: "## Eidnara Memory: Confirmation Needed\n\nDrop 3 messages of this project that wait to be read for memory? A long one counts as several. Nothing of them is remembered.\n\nNothing was dropped. To drop them, run:\n/eidnara-memory-mark drop-waiting --yes",
        });
        const everywhere = await answerTo("drop-waiting all", { call });
        expect(everywhere?.text).toContain("Drop 8 messages of all your projects in Pi that wait");
        expect(everywhere?.text).toEndWith("\n/eidnara-memory-mark drop-waiting all --yes");
        const declined = await answerTo("drop-waiting", { call, confirm: async () => false });
        expect(declined?.kind).toBe("declined");
        expect(sent.map(({ preview }) => preview)).toEqual([true, true, true]);
    });

    it("drops behind a yes and says what waits elsewhere and what no command stops", async () => {
        const { sent, call } = daemon(1, 2);
        const questions: string[] = [];
        const confirm = async (title: string, question: string) => {
            questions.push(title, question);
            return true;
        };
        const dropped = await answerTo("drop-waiting", { call, confirm });
        expect(questions).toEqual([
            "Drop 1 message",
            "Drop 1 message of this project that waits to be read for memory? It can be a part of a longer one. Nothing of it is remembered.",
        ]);
        expect(dropped).toEqual({
            kind: "dropped",
            text: "## Eidnara Memory: Dropped\n\n1 message dropped. It can be a part of a longer one. No memory is made of it.\n\n2 more wait in other projects. To drop these too, run:\n/eidnara-memory-mark drop-waiting all\n\nPi still has its sessions: one that you open again sends its history to the model that you then use.",
        });
        expect(sent).toEqual([
            { all: false, preview: true },
            { all: false, preview: false },
        ]);

        const nothing = await answerTo("drop-waiting", { call });
        expect(nothing?.kind).toBe("nothing_waits");
        expect(nothing?.text).toContain("2 more wait in other projects.");
        const rest = await answerTo("drop-waiting all --yes", { call });
        expect(rest?.text).toContain("2 messages dropped. A long one counts as several.");
        expect(rest?.text).not.toContain("other projects");
        expect(sent.at(-1)).toEqual({ all: true, preview: false });
    });

    it("says after a lost answer that messages may be gone, and before it that none is", async () => {
        const lost = async () => {
            throw new Error("the daemon went away");
        };
        const refused = async () => ({ state: "store_failed" });
        for (const call of [lost, refused]) {
            const counted = await answerTo("drop-waiting", { call });
            expect(counted?.kind).toBe("failed");
            expect(counted?.text).toContain("Nothing was dropped.");
            const dropped = await answerTo("drop-waiting --yes", { call });
            expect(dropped?.text).toContain("some of the messages may be");
            expect(dropped?.text).not.toContain("Nothing was dropped.");
            expect(dropped?.text.endsWith("the daemon went away")).toBe(call === lost);
        }
    });

    it("drops nothing for a session that is gone, also where it went during the question", async () => {
        const { sent, call } = daemon(1, 0);
        const gone = await answerTo("drop-waiting --yes", { call, isCancelled: () => true });
        expect(gone).toBeUndefined();
        let left = false;
        const confirm = async () => {
            left = true;
            return true;
        };
        const during = await answerTo("drop-waiting", { call, confirm, isCancelled: () => left });
        expect(during).toBeUndefined();
        expect(sent).toEqual([{ all: false, preview: true }]);
    });
});
