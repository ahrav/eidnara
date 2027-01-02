import { describe, expect, it } from "bun:test";
import { createWrittenFileWatch } from "./written-file-watch";

const LISTED = { transient_tools: ["vault", "ledger_*"], transient_scope: "session" };

/** The messages in which each of `tools` has run, as the harness holds them. */
const ofOpenCode = (...tools: string[]) =>
    tools.map((tool) => ({
        info: { role: "assistant" },
        parts: [
            { type: "text", text: "on it" },
            { type: "tool", tool, state: { status: "completed" } },
        ],
    }));
const ofPi = (...tools: string[]) =>
    tools.flatMap((toolName) => [
        { role: "assistant", content: [{ type: "toolCall", name: toolName }] },
        { role: "toolResult", toolName, content: [] },
    ]);

describe("createWrittenFileWatch", () => {
    // A watch that counts any write, or one ahead of the listed result, tells every session that edits a file.
    for (const [harness, ran] of [
        ["OpenCode", ofOpenCode],
        ["Pi", ofPi],
    ] as const)
        it(`tells of the first tool that can write behind a listed result, in ${harness}`, () => {
            for (const [tools, expected] of [
                [["write", "read"], false],
                [["write", "vault"], false],
                [["vault", "read", "grep"], false],
                [["vault", "write"], true],
                [["read", "ledger_total", "read", "bash"], true],
                [["vaulted", "edit"], false],
            ] as const)
                expect([tools, createWrittenFileWatch(LISTED)("s", ran(...tools))]).toEqual([
                    tools,
                    expected,
                ]);
        });

    it("says nothing under the scope of the answer or without a list", () => {
        const messages = ofOpenCode("vault", "write");
        for (const retention of [
            undefined,
            { transient_tools: ["vault"] },
            { transient_tools: ["vault"], transient_scope: "answer" },
            { transient_scope: "session" },
        ])
            expect(createWrittenFileWatch(retention)("s", messages)).toBe(false);
    });

    it("goes on where a summary has taken the result, and for a subagent of the session", () => {
        const watch = createWrittenFileWatch(LISTED);
        expect(watch("parent", ofOpenCode("vault"))).toBe(false);
        expect(watch("parent", ofOpenCode("write"))).toBe(true);
        expect(watch("child", ofOpenCode("write"), "parent")).toBe(true);
        expect(watch("grandchild", ofOpenCode("write"), "child")).toBe(true);
        expect(watch("another", ofOpenCode("write"), "someone")).toBe(false);
    });

    it("takes no command of the person's and no tool still at work for a write of the agent's", () => {
        const byHand = { role: "bashExecution", command: "make", output: "" };
        const running = {
            info: { role: "assistant" },
            parts: [{ type: "tool", tool: "write", state: { status: "running" } }],
        };
        const watch = createWrittenFileWatch({ ...LISTED, transient_tools: ["vault", "bash"] });
        expect(watch("a", [...ofPi("vault"), byHand])).toBe(false);
        expect(watch("b", [...ofOpenCode("vault"), running])).toBe(false);
        expect(watch("c", [byHand, ...ofPi("write")])).toBe(true);
    });
});
