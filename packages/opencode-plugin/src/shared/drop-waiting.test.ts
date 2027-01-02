import { describe, expect, it } from "bun:test";
import {
    type DropWaitingBody,
    type DropWaitingInput,
    dropWaitingMessages,
    parseDropWaitingArgs,
} from "./drop-waiting";
import { parseMemoryListArgs } from "./memory-list";

const THROUGH = "812-9f3c5a7e1b2d4068";

/** A daemon in whose queues `here` and `elsewhere` messages wait, and `later` ones once it has counted. Of what a model has
 * read `prepared` more wait in the project. */
function daemon(here: number, elsewhere: number, later = 0, prepared = 0) {
    const sent: DropWaitingBody[] = [];
    const call = async (body: DropWaitingBody) => {
        sent.push(body);
        const answer = body.all
            ? { count: here + elsewhere, elsewhere: 0, prepared }
            : { count: here, elsewhere, prepared };
        if (body.preview) {
            return {
                state: "waiting",
                ...answer,
                ...(answer.count > 0 ? { through: THROUGH } : {}),
            };
        }
        const since = body.through === undefined ? 0 : later;
        here = 0;
        if (body.all) elsewhere = 0;
        return { state: "dropped", since, ...answer };
    };
    return { sent, call };
}

async function answerTo(line: string, input: Partial<DropWaitingInput>) {
    const parsed = parseDropWaitingArgs(line);
    if (!parsed?.ok) throw new Error(`not parsed: ${line}`);
    return dropWaitingMessages({
        args: parsed.args,
        project: "/work/a",
        harness: "Pi",
        call: async () => ({}),
        isCancelled: () => false,
        ...input,
    });
}

describe("drop-waiting", () => {
    it("reads its words once each and leaves the other forms alone", () => {
        for (const [line, all, read, confirmed] of [
            ["drop-waiting", false, false, false],
            [" Drop_Waiting  --yes ", false, false, true],
            ["drop-waiting all", true, false, false],
            ["drop-waiting --yes all", true, false, true],
            ["drop-waiting read", false, true, false],
            ["drop-waiting --yes READ", false, true, true],
        ] as const) {
            const args = { all, read, confirmed };
            expect(parseDropWaitingArgs(line)).toEqual({ ok: true, args });
            expect(parseMemoryListArgs(line)).toBeUndefined();
        }
        expect(parseDropWaitingArgs(`drop-waiting all up-to-${THROUGH} --yes`)).toEqual({
            ok: true,
            args: { all: true, read: false, confirmed: true, through: THROUGH },
        });
        for (const line of [
            "drop-waiting al",
            "drop-waiting all all",
            "drop-waiting all read",
            "drop-waiting read read --yes",
            "drop-waiting mem_1",
            `drop-waiting up-to-${THROUGH}`,
            `drop-waiting up-to-${THROUGH} up-to-${THROUGH} --yes`,
            "drop-waiting up-to-812 --yes",
            "drop-waiting up-to-812-9f3c --yes",
            "drop-waiting up-to-0812-9f3c5a7e1b2d4068 --yes",
        ]) {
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
            text: '## Eidnara Memory: Confirmation Needed\n\nDrop 3 messages of this project in Pi ("/work/a") that wait to be read for memory? A long one counts as several. One that a model gives back before you answer is dropped as well, but for one whose memory waits to be saved by then. A memory that was saved before the drop stays. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. A fork that you made of it can offer them again. The drop keeps a model from reading them for memory, but for one that is at a model already. Where Eidnara manages a session\'s context window, their words also stay in that session\'s stored history in Eidnara\'s store until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".\n\nNothing was dropped. To drop them, run:\n/eidnara-memory-mark drop-waiting up-to-812-9f3c5a7e1b2d4068 --yes',
        });
        const everywhere = await answerTo("drop-waiting all", { call });
        expect(everywhere?.text).toContain("Drop 8 messages of all your projects in Pi that wait");
        expect(everywhere?.text).toEndWith(
            "\n/eidnara-memory-mark drop-waiting all up-to-812-9f3c5a7e1b2d4068 --yes",
        );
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
            'Drop 1 message of this project in Pi ("/work/a") that waits to be read for memory? It can be a part of a longer one. One that a model gives back before you answer is dropped as well, but for one whose memory waits to be saved by then. A memory that was saved before the drop stays. Capture makes no memory of it, also when its session is opened again within 30 days. A fork that you made of that session can offer it again. The drop keeps a model from reading it for memory, unless it is at a model already. Where Eidnara manages a session\'s context window, its words also stay in that session\'s stored history in Eidnara\'s store until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".',
        ]);
        expect(dropped).toEqual({
            kind: "dropped",
            text: '## Eidnara Memory: Dropped\n\n1 message of this project in Pi ("/work/a") dropped. It can be a part of a longer one. Capture makes no memory of it, also when its session is opened again within 30 days. A fork that you made of that session can offer it again. The drop keeps a model from reading it for memory, unless it is at a model already. Where Eidnara manages a session\'s context window, its words also stay in that session\'s stored history in Eidnara\'s store until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".\n\n2 more wait in other projects. To drop these too, run:\n/eidnara-memory-mark drop-waiting all\n\nA message that was already on its way to a model is not stopped. A memory that was saved before the drop stays. The drop changes no setting: what Eidnara takes in from now on, also a message that you typed a moment ago, goes the way it went before.\n\nPi still has its sessions: one that you open again sends its history to the model that you then use.',
        });
        expect(sent).toEqual([
            { all: false, preview: true },
            { all: false, preview: false, through: THROUGH },
        ]);

        const nothing = await answerTo("drop-waiting", { call });
        expect(nothing?.kind).toBe("nothing_waits");
        expect(nothing?.text).toContain(
            'No message of this project in Pi ("/work/a") waits to be read for memory.\n\n2 more wait in other projects.',
        );
        const rest = await answerTo("drop-waiting all --yes", { call });
        expect(rest?.text).toContain(
            "2 messages of all your projects in Pi dropped. A long one counts as several.",
        );
        expect(rest?.text).not.toContain("other projects");
        expect(sent.at(-1)).toEqual({ all: true, preview: false });
    });

    it("says in the question and in the receipt which review reads on, or that nobody could tell", async () => {
        for (const [count, them] of [
            [1, "it"],
            [2, "them"],
        ] as const) {
            const reads = `can still send ${them} to its model and change a memory by ${them}.`;
            const unanswered = ` Eidnara could not tell whether a review is on. One that is on ${reads}`;
            for (const [reviewOf, sentence] of [
                ["sessions", ` The review of sessions ${reads}`],
                ["memories", ` The review of memories ${reads}`],
                ["unanswered", unanswered],
                ["files", undefined],
                [undefined, undefined],
            ]) {
                const { call } = daemon(count, 0);
                const review = reviewOf === undefined ? {} : { review_of: reviewOf };
                let question = "";
                const answer = await answerTo("drop-waiting", {
                    call: async (body) => ({ ...(await call(body)), ...review }),
                    confirm: async (_title, text) => {
                        question = text;
                        return true;
                    },
                });
                expect(answer?.kind).toBe("dropped");
                for (const text of [question, answer?.text ?? ""]) {
                    expect(text).toContain(`Capture makes no memory of ${them}, `);
                    expect(text).not.toContain("No memory");
                    if (sentence === undefined) expect(text).not.toContain("review");
                    // Behind the word on models: what a review can still send is the exception to it.
                    else
                        expect(text).toContain(
                            `"Deleting what is stored of one Pi session".${sentence}`,
                        );
                }
            }
        }
    });

    it("says in the question and in the receipt where the harness's sessions keep the words", async () => {
        const inOpenCode = "until you delete the session in OpenCode.";
        const inPi =
            'until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".';
        for (const [harness, until, otherwise] of [
            ["OpenCode", inOpenCode, inPi],
            ["Pi", inPi, inOpenCode],
        ] as const) {
            for (const [count, stays] of [
                [
                    1,
                    "The drop keeps a model from reading it for memory, unless it is at a model already. Where Eidnara manages a session's context window, its words also stay in that session's stored history in Eidnara's store",
                ],
                [
                    4,
                    "The drop keeps a model from reading them for memory, but for one that is at a model already. Where Eidnara manages a session's context window, their words also stay in that session's stored history in Eidnara's store",
                ],
            ] as const) {
                const { call } = daemon(count, 0);
                const question = await answerTo("drop-waiting", { call, harness });
                const receipt = await answerTo("drop-waiting --yes", { call, harness });
                expect([question?.kind, receipt?.kind]).toEqual(["needs_confirmation", "dropped"]);
                for (const answer of [question, receipt]) {
                    expect(answer?.text).toContain(` ${stays} ${until}\n\n`);
                    expect(answer?.text).not.toContain(otherwise);
                }
            }
        }
    });

    it("drops what the question counted, and says how many came since", async () => {
        const yes = `drop-waiting up-to-${THROUGH} --yes`;
        for (const [here, later, text] of [
            [2, 1, "1 message waits that this yes does not cover. To be asked about it, run:\n"],
            [0, 3, "3 messages wait that this yes does not cover. To be asked about them, run:\n"],
        ] as const) {
            const { sent, call } = daemon(here, 0, later);
            const answer = await answerTo(yes, { call });
            expect(sent).toEqual([{ all: false, preview: false, through: THROUGH }]);
            expect(answer?.kind).toBe(here === 0 ? "nothing_waits" : "dropped");
            expect(answer?.text).toContain(`${text}/eidnara-memory-mark drop-waiting`);
            expect(answer?.text).not.toContain("No message of this project");
        }
    });

    it("tells behind a yes that a memory saved meanwhile stays, where the counted message waits no more", async () => {
        for (const [since, none] of [
            [0, 'No message of this project in Pi ("/work/a") waits to be read for memory.'],
            [2, "None of the messages that this yes covers waits any more."],
        ] as const) {
            const answer = await answerTo("drop-waiting", {
                call: async ({ preview }) =>
                    preview
                        ? {
                              state: "waiting",
                              count: 1,
                              elsewhere: 0,
                              prepared: 0,
                              through: THROUGH,
                          }
                        : { state: "dropped", count: 0, elsewhere: 0, prepared: 0, since },
                confirm: async () => true,
            });
            expect(answer?.kind).toBe("nothing_waits");
            expect(answer?.text).toContain(
                `${none} A memory that was saved before the drop stays.`,
            );
        }
    });

    it("takes an answer without whole counts for no answer", async () => {
        const whole = { count: 0, elsewhere: 0, since: 0, prepared: 0 };
        for (const wrong of [
            { since: undefined },
            { since: -1 },
            { count: -1 },
            { count: 0.5 },
            { elsewhere: 2 ** 53 },
            { prepared: undefined },
            { prepared: -1 },
        ]) {
            const dropped = await answerTo(`drop-waiting up-to-${THROUGH} --yes`, {
                call: async () => ({ state: "dropped", ...whole, ...wrong }),
            });
            expect(dropped?.kind).toBe("failed");
            expect(dropped?.text).toContain("some of the messages may be");
            if ("since" in wrong) continue;
            const sent: DropWaitingBody[] = [];
            const counted = await answerTo("drop-waiting", {
                call: async (body) => {
                    sent.push(body);
                    return { state: "waiting", ...whole, through: THROUGH, ...wrong };
                },
                confirm: async () => true,
            });
            expect(counted?.kind).toBe("failed");
            expect(sent).toEqual([{ all: false, preview: true }]);
        }
    });

    it("says in the question, in the receipt and where nothing waits which messages a drop leaves", async () => {
        for (const [prepared, all, says] of [
            [
                1,
                false,
                "1 message that a model has read already stays, and a memory of it can still be saved. To drop it too, run:",
            ],
            [
                2,
                true,
                "2 messages that a model has read already stay, and a memory of them can still be saved. To drop them too, type this line in a session of each of their projects:",
            ],
        ] as const) {
            const line = all ? "drop-waiting all" : "drop-waiting";
            const { call } = daemon(3, 0, 0, prepared);
            let question = "";
            const dropped = await answerTo(line, {
                call,
                confirm: async (_title, text) => {
                    question = text;
                    return true;
                },
            });
            const unasked = await answerTo(line, { call: daemon(3, 0, 0, prepared).call });
            const nothing = await answerTo(line, { call });
            const kinds = [dropped, unasked, nothing].map((answer) => answer?.kind);
            expect(kinds).toEqual(["dropped", "needs_confirmation", "nothing_waits"]);
            for (const text of [question, dropped?.text, unasked?.text, nothing?.text])
                expect(text).toContain(`\n\n${says}\n/eidnara-memory-mark drop-waiting read`);
        }
    });

    it("drops what a model has read by a word of its own, behind a question of its own", async () => {
        const sent: DropWaitingBody[] = [];
        const call = async (body: DropWaitingBody) => {
            sent.push(body);
            return body.preview
                ? { state: "waiting", count: 2, elsewhere: 1, through: THROUGH }
                : { state: "dropped", count: 2, since: 1, elsewhere: 1 };
        };
        const asked = await answerTo("drop-waiting read", { call });
        expect(asked).toEqual({
            kind: "needs_confirmation",
            text: '## Eidnara Memory: Confirmation Needed\n\nDrop 2 messages of this project in Pi ("/work/a") that a model has read and that can still become memories? A long one counts as several. A memory that was saved before the drop stays. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. A fork that you made of it can offer them again. The model that read them has had their words. Where Eidnara manages a session\'s context window, their words also stay in that session\'s stored history in Eidnara\'s store until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".\n\nNothing was dropped. To drop them, run:\n/eidnara-memory-mark drop-waiting read up-to-812-9f3c5a7e1b2d4068 --yes',
        });
        const yes = `drop-waiting read up-to-${THROUGH} --yes`;
        const dropped = await answerTo(yes, { call });
        expect(sent).toEqual([
            { all: false, preview: true, prepared: true },
            { all: false, preview: false, prepared: true, through: THROUGH },
        ]);
        expect(dropped?.kind).toBe("dropped");
        expect(dropped?.text).toContain(
            "\n\n1 message waits that this yes does not cover. To be asked about it, run:\n/eidnara-memory-mark drop-waiting read\n\n1 more waits in other projects. To drop it too, type this line in a session of its project:\n/eidnara-memory-mark drop-waiting read\n\nA memory that was saved before the drop stays. The drop changes no setting",
        );
        expect(dropped?.text).not.toContain("on its way to a model");

        const none = await answerTo("drop-waiting read", {
            call: async () => ({ state: "waiting", count: 0, elsewhere: 0 }),
        });
        expect(none?.text).toBe(
            '## Eidnara Memory: Nothing Waits\n\nNo message of this project in Pi ("/work/a") that a model has read waits for its memory to be saved.\n\nTo be asked about those that wait to be read, run:\n/eidnara-memory-mark drop-waiting',
        );
        for (const [state, says] of [
            ["outdated", "This yes does not fit the messages that wait now."],
            ["busy", "so the drop did not begin."],
        ] as const) {
            const held = await answerTo(yes, { call: async () => ({ state }) });
            expect(held?.kind).toBe(state);
            expect(held?.text).toContain(says);
            expect(held?.text).toEndWith(
                "Nothing was dropped. To be asked again, run:\n/eidnara-memory-mark drop-waiting read",
            );
        }
    });

    it("asks for no one project where the harness named none, and drops those of all", async () => {
        for (const line of ["drop-waiting", "drop-waiting --yes", "drop-waiting read"]) {
            const { sent, call } = daemon(2, 1);
            const answer = await answerTo(line, { call, project: undefined });
            expect(answer?.text).toEndWith(`/eidnara-memory-mark ${line.replace(" --yes", "")}`);
            expect(sent).toEqual([]);
            expect(answer?.kind).toBe("no_project");
            expect(answer?.text).toContain("Nothing was dropped.");
        }
        const { call } = daemon(2, 1);
        const all = await answerTo("drop-waiting all --yes", { call, project: undefined });
        expect(all?.kind).toBe("dropped");
    });

    it("drops nothing by a count of an earlier daemon, or by one that names no bound", async () => {
        const outdated = await answerTo(`drop-waiting all up-to-${THROUGH} --yes`, {
            call: async () => ({ state: "outdated" }),
        });
        expect(outdated?.kind).toBe("outdated");
        expect(outdated?.text).toContain("Nothing was dropped. To be asked again, run:");
        expect(outdated?.text).toEndWith("\n/eidnara-memory-mark drop-waiting all");
        const sent: DropWaitingBody[] = [];
        const unbound = await answerTo("drop-waiting", {
            call: async (body) => {
                sent.push(body);
                return { state: "waiting", count: 2, elsewhere: 0, prepared: 0 };
            },
            confirm: async () => true,
        });
        expect(unbound?.kind).toBe("failed");
        expect(sent).toEqual([{ all: false, preview: true }]);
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
            const all = await answerTo("drop-waiting all --yes", { call });
            for (const [answer, again] of [
                [dropped, "/eidnara-memory-mark drop-waiting"],
                [all, "/eidnara-memory-mark drop-waiting all"],
            ] as const)
                expect(answer?.text).toContain(
                    `To see how many still wait, run:\n${again}\nIt drops none without your yes.`,
                );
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
