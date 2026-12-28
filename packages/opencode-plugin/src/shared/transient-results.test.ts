import { describe, expect, it } from "bun:test";

import {
    carryTransientResults,
    TransientResults,
    takeToolOutput,
    transientResultPlaceholder,
} from "./transient-results";

const NOTE =
    "[A transient result stood here: tool vault_read, call call-1. It was given to one request and is kept nowhere. Call the tool again where its value is needed.]";

function toolMessage(sessionID: string, callID: string, output: string) {
    return {
        info: { sessionID, role: "assistant" },
        parts: [
            { type: "tool", tool: "vault_read", callID, state: { status: "completed", output } },
        ],
    };
}
const text = (sessionID: string, role: string, body: string) => ({
    info: { sessionID, role },
    parts: [{ type: "text", text: body }],
});

describe("transient results in OpenCode's messages", () => {
    it("names the tool and the call in the placeholder", () => {
        expect(transientResultPlaceholder("vault_read", "call-1")).toBe(NOTE);
    });

    // A carrier that wrote into OpenCode's part would put the text into the object OpenCode keeps,
    // and one that replaced the whole output would drop the tag the daemon's pass put ahead of it.
    it("puts a held result into the last message's part, behind the daemon's tag, and leaves OpenCode's part as it was", () => {
        const results = new TransientResults<string>();
        results.hold("s1", "call-1", "one-time code 493817");
        const stored = toolMessage("s1", "call-1", `§7§ ${NOTE}`);
        const part = stored.parts[0];
        const messages = [text("s1", "user", "Read the code."), stored];

        carryTransientResults(results, messages);

        expect(messages[1]?.parts[0]?.state.output).toBe("§7§ one-time code 493817");
        expect(part?.state.output).toBe(`§7§ ${NOTE}`);
        expect(results.answersTransient("s1")).toBe(true);
    });

    // A carrier that asked only whether a result is held would give the text to every later request.
    it("forgets a result once a later message stands behind it, and that request's answer is kept", () => {
        const results = new TransientResults<string>();
        results.hold("s1", "call-1", "one-time code 493817");
        const first = [text("s1", "user", "Read the code."), toolMessage("s1", "call-1", NOTE)];
        carryTransientResults(results, first);
        const later = [
            text("s1", "user", "Read the code."),
            toolMessage("s1", "call-1", NOTE),
            text("s1", "assistant", "answered"),
        ];

        carryTransientResults(results, later);

        expect(later[1]?.parts[0]?.state.output).toBe(NOTE);
        expect(results.answersTransient("s1")).toBe(false);
        expect(results.holdsAny("s1")).toBe(false);
        // Also where the same messages are asked for once more with the answer gone.
        const again = [text("s1", "user", "Read the code."), toolMessage("s1", "call-1", NOTE)];
        carryTransientResults(results, again);
        expect(again[1]?.parts[0]?.state.output).toBe(NOTE);
    });

    // `String.replace` with a string reads `$&` and `$'` in it as patterns.
    it("carries a result that holds replacement patterns as it is", () => {
        const results = new TransientResults<string>();
        results.hold("s1", "call-1", "pa$$word $& $'");
        const messages = [toolMessage("s1", "call-1", NOTE)];

        carryTransientResults(results, messages);

        expect(messages[0]?.parts[0]?.state.output).toBe("pa$$word $& $'");
    });

    // A carrier that took any later message for an answer would withhold the text from the request that the
    // person sends behind a step the provider refused, where the model has not read the result yet.
    it("carries a result past a refused step and the person's next message", () => {
        const results = new TransientResults<string>();
        results.hold("s1", "call-1", "one-time code 493817");
        const messages = [
            text("s1", "user", "Read the code."),
            toolMessage("s1", "call-1", NOTE),
            {
                info: { sessionID: "s1", role: "assistant", error: { name: "APIError" } },
                parts: [],
            },
            text("s1", "user", "Please go on."),
        ];

        carryTransientResults(results, messages);

        expect(messages[1]?.parts[0]?.state?.output).toBe("one-time code 493817");
        expect(results.answersTransient("s1")).toBe(true);
    });

    it("carries nothing into another session's request", () => {
        const results = new TransientResults<string>();
        results.hold("s1", "call-1", "one-time code 493817");
        const other = [toolMessage("s2", "call-1", NOTE)];

        carryTransientResults(results, other);

        expect(other[0]?.parts[0]?.state.output).toBe(NOTE);
        expect(results.answersTransient("s2")).toBe(false);
        expect(results.holdsAny("s1")).toBe(true);
    });
});

describe("what OpenCode stores of a transient tool's output", () => {
    // A taker that knew the string alone would leave a shell's output in the metadata OpenCode stores beside it.
    it("takes a built-in tool's output and what its metadata repeats", () => {
        const output = {
            title: "read a value",
            output: "one-time code 493817",
            metadata: {
                output: "one-time code 493817",
                exit: 0,
                truncated: false,
                diff: { after: "493817" },
            },
        };

        expect(takeToolOutput(output, NOTE)).toBe("one-time code 493817");

        expect(output).toEqual({
            title: "read a value",
            output: NOTE,
            metadata: { output: NOTE, exit: 0, truncated: false },
        } as unknown as typeof output);
    });

    // OpenCode hands the hook an MCP tool's own answer, which has no `output`: a taker of strings alone keeps it.
    it("takes the text items of an MCP tool's content, joined as OpenCode joins them", () => {
        const output = {
            content: [
                { type: "text", text: "user: deploy" },
                { type: "image", data: "aGVsbG8=", mimeType: "image/png" },
                { type: "text", text: "code: 493817" },
            ],
        };

        expect(takeToolOutput(output, NOTE)).toBe("user: deploy\n\ncode: 493817");

        expect(output.content).toEqual([{ type: "text", text: NOTE }]);
    });

    it("leaves an output of another shape as it is", () => {
        const output = { title: "nothing" };
        expect(takeToolOutput(output, NOTE)).toBeUndefined();
        expect(output).toEqual({ title: "nothing" });
        expect(takeToolOutput(undefined, NOTE)).toBeUndefined();
    });
});
