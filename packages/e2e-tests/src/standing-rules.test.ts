import { describe, expect, it } from "bun:test";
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
