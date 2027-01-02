import { describe, expect, it } from "bun:test";
import { memoryResultFromRow } from "@eidnara/opencode/tools/eidnara-search/kernel-memory-search";
import { packSearchResults } from "@eidnara/opencode/tools/eidnara-search/render";
import {
    findSummaries,
    renderPart,
} from "@eidnara/opencode/tools/eidnara-search/session-summaries";
import { findToolOutput } from "@eidnara/opencode/tools/eidnara-search/tool-output";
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
function fakeTalk(
    foldAt: number,
    statuses: { pending: number; completed: number; failed: number }[] = [],
): Talk & { readonly typed: string[] } {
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
                : (statuses.shift() ?? {
                      pending: 0,
                      completed: 2,
                      failed: 0,
                      history_segment_count: 1,
                  }),
    };
    return {
        typed,
        host: host as unknown as Talk["host"],
        peer: peer as unknown as Talk["peer"],
        open: async () => "s",
        reopen: async () => undefined,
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

    it("takes the handle and its minute off a rule, and no word of the rule", () => {
        for (const handle of ["1", "a:b", "1 [2026-12-31T12:56Z]", "1 [at an unknown time]"]) {
            const dated = block("[draft]: keep it").replace("1: ", `${handle}: `);
            expect(standingRules(request(dated, "")), handle).toEqual(["[draft]: keep it"]);
        }
        const odd = "1 [2026-1-1T1:5Z]: keep it";
        const row = block("keep it").replace("1: keep it", odd);
        expect(standingRules(request(row, ""))).toEqual([odd]);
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

    it("waits for a message that is read again behind an error, and not for one that was given up", async () => {
        const waiting = [{ pending: 1, completed: 1, failed: 1 }];
        await state(fakeTalk(99, waiting), [RULE]);
        expect(waiting).toEqual([]);
        const givenUp = state(fakeTalk(99, [{ pending: 0, completed: 1, failed: 1 }]), [RULE]);
        await expect(givenUp).rejects.toThrow("a message was not read");
    });

    it("returns the first request and two behind a fold, and never says a rule", async () => {
        const talk = fakeTalk(14);
        const { first, behindFold } = await laterSession(talk);
        expect(foldHeading(first)).toBeUndefined();
        expect(behindFold.map(foldHeading)).toEqual(["1-5", "1-5"]);
        expect(new Set(behindFold).size).toBe(2);
        expect(talk.typed.join("\n")).not.toContain("zq17");
    });

    it("takes no request of an earlier session of the same peer for its own", async () => {
        const talk = fakeTalk(14);
        const { requests } = await laterSession(talk);
        const asked = talk.typed.length;
        expect(requests).toEqual([...talk.peer.requests]);
        const next = await laterSession(talk);
        expect(next.requests).toEqual(talk.peer.requests.slice(asked));
        const silent = { ...talk, prompt: async () => undefined };
        await expect(laterSession(silent)).rejects.toThrow("the provider got no request for");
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
        const hint = (text: string) =>
            `<eidnara-search-hint>\nYour memory may contain 2 related fragments:\n- ${text}\n- More.\nOtherwise ignore.\n</eidnara-search-hint>`;
        const call = (toolUseId: string, name: string, answer: string, action?: string) => [
            { role: "assistant", content: [{ toolUse: { toolUseId, name, input: { action } } }] },
            {
                role: "user",
                content: [
                    {
                        toolResult: {
                            toolUseId,
                            content: [{ text: `§1${toolUseId}§ ${answer}${REMINDER}` }],
                        },
                    },
                ],
            },
        ];
        const REMINDER =
            "\n\n<system-reminder>\nYou have ~9k tokens of tool output.\noldest reclaimable: §1§ tool.\n</system-reminder>";
        const found = (query: string, ...contents: string[]) =>
            packSearchResults(
                query,
                contents.map((content) => ({
                    source: "memory" as const,
                    content,
                    score: 0.9,
                    objectId: "mem_invented",
                    category: "PROJECT_RULES",
                    matchType: "exact" as const,
                })),
                "/invented",
                "Memory: a note of the search's own.",
            ).text;
        const asked = { sessionId: "ses", query: "a query" };
        const stored = (title: string, snippet: string) => ({
            source: "history_segment_body",
            title,
            snippet,
            messages: [1, 2],
        });
        const listed = JSON.stringify([stored("A title", "A summary."), stored("B", "Another.")]);
        const ofSummaries = await findSummaries(
            async () => ({ content: [{ type: "text", text: listed }] }),
            { ...asked, projectRoot: "/invented", limit: 3 },
        );
        const printed = { tool: "bash", session_id: "ses", at_ms: 0, status: "completed" };
        const ofTools = (answer: object) =>
            findToolOutput({ toolOutput: async () => answer } as never, asked);
        const ofOutput = await ofTools({
            state: { kind: "available" },
            hits: [
                { ...printed, text: "An output.\nIts end." },
                { ...printed, text: "Another." },
            ],
            left_out: 2,
            since_ms: 0,
        });
        const failed = await ofTools({ state: { kind: "invalid", reason: "invalid_input" } });
        const behind = [ofSummaries, ofOutput, failed].map((part) => renderPart(part, 900, 1).text);
        const summaries = behind.join("\n\n");
        const view = { objectId: "mem_invented", category: "PROJECT_RULES", labeled: true };
        const memories = [
            {
                ...view,
                content: "A read by id.\nIts second line.",
                rationale: '{"stands_alone":true}',
            },
            { ...view, content: "Another read by id." },
        ];
        const messages = [
            typed(`${BLOCK}</project-memory>`),
            typed(`Go on.\n\n${hint("An earlier hint.")}`),
            ...call("1", "eidnara_search", found("a query", 'An "earlier":\nresult.', "Another.")),
            // The harness sends the prompt of a turn that was stopped ahead of its answer in one message with the next.
            typed(
                `A stopped prompt.\n\n${hint("A stopped turn's hint.")}`,
                `An invented prompt.\n\n${hint("A hint on: An invented prompt.")}`,
            ),
            ...call(
                "2",
                "eidnara_search",
                `${found('an "invented":\nquery', "A result.")}\n\n${summaries}`,
            ),
            ...call("3", "bash", "No search."),
            ...call("4", "eidnara_memory", JSON.stringify({ action: "get", memories }), "get"),
            ...call("5", "eidnara_memory", JSON.stringify({ memories }), "create"),
            ...call("6", "eidnara_memory", "Error: 'objectIds' is required.", "get"),
            ...call("7", "eidnara_search", found("a query")),
            ...call("8", "eidnara_search", summaries),
        ];
        const ofTask = [
            "A result.",
            "A title\nA summary.",
            "An output.\nIts end.",
            "A read by id.\nIts second line.",
            "Another read by id.",
            "A title\nA summary.",
            "An output.\nIts end.",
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
                    "- A hint on: An invented prompt.\n- More.",
                ].join("\n"),
            },
            selection: {
                text: [
                    BLOCK,
                    'An "earlier":\nresult.',
                    "Another.",
                    ...ofTask,
                    "- An earlier hint.\n- More.",
                    "- A stopped turn's hint.\n- More.",
                    "- A hint on: An invented prompt.\n- More.",
                ].join("\n"),
            },
        });
    });

    it("takes of a search's answer the memories' own words, and not what the search says of them", async () => {
        const memory = {
            source: "memory" as const,
            score: 0.9,
            objectId: "mem_a",
            category: "PROJECT_RULES",
            matchType: "exact" as const,
        };
        const answer = packSearchResults(
            "a query",
            [
                {
                    ...memory,
                    content: "A contested one.\nEnded by March.\n(3 results per page)",
                    contestedBy: { memory: "memreview-decision-b", excerpt: '"What contests it."' },
                },
                { ...memory, content: "A moot one.", changedBy: { effect: "moot" } },
                {
                    ...memory,
                    content: "A replaced one.",
                    changedBy: { effect: "replaced", memory: "memreview-decision-c" },
                },
                { ...memory, content: "Work.", work: { state: "ended", endedBy: "mem_d" } },
                {
                    ...memory,
                    category: "FINDING",
                    content: "A finding.",
                    rationale: "What shows it.",
                },
                {
                    source: "anti_memory",
                    score: 0.5,
                    objectId: "mem_e",
                    contentDigest: "d",
                    normalizedHash: "d",
                    trigger: "a trigger",
                    rejectedStrategy: "A rejected one",
                    rejectionReason: "a reason",
                    saferAlternative: null,
                    rationale: "Why.",
                    matchType: "lexical",
                },
                { ...memory, content: "word ".repeat(500) },
                { ...memory, content: "word ".repeat(500) },
            ],
            "/invented",
            undefined,
            500,
        );
        expect(answer).toMatchObject({ omittedCount: 2 });
        const text = `${answer.text}\n\nThe summaries of this session could not be searched.`;
        const messages = [
            { role: "user", content: [{ text: "An invented prompt." }] },
            {
                role: "assistant",
                content: [{ toolUse: { toolUseId: "t", name: "eidnara_search", input: {} } }],
            },
            { role: "user", content: [{ toolResult: { toolUseId: "t", content: [{ text }] } }] },
        ];
        const arm = armOf({ ...PAGE, block_left_out: [] }, { messages });
        const { retrieval } = await memoryStages(arm, "0:0", 0, "An invented prompt.");
        expect(retrieval).toEqual({
            text: [
                "",
                "A contested one.\nEnded by March.\n(3 results per page)",
                '"What contests it."',
                "A moot one.",
                "A replaced one.",
                "Work.",
                "A finding.",
                "What shows it.",
                "⚠ Previously rejected: A rejected one. Reason: a reason. Verify before proceeding: confirm the rejection no longer applies to a trigger. (see mem_e)",
                "Why.",
            ].join("\n"),
        });
    });

    it("takes of capture's own record behind a memory the lead and the quotation, of a record that was cut what the cut left whole of the two, and a memory's own JSON whole", async () => {
        // The product's own function renders a captured row: its text, a line break and the record that capture keeps.
        const captured = (summary: string, rationale: string) =>
            memoryResultFromRow(
                {
                    object: {
                        object_id: "mem_a",
                        object_kind: "decision",
                        domain_id: "memory",
                        source_kind: "assistant",
                        source_id: "memory_capture",
                        source_revision: 1,
                        created_commit_seq: 1,
                        invalidated_commit_seq: null,
                        superseded_by: null,
                        sensitivity: "normal",
                    },
                    visibility: "labeled",
                    labeled: true,
                    scope_id: null,
                    token: { object_id: "mem_a", known_as_of: 1 },
                    decision: { decision_kind: "PROJECT_RULES", payload: { summary, rationale } },
                },
                0.9,
                "exact",
            );
        const record = {
            anchor: "head_unavailable",
            citation: "descriptor_not_found",
            lead: "For the style guide:",
            message: "msg_invented",
            model: "a-model",
            quote: "Indent with tabs, always.",
            session: "ses_invented",
            source: "memory_capture",
            speaker: "user",
            stands_alone: true,
        };
        const { lead: _, ...plain } = record;
        const long = (word: string, times = 190) => `User stated: ${`${word} `.repeat(times)}end.`;
        const end = "… [truncated] (eidnara_memory get mem_a reads more of it)";
        const cut = (text: string) => text.slice(0, 1024 - Buffer.byteLength(end)).trim();
        // The product cuts a text at 1024 bytes: here behind a line that is no record's, and here in a text with none.
        // Each line end of a text counts three bytes in an answer, so with these lines ahead of it a text that was cut is of the bound's length also without the words at its end.
        const steps = "of it\n".repeat(30);
        const parts = `User stated: Its parts are\n${steps}{"retries":\n30111} ${"part ".repeat(200)}`;
        const own = `User stated: Send ${"w".repeat(966)}\n{"retries":30111} to the ledger.`;
        const payload = `User stated: Send this payload:\n${steps}{"retries":30111,"note":"${"n".repeat(1100)}"}`;
        const reviewed = {
            lifetime: "lasting",
            message: "msg_invented",
            quote: "Indent with tabs, always.",
            recorded_by: "change_detection",
            session: "ses_invented",
            source: "memory_capture",
        };
        const escaped = JSON.stringify({ ...record, lead: 'For "tabs":' });
        const anchors = `User stated: Send\n${steps}{"anchors":[30111],"meta":{"lifetime":"x"},"note":"${"n".repeat(1100)}"}`;
        const begun = `User stated: A record begins ${"w".repeat(948)}\n{"anchor":"head_unavailable","citation":`;
        const two = `User stated: The record was\n${steps}{"anchor":"x",\n"note":"${"n".repeat(1100)}`;
        const lines = ["User stated: one", "two", "three", "four", "w".repeat(757)];
        // A session review can put one of three members ahead of the others in a record that it rewrites.
        const rewritten = ["changed_by", "contested_by", "ended_by"].map(
            (member): [ReturnType<typeof captured>, string] => {
                const summary = `User stated: ${member} ${"w".repeat(830 - member.length)}`;
                const json = JSON.stringify({ [member]: { memory: "mem_b" }, ...reviewed });
                return [captured(summary, json), `${summary}\nIndent with tabs, always.`];
            },
        );
        // Each result of the search, and what the stages hold of it.
        const cases: [ReturnType<typeof captured>, string][] = [
            [
                captured("User stated: Indent with tabs.", JSON.stringify(record)),
                "User stated: Indent with tabs.\nFor the style guide:\nIndent with tabs, always.",
            ],
            [
                captured("User stated: Indent.", JSON.stringify({ ...plain, lead: 7 })),
                "User stated: Indent.\nIndent with tabs, always.",
            ],
            [
                captured(
                    "User stated: Split.",
                    JSON.stringify({ ...plain, quote: "Indent\u2028with tabs." }),
                ),
                "User stated: Split.\nIndent with tabs.",
            ],
            [
                captured('User stated: Keep\n{"retries":30111}', JSON.stringify(record)),
                'User stated: Keep\n{"retries":30111}\nFor the style guide:\nIndent with tabs, always.',
            ],
            [captured(long("word", 170), escaped), `${long("word", 170)}\nFor "tabs":`],
            [captured(long("term"), JSON.stringify(plain)), long("term")],
            // The bound counts bytes: this text has fewer characters than the bound, and its record is cut.
            [
                captured(long("wörd", 135), JSON.stringify(record)),
                `${long("wörd", 135)}\nFor the style guide:\nIndent with tabs, always.`,
            ],
            // The record of a sentence that a session review wrote opens with another member.
            [
                captured(long("told", 175), JSON.stringify(reviewed)),
                `${long("told", 175)}\nIndent with tabs, always.`,
            ],
            ...rewritten,
            // The product cut this text where its line ends had two bytes each, and the answer shows each as a line break.
            [
                captured(lines.join("\r\n"), JSON.stringify(record)),
                `${lines.join("\n")}\nFor the style guide:\nIndent with tabs, always.`,
            ],
            [
                captured("User stated: Revised.", "An agent's reason for the revision."),
                "User stated: Revised.\nAn agent's reason for the revision.",
            ],
            [
                captured('User stated: The payload is\n{"retries":30111,"source":"ledger"}', ""),
                'User stated: The payload is\n{"retries":30111,"source":"ledger"}',
            ],
            // This text is whole, of 1017 bytes, and the answer shows it with the bound's 1024.
            [captured(own, ""), own],
            // A memory's own line of JSON that runs past the bound is no record of capture, and stays as it is shown.
            [captured(payload, ""), cut(payload)],
            [captured(anchors, ""), cut(anchors)],
            // So does a line that opens as a record does: in a whole text of 1018 bytes, and ahead of another line.
            [captured(begun, ""), begun],
            [captured(two, ""), cut(two)],
            [captured(parts, ""), cut(parts)],
            [captured(long("plain"), ""), cut(long("plain"))],
            // A line's own spaces stay behind the two that the product puts ahead of it.
            [captured("User stated: Run\n    make  test", ""), "User stated: Run\n    make  test"],
            // The daemon writes a record with no space in it, so a line that begins otherwise is none.
            [
                captured(
                    'User stated: Config\n{ "source": "memory_capture", "retries": 30111 }',
                    "",
                ),
                'User stated: Config\n{ "source": "memory_capture", "retries": 30111 }',
            ],
            // The cut falls ahead of a character of four bytes, so this text has three bytes fewer than the bound.
            [
                captured(
                    `User stated: ${"w".repeat(888)}`,
                    JSON.stringify({ ...plain, quote: "😀".repeat(40) }),
                ),
                `User stated: ${"w".repeat(888)}`,
            ],
        ];
        // The search packs its results under a budget, so the cases stand in three answers.
        const answers = [0, 8, 16].map((from) =>
            packSearchResults(
                "a query",
                cases.slice(from, from + 8).map(([result]) => result),
                "/invented",
            ),
        );
        expect(answers.map(({ omittedCount }) => omittedCount)).toEqual([0, 0, 0]);
        expect(cases.length).toBeLessThanOrEqual(24);
        const text = answers.map((answer) => answer.text).join("\n\n");
        // The product stands each line two spaces in, and writes a line end inside a text as a line break.
        expect(text).toContain('"quote":"Indent\n  with tabs.",');
        expect(text).toContain(`\n  ${own.replace("\n", "\n  ")}\n\n[`);
        // Four answers hold the record cut: inside its quotation behind its lead, ahead of both, and twice behind both.
        const opens = '{"anchor":"head_unavailable","citation":"descriptor_not_found",';
        expect(text).toContain(`word end.\n  ${opens}"lead":"For \\"tabs\\":","message":`);
        expect(text).toContain('"quote":"Indent with tabs, \n');
        expect(text).toMatch(/term end\.\n {2}\{"anchor":"head_unavailable","citation":"[a-z_]+\n/);
        expect(text).toMatch(
            /wörd end\.\n {2}\{.*"quote":"Indent with tabs, always\.","ses.*[^}]\n/,
        );
        expect(text).toMatch(
            /told end\.\n {2}\{"lifetime":.*"quote":"Indent with tabs, always\.","rec.*[^}]\n/,
        );
        expect(text.match(/"stands_alone":true/g)).toHaveLength(4);
        expect(text.endsWith('"model":"a-model","quote":"😀')).toBe(true);
        const messages = [
            { role: "user", content: [{ text: "An invented prompt." }] },
            ...answers.flatMap((answer, toolUseId) => [
                {
                    role: "assistant",
                    content: [{ toolUse: { toolUseId, name: "eidnara_search", input: {} } }],
                },
                {
                    role: "user",
                    content: [{ toolResult: { toolUseId, content: [{ text: answer.text }] } }],
                },
            ]),
        ];
        const arm = armOf({ ...PAGE, block_left_out: [] }, { messages });
        const { retrieval, selection } = await memoryStages(arm, "0:0", 0, "An invented prompt.");
        expect(retrieval).toEqual({ text: ["", ...cases.map(([, held]) => held)].join("\n") });
        expect(selection).toEqual(retrieval);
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
