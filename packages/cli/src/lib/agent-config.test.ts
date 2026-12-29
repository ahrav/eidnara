import { describe, expect, it } from "bun:test";
import { droppedAgentFields, pruneInvalidAgentFields } from "./agent-config";

// Both plugins pass over the field alone and run with the rest of the block.
it("names the fields that setup dropped and the file, and says nothing of the block", () => {
    const file = "/home/u/.config/eidnara/eidnara.jsonc";
    expect(droppedAgentFields(file, "context-researcher", ["temperature"])).toBe(
        `Dropped invalid context-researcher field temperature from ${file}.`,
    );
    expect(droppedAgentFields(file, "history_summarizer", ["disable", "temperature"])).toBe(
        `Dropped invalid history_summarizer fields disable, temperature from ${file}.`,
    );
});

describe("pruneInvalidAgentFields", () => {
    it("leaves a valid block untouched and reports nothing", () => {
        const block: Record<string, unknown> = { model: "x", temperature: 0.2, disable: true };
        expect(pruneInvalidAgentFields("history_summarizer", block)).toEqual([]);
        expect(block).toEqual({ model: "x", temperature: 0.2, disable: true });
    });

    it("removes only the fields the schema rejects, in place", () => {
        const block: Record<string, unknown> = {
            model: "x",
            temperature: "hot",
            color: "red",
            top_p: 0.5,
        };
        expect(pruneInvalidAgentFields("context-researcher", block)).toEqual([
            "color",
            "temperature",
        ]);
        expect(block).toEqual({ model: "x", top_p: 0.5 });
    });

    it.each([
        "{env:RESEARCH_THINKING_LEVEL}",
        "{file:./research-level}",
    ])("leaves disabled researcher thinking level %s unresolved while pruning invalid fields", (level) => {
        const block = { disable: true, thinking_level: level, timeout_ms: "soon" };
        expect(pruneInvalidAgentFields("context-researcher", block)).toEqual(["timeout_ms"]);
        expect(block).toEqual({ disable: true, thinking_level: level });
    });

    it("leaves a level by reference to a researcher that is on, and takes a wrong level out", () => {
        const block = { model: "x", thinking_level: "{env:RESEARCH_THINKING_LEVEL}" };
        expect(pruneInvalidAgentFields("context-researcher", block)).toEqual([]);
        const wrong = { model: "x", thinking_level: "loud" };
        expect(pruneInvalidAgentFields("context-researcher", wrong)).toEqual(["thinking_level"]);
    });

    it("keeps unknown fields, which the schema strips rather than rejects", () => {
        const block: Record<string, unknown> = { model: "x", someday: true };
        expect(pruneInvalidAgentFields("history_summarizer", block)).toEqual([]);
        expect(block.someday).toBe(true);
    });
});
