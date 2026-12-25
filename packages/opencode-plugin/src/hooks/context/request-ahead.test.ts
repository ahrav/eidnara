import { describe, expect, it } from "bun:test";

import { isSummaryRunAlive, namesSummaryRun, pause, textBytes } from "./request-ahead";

describe("the count of a request ahead of its answer", () => {
    it("counts what a provider is sent of a message: its texts, and no id, record or picture", () => {
        const image = `data:image/png;base64,${"A".repeat(5_000)}`;
        const row = {
            info: { id: "msg_1", role: "assistant", path: { cwd: "/project" } },
            parts: [
                { id: "prt_1", messageID: "msg_1", sessionID: "ses", type: "text", text: "héllo" },
                {
                    type: "tool",
                    tool: "read",
                    state: {
                        input: { path: "a.ts" },
                        output: "body",
                        metadata: { output: "body again" },
                        attachments: [{ type: "file", mime: "image/png", url: image }],
                    },
                },
            ],
        };
        const words = ["text", "héllo", "tool", "read", "a.ts", "body", "file", "image/png"];
        expect(textBytes(row)).toBe(Buffer.byteLength(words.join("")));
        // Pi gives a picture as base64 alone. A long text of one letter is no picture where it has a space.
        expect(textBytes({ type: "image", data: `${"QUJD".repeat(400)}Zg==` })).toBe(5);
        expect(textBytes(`${"a".repeat(2_000)} b`)).toBe(2_002);
        expect(textBytes([1, true, null, undefined])).toBe(0);
    });

    it("sees a run to wait for where the daemon began one or follows one", () => {
        for (const [summarizer, isNamed] of [
            [{ fired: false, no_fire: "busy" }, true],
            [{ fired: false, no_fire: "reattaching" }, true],
            [{ fired: false, no_fire: "recovering" }, true],
            [{ fired: true }, true],
            [{ fired: true, started: true }, true],
            [{ fired: true, started: false }, false],
            [{ fired: false, no_fire: "backoff" }, false],
            [{ fired: false, no_fire: "trigger_false" }, false],
            [null, false],
            [undefined, false],
        ] as const)
            expect(namesSummaryRun({ history_summarizer: summarizer })).toBe(isNamed);
        expect(isSummaryRunAlive({ history_summarizer: { run_alive: true } })).toBe(true);
        expect(isSummaryRunAlive({ history_summarizer: { run_alive: false } })).toBe(false);
        for (const status of [{ history_summarizer: { run_alive: "no" } }, {}, null, "ok"])
            expect(isSummaryRunAlive(status)).toBeUndefined();
    });

    it("ends a pause with its signal", async () => {
        const stop = new AbortController();
        const long = pause(600_000, stop.signal);
        stop.abort();
        await long;
        await pause(600_000, stop.signal);
        await pause(0, new AbortController().signal);
    });
});
