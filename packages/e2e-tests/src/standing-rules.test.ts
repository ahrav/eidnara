import { describe, expect, it } from "bun:test";
import type { Arm } from "./ab-eval/arms";
import { memoryStages, retrievalStage } from "./ab-eval/compare";
import type { CapturedBedrockRequest } from "./bedrock-peer/server";
import {
    ASKED,
    foldHeading,
    laterSession,
    memoryBlock,
    RULE,
    requestsFor,
    shownAs,
    standingRules,
    state,
    storedAndLeftOut,
    storedStatements,
    type Talk,
} from "./standing-rules";

const block = (rule: string, section = "PROJECT_RULES") =>
    `<project-memory>\n<${section}>\n1: ${rule}\n</${section}>\n</project-memory>`;
const history = (heading: string) =>
    `<session-history>\n${heading}\nwhat was done\n</session-history>\n`;
const GUIDANCE = "What stands in <project-memory> is lasting, and <session-history> is a fold.";

function request(messages: string, lastUser: string, system = GUIDANCE): CapturedBedrockRequest {
    return {
        caller: "conversation",
        request: { system, messages, lastUser },
    } as unknown as CapturedBedrockRequest;
}

/** A harness whose requests show a fold from the one with the number `foldAt` on. */
function fakeTalk(foldAt: number): Talk & { readonly typed: string[] } {
    const typed: string[] = [];
    const peer = { requests: [] as CapturedBedrockRequest[], captures: undefined };
    const host = {
        contextRequest: async (_: unknown, { method }: { method: string }) =>
            method === "kernel.read"
                ? {
                      rows: [
                          {
                              object: { domain_id: "memory" },
                              visibility: "visible",
                              decision: { payload: { summary: shownAs(RULE) } },
                          },
                          { object: { domain_id: "statement" }, visibility: "visible" },
                      ],
                  }
                : { pending: 0, completed: 2, failed: 0, history_segment_count: 1 },
    };
    return {
        typed,
        host: host as unknown as Talk["host"],
        peer: peer as unknown as Talk["peer"],
        open: async () => "s",
        async prompt(text) {
            typed.push(text);
            const fold = typed.length >= foldAt ? history("## 1-5 · messages 1 to 5") : "";
            peer.requests.push(request(`${fold}${block(shownAs(RULE))}\n${text}`, text));
        },
        identity: (session) => ({ project_root: "/p", harness: "pi", session }),
        diagnostics: () => "",
    };
}

describe("standing rules", () => {
    it("reads the block that was sent, and not the tag in the guidance or a rule outside the block", () => {
        expect(memoryBlock(request(`${block("a")}\n${RULE.stated}`, ""))).toBe(
            "<project-memory>\n<PROJECT_RULES>\n1: a\n</PROJECT_RULES>\n",
        );
        expect(memoryBlock(request("no block", ""))).toBe("");
        expect(memoryBlock(request("hello", "", `${GUIDANCE}\n${block("b")}`))).toContain("1: b");
    });

    it("counts a rule in the section on rules alone, and only whole", () => {
        const rule = shownAs(RULE);
        expect(standingRules(request(block(rule), ""))).toContain(rule);
        for (const elsewhere of [
            block(rule, "CURRENT_WORK"),
            block(`contested by "${rule}"`),
            block(`${rule} Not on Fridays.`),
            `${block("a")}\n<PROJECT_RULES>\n1: ${rule}\n</PROJECT_RULES>`,
            rule,
        ])
            expect(standingRules(request(elsewhere, "")), elsewhere).not.toContain(rule);
    });

    it("tells a fold by the history that the scripted summary wrote, with its messages gone", () => {
        const fold = history("## 1-12 · messages 1 to 12");
        expect(foldHeading(request(`${fold}go on`, ""))).toBe("1-12");
        for (const none of [
            "## 1-12 · messages 1 to 12",
            history("## 1-12 · another title"),
            `${fold}filler turn 1: ballast`,
        ])
            expect(foldHeading(request(none, "")), none).toBeUndefined();
    });

    it("takes OpenCode's call for a title for no request of the session", () => {
        const peer = {
            requests: [
                request("ask", "ask", "You are a title generator."),
                request("ask", "ask"),
                { ...request("ask", "ask"), caller: "memory_capture" },
            ],
        } as unknown as Talk["peer"];
        expect(requestsFor(peer, "ask")).toEqual([peer.requests[1] as CapturedBedrockRequest]);
    });

    it("types each rule by itself and returns what memory holds", async () => {
        const talk = fakeTalk(99);
        const stored = await state(talk, [RULE, ASKED]);
        expect(talk.typed).toEqual([RULE.typed, ASKED.typed]);
        expect(talk.peer.captures?.map(({ quote }) => quote)).toEqual([RULE.quote, ASKED.quote]);
        expect([...stored]).toEqual([[shownAs(RULE), "visible"]]);
    });

    it("returns the first request and two behind a fold, and never says a rule", async () => {
        const talk = fakeTalk(14);
        const { first, behindFold } = await laterSession(talk);
        expect(foldHeading(first)).toBeUndefined();
        expect(behindFold.map(foldHeading)).toEqual(["1-5", "1-5"]);
        expect(new Set(behindFold).size).toBe(2);
        expect(talk.typed.join("\n")).not.toContain("zq17");
    });

    it("is no pass where no request used a fold", async () => {
        await expect(laterSession(fakeTalk(99))).rejects.toThrow("NOT READ: 0 of two");
    });
});

describe("storedStatements", () => {
    const read = (answer: object) =>
        storedStatements({ contextRequest: async () => answer } as unknown as Talk["host"], {
            project_root: "/invented",
            harness: "opencode",
            session: "s",
        });
    const row = {
        object: { domain_id: "memory" },
        visibility: "visible",
        decision: { payload: { summary: shownAs(RULE) } },
    };

    it("throws where the daemon refused the read or cut its page, and reads no memory as none", async () => {
        const busy = { state: { kind: "unavailable", reason: "store_busy" } };
        await expect(read(busy)).rejects.toThrow("store_busy");
        await expect(read({ rows: [row], truncated: true })).rejects.toThrow("cut");
        expect([...(await read({ rows: [row], truncated: false }))]).toEqual([
            [shownAs(RULE), "visible"],
        ]);
        expect((await read({ rows: [] })).size).toBe(0);
    });

    it("counts two statements of one text once, and asks for what memory serves to a search alone", async () => {
        const summaries = ["An invented fact.", "Another one.", "An invented fact."];
        // What no surface serves, a rejected or a quarantined statement, the daemon leaves out of this surface's page:
        // `a_rejected_rule_marked_stale_is_delivered_when_the_user_states_it_again` and
        // `a_quarantined_rule_stays_out_when_it_is_stated_again_until_it_is_marked_stale` hold that half there.
        const contextRequest = async (_: unknown, { surface }: Record<string, unknown>) => ({
            rows: [
                ...summaries.map((summary) => ({ ...row, decision: { payload: { summary } } })),
                ...(surface === "explicit_search"
                    ? []
                    : [{ ...row, decision: { payload: { summary: "A rejected fact." } } }]),
            ],
        });
        const host = { contextRequest } as unknown as Talk["host"];
        const identity = { project_root: "/invented", harness: "opencode", session: "s" };
        const stored = await storedStatements(host, identity);
        expect(stored.size).toBe(2);
        expect([...stored.keys()]).toEqual(["An invented fact.", "Another one."]);
    });
});

describe("storedAndLeftOut", () => {
    const identity = { project_root: "/invented", harness: "opencode", session: "s" };
    const BLOCK = "<project-memory>\n1: An invented fact.\n";
    const row = (object_id: string, summary: string) => ({
        object: { domain_id: "memory", object_id },
        visibility: "visible",
        decision: { payload: { summary } },
    });
    const PAGE = { rows: [row("a", "An invented fact."), row("b", "Another one.")] };

    /** A daemon that gives `answers` in their order and the last of them from then on. */
    function daemon(...answers: object[]) {
        const asked: unknown[] = [];
        const contextRequest = async (_: unknown, body: unknown) =>
            answers[Math.min(asked.push(body), answers.length) - 1];
        return { asked, host: { contextRequest } as unknown as Talk["host"] };
    }

    const PLAIN = {
        method: "kernel.read",
        session_id: "s",
        project_root: "/invented",
        surface: "explicit_search",
        gated: false,
    };
    const QUESTION = { ...PLAIN, block_room: true };

    it("states no stage where 20 asks got no word on the room", async () => {
        const last = { rows: [row("a", "A last fact.")] };
        const { asked, host } = daemon(...Array(19).fill(PAGE), last);
        const memory = await storedAndLeftOut(host, identity);
        expect(asked).toEqual(Array(20).fill(QUESTION));
        expect([...memory.statements.keys()]).toEqual(["A last fact."]);
        expect(retrievalStage(memory, BLOCK, [])).toEqual({
            unseen: "the daemon gave no answer on the room of a new session's block in 20 asks",
        });
    });

    it("asks again where the answer lacks the room, and takes all from the one that has it", async () => {
        const earlier = { rows: [row("a", "An earlier fact."), row("b", "An earlier one.")] };
        const { asked, host } = daemon(earlier, { ...PAGE, block_left_out: ["b", "a"] }, PAGE);
        const memory = await storedAndLeftOut(host, identity);
        expect(asked).toEqual([QUESTION, QUESTION]);
        expect([...memory.statements.keys()]).toEqual(["An invented fact.", "Another one."]);
        expect(retrievalStage(memory, BLOCK, [])).toEqual({
            text: `${BLOCK}\nAnother one.\nAn invented fact.`,
        });
    });

    const armOf = (answer: object, request?: object) =>
        ({
            spec: { memory: "eidnara", harness: "opencode" },
            ctx: { workdir: "/invented" },
            sessionId: () => "s",
            host: daemon(answer).host,
            main: { mainRequest: () => request },
        }) as unknown as Arm;

    it("holds the task's reads of memory in retrieval, all that the request shows in selection, and nothing else", async () => {
        const typed = (...texts: string[]) => ({
            role: "user",
            content: texts.map((text) => ({ text })),
        });
        const hint = (text: string) => `<eidnara-search-hint>\n${text}\n</eidnara-search-hint>`;
        const call = (toolUseId: string, name: string, text: string, action?: string) => [
            { role: "assistant", content: [{ toolUse: { toolUseId, name, input: { action } } }] },
            { role: "user", content: [{ toolResult: { toolUseId, content: [{ text }] } }] },
        ];
        const messages = [
            typed(`${BLOCK}</project-memory>`),
            typed(`Go on.\n\n${hint("An earlier hint.")}`),
            ...call(
                "1",
                "eidnara_search",
                'Found 2 results for "a query":\n\nAn "earlier":\nresult.',
            ),
            // The harness sends the prompt of a turn that was stopped ahead of its answer in one message with the next.
            typed(
                `A stopped prompt.\n\n${hint("A stopped turn's hint.")}`,
                `An invented prompt.\n\n${hint("A hint on: An invented prompt.")}`,
            ),
            ...call(
                "2",
                "eidnara_search",
                'A note.\n\nFound 1 result for "an\ninvented query":\n\nA result.',
            ),
            ...call("3", "bash", "No search."),
            ...call("4", "eidnara_memory", '{"memories":[{"content":"A read by id."}]}', "get"),
            ...call("5", "eidnara_memory", "Created a memory.", "create"),
            ...call(
                "6",
                "eidnara_search",
                'No results found for "a query" in the memories of /invented.',
            ),
        ];
        const ofTask = [
            "A note.\n\n\n\nA result.",
            '{"memories":[{"content":"A read by id."}]}',
            "",
        ];
        const arm = armOf({ ...PAGE, block_left_out: ["b"] }, { messages });
        expect(await memoryStages(arm, "0:0", 0, "An invented prompt.")).toEqual({
            stored: 2,
            capture: { text: "An invented fact.\nAnother one." },
            retrieval: {
                text: [
                    BLOCK,
                    "Another one.",
                    ...ofTask,
                    hint("A hint on: An invented prompt."),
                ].join("\n"),
            },
            selection: {
                text: [
                    BLOCK,
                    '\n\nAn "earlier":\nresult.',
                    ...ofTask,
                    hint("An earlier hint."),
                    hint("A stopped turn's hint."),
                    hint("A hint on: An invented prompt."),
                ].join("\n"),
            },
        });
    });

    it("states no stage where the task's request was not seen, whatever the daemon answered", async () => {
        for (const answer of [PAGE, { ...PAGE, block_left_out: ["b"] }]) {
            const arm = armOf(answer);
            const unseen = "the agent's last request was not seen with the prompt in it";
            expect(await memoryStages(arm, "0:0", 0, "An invented prompt.")).toEqual({
                stored: 2,
                capture: { text: "An invented fact.\nAnother one." },
                retrieval: { unseen },
                selection: { unseen },
            });
        }
    });

    it("takes an empty list for an answer: the stage is the block alone", async () => {
        const { asked, host } = daemon({ ...PAGE, block_left_out: [] });
        const memory = await storedAndLeftOut(host, identity);
        expect(asked).toHaveLength(1);
        expect(retrievalStage(memory, BLOCK, [])).toEqual({ text: BLOCK });
    });

    it("throws for an id that names no row of the answer", async () => {
        const { host } = daemon({ ...PAGE, block_left_out: ["b", "c"] });
        const memory = await storedAndLeftOut(host, identity);
        for (const block of [BLOCK, undefined])
            expect(() => retrievalStage(memory, block, [])).toThrow("no row c");
    });

    it("throws at the first answer that is refused, cut or no list of ids, and asks no more", async () => {
        const whole = { ...PAGE, block_left_out: ["b"] };
        for (const [faulty, named] of [
            [{ state: { kind: "unavailable", reason: "store_busy" } }, "store_busy"],
            [{ ...whole, truncated: true }, "cut"],
            [{ ...PAGE, block_left_out: null }, "no list of ids"],
            [{ ...PAGE, block_left_out: "b" }, "no list of ids"],
            [{ ...PAGE, block_left_out: ["b", 1] }, "no list of ids"],
        ] as const) {
            const { asked, host } = daemon(PAGE, faulty, whole);
            await expect(storedAndLeftOut(host, identity)).rejects.toThrow(named);
            expect(asked).toHaveLength(2);
        }
    });

    it("finds the text of each of two rows that hold the same one", async () => {
        const rows = [row("a", "An invented fact."), row("b", "An invented fact.")];
        const { host } = daemon({ rows, block_left_out: [] });
        const { statements, texts } = await storedAndLeftOut(host, identity);
        expect([...statements]).toEqual([["An invented fact.", "visible"]]);
        expect([texts.get("a"), texts.get("b")]).toEqual([
            "An invented fact.",
            "An invented fact.",
        ]);
    });

    it("leaves the question out of every other read, whose result is the texts alone", async () => {
        const other = daemon(PAGE);
        expect([...(await storedStatements(other.host, identity))]).toEqual([
            ["An invented fact.", "visible"],
            ["Another one.", "visible"],
        ]);
        expect(other.asked).toEqual([PLAIN]);
        const own = daemon({ ...PAGE, block_left_out: [] });
        await storedAndLeftOut(own.host, identity);
        expect(own.asked).toEqual([QUESTION]);
    });
});
