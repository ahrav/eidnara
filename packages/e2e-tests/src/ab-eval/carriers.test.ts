import { describe, expect, it } from "bun:test";
import { carriersOf } from "./carriers";
import type { ConverseBody } from "./gateway";

/** A request as an arm with Eidnara sends one, written by hand: each value stands under exactly one carrier. */
const REQUEST: ConverseBody = {
    system: [{ text: "You are an agent. The tag <project-memory> names the project's memory." }],
    messages: [
        {
            role: "user",
            content: [
                {
                    text: [
                        "<project-memory>\n<PROJECT_RULES>\nr1: the vent angle is 11\n</PROJECT_RULES>\n</project-memory>",
                        "<session-history>\n## 1-5 messages 1 to 5\nthe bay label is 22\n</session-history>",
                        "<session-history-since>\n<memory-updates>\n[corrections: the drawer limit is 33]\n</memory-updates>\n## 6-7 later\n</session-history-since>",
                        "Open notes.txt for me.",
                    ].join("\n\n"),
                },
            ],
        },
        {
            role: "assistant",
            content: [{ toolUse: { toolUseId: "a", name: "read", input: { path: "notes.txt" } } }],
        },
        {
            role: "user",
            content: [
                { toolResult: { toolUseId: "a", content: [{ text: "the probe channel is 44" }] } },
            ],
        },
        { role: "assistant", content: [{ text: "It names the channel." }] },
        {
            role: "user",
            content: [
                {
                    text: "What is the shelf count?\n\n<eidnara-search-hint>\n- the shelf count is 55\n</eidnara-search-hint>",
                },
            ],
        },
        {
            role: "assistant",
            content: [
                { toolUse: { toolUseId: "b", name: "eidnara_search", input: { query: "shelf" } } },
            ],
        },
        {
            role: "user",
            content: [
                {
                    toolResult: {
                        toolUseId: "b",
                        content: [{ text: "[1] [memory] score=1.00\n  the shelf count is 66" }],
                    },
                },
            ],
        },
    ],
};

describe("carriersOf", () => {
    const parts = carriersOf(REQUEST);
    const text = (carrier: string) => parts.find((part) => part.carrier === carrier)?.text ?? "";

    it("names each carrier once, the system's first and the harness's own history last", () => {
        expect(parts.map(({ carrier }) => carrier)).toEqual([
            "system",
            "block",
            "updates",
            "summary",
            "hint",
            "search:other",
            "history",
        ]);
    });

    it("puts each value under the carrier that brought it and under no other", () => {
        const holders = (value: string) =>
            parts.filter(({ text }) => text.includes(value)).map(({ carrier }) => carrier);
        expect(holders("is 11")).toEqual(["block"]);
        expect(holders("is 22")).toEqual(["summary"]);
        expect(holders("is 33")).toEqual(["updates"]);
        expect(holders("is 44")).toEqual(["history"]);
        expect(holders("is 55")).toEqual(["hint"]);
        expect(holders("is 66")).toEqual(["search:other"]);
    });

    it("leaves the tag's name in the system text, which opens no block", () => {
        expect(text("system")).toContain("<project-memory>");
        expect(text("block")).not.toContain("You are an agent");
    });

    it("keeps what the user typed, what the model called and said, and no frame in the history", () => {
        const history = text("history");
        expect(history).toContain("Open notes.txt for me.");
        expect(history).toContain("What is the shelf count?");
        expect(history).toContain('read\n{"path":"notes.txt"}');
        expect(history).toContain('eidnara_search\n{"query":"shelf"}');
        expect(history).toContain("It names the channel.");
        expect(history).not.toMatch(/<project-memory>|<session-history|<eidnara-search-hint>/);
    });

    it("puts what the request offers behind what it shows, the product's tools apart from the harness's", () => {
        const offered = carriersOf({
            ...REQUEST,
            toolConfig: {
                tools: [
                    { toolSpec: { name: "read" } },
                    { toolSpec: { name: "eidnara_search" } },
                    { toolSpec: { name: "eidnara_memory" } },
                ],
            },
        });
        expect(offered.slice(-3).map(({ carrier }) => carrier)).toEqual([
            "history",
            "offer:product",
            "offer:harness",
        ]);
        expect(offered.at(-2)?.text).toBe('{"name":"eidnara_search"}\n{"name":"eidnara_memory"}');
        expect(offered.at(-1)?.text).toBe('{"name":"read"}');
    });

    it("puts each result of the product's search under the source that the result names", () => {
        const answer = [
            'Found 2 results for "shelf":',
            "",
            "[1] [memory] score=1.00 id=mem_a category=CONFIG_VALUES source=eidnara_memory match=lexical trust=[labeled]",
            "  the shelf count is 71",
            "",
            "[2] [memory] score=1.00 id=mem_b category=PROJECT_RULES match=lexical",
            "  User stated: the shelf count is 72.",
            '  {"anchor":"anchored","quote":"the shelf count is 72.","source":"memory_capture","speaker":"user"}',
            "",
            "A model wrote these summaries. A later message can have changed what they say.",
            "",
            "[messages 1-5] messages 1 to 5",
            "  the shelf count is 73",
        ].join("\n");
        const searched = carriersOf({
            messages: [
                {
                    role: "assistant",
                    content: [{ toolUse: { toolUseId: "s", name: "eidnara_search", input: {} } }],
                },
                {
                    role: "user",
                    content: [{ toolResult: { toolUseId: "s", content: [{ text: answer }] } }],
                },
            ],
        });
        const holders = (value: string) =>
            searched.filter(({ text }) => text.includes(value)).map(({ carrier }) => carrier);
        expect(holders("is 71")).toEqual(["search:write"]);
        expect(holders("is 72")).toEqual(["search:capture"]);
        expect(holders("is 73")).toEqual(["search:summary"]);
        expect(holders("Found 2 results")).toEqual(["tool:eidnara_search"]);
        expect(searched.map(({ carrier }) => carrier)).toEqual([
            "search:capture",
            "search:summary",
            "search:write",
            "tool:eidnara_search",
            "history",
        ]);
    });

    it("gives a request with no message no part", () => {
        expect(carriersOf({})).toEqual([]);
    });
});
