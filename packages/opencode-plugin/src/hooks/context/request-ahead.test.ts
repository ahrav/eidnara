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
        expect(textBytes([1, true, null, undefined])).toBe(0);
        // A Pi row names the typed line beside the message, which holds the same words.
        const message = { role: "user", content: "tidy the README\n\n<block>" };
        const augmented = { id: "e1", userTyped: false, typedLine: "tidy the README", message };
        expect(textBytes(augmented)).toBe(textBytes({ message }));
    });

    it("leaves a picture, a file and a signature out by their place, and no text that looks like one", () => {
        const base64 = `${"QUJD".repeat(400)}Zg==`;
        const dataUrl = `data:image/png;base64,${base64}`;
        const said = (...words: string[]) => Buffer.byteLength(words.join(""));
        // Pi gives a picture as base64 alone, and OpenCode as the url of a file part.
        for (const [value, bytes] of [
            [{ type: "image", data: base64, mimeType: "image/png" }, said("image", "image/png")],
            [{ type: "file", url: dataUrl, mime: "image/png" }, said("file", "image/png")],
            [{ type: "text", text: "hi", textSignature: base64 }, said("text", "hi")],
            [
                { type: "thinking", thinking: "hm", thinkingSignature: base64 },
                said("thinking", "hm"),
            ],
            [
                { type: "toolCall", id: "c", name: "x", arguments: {}, thoughtSignature: base64 },
                said("toolCall", "x"),
            ],
        ] as const)
            expect(textBytes(value)).toBe(bytes);
        for (const text of [base64, "7".repeat(5_000), dataUrl, `${dataUrl} and what it shows`]) {
            const { length } = text;
            expect(textBytes({ type: "text", text })).toBe(4 + length);
            expect(textBytes({ role: "user", content: text })).toBe(4 + length);
            expect(textBytes({ type: "tool", state: { output: text } })).toBe(4 + length);
        }
    });

    it("counts every member of a tool call's arguments, whatever its name", () => {
        const args = {
            files: [{ id: "a.ts", data: "one", details: { snapshot: "two" } }],
            metadata: { type: "image", data: "three", url: "four" },
        };
        const inArguments = Buffer.byteLength("a.tsonetwoimagethreefour");
        for (const call of [
            { type: "toolCall", arguments: args },
            { type: "tool", state: { input: args, metadata: args } },
        ])
            expect(textBytes(call)).toBe(call.type.length + inArguments);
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
