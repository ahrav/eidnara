import { describe, expect, it } from "bun:test";

import { HostCallError } from "../../shared/host-client/errors";
import { answersLater } from "./module-transport";
import {
    isSummaryRunAlive,
    namesSummaryRun,
    pause,
    SUMMARY_WAIT_NOTICES,
    sureTextBytes,
    textBytes,
} from "./request-ahead";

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
                        title: "what OpenCode shows of it",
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
            title: "five",
            metadata: { type: "image", data: "three", url: "four" },
        };
        const inArguments = Buffer.byteLength("a.tsonetwofiveimagethreefour");
        for (const call of [
            { type: "toolCall", arguments: args },
            { type: "tool", state: { input: args, metadata: args } },
        ])
            expect(textBytes(call)).toBe(call.type.length + inArguments);
    });

    it("counts what an interrupted tool of OpenCode had put out in the place of its error, once", () => {
        const state = (members: object) => ({
            type: "tool",
            state: { status: "error", error: "aborted", ...members },
        });
        const said = (...words: string[]) => Buffer.byteLength(["tool", ...words].join(""));
        const leftOver = {
            output: "left over",
            attachments: [{ type: "file", mime: "image/png", filename: "a.png", url: "data:" }],
        };
        for (const [value, bytes] of [
            [state({ metadata: { interrupted: true, output: "héllo" } }), said("error", "héllo")],
            // An empty output takes the place of the error too.
            [state({ metadata: { interrupted: true, output: "" } }), said("error")],
            [state({ metadata: { interrupted: true } }), said("error", "aborted")],
            [state({ metadata: { interrupted: "yes", output: "x" } }), said("error", "aborted")],
            [state({ metadata: { output: "x" } }), said("error", "aborted")],
            // Nothing else is sent that the call still holds.
            [
                state({ metadata: { interrupted: true, output: "héllo" }, ...leftOver }),
                said("error", "héllo"),
            ],
            [
                state({ metadata: { interrupted: true, output: 7 }, ...leftOver }),
                said("error", "aborted"),
            ],
            [
                state({ metadata: { interrupted: true }, error: undefined, ...leftOver }),
                said("error"),
            ],
            [
                state({
                    status: "completed",
                    error: undefined,
                    output: "body",
                    metadata: { interrupted: true, output: "body" },
                }),
                said("completed", "body"),
            ],
            // The same members in the arguments of a call are the model's own, and each is sent.
            [
                {
                    type: "tool",
                    state: {
                        input: {
                            status: "error",
                            error: "aborted",
                            metadata: { interrupted: true, output: "one" },
                            ...leftOver,
                        },
                    },
                },
                said("error", "aborted", "one", "left over", "file", "image/png", "a.png", "data:"),
            ],
        ] as const) {
            expect({ value, bytes: textBytes(value) }).toEqual({ value, bytes });
        }
        const stopped = state({ metadata: { interrupted: true, output: "héllo" } });
        const holdsMore = state({ metadata: { interrupted: true, output: "héllo" }, ...leftOver });
        expect(sureTextBytes(holdsMore)).toBe(sureTextBytes(stopped));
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

    it("says of the daemon only what holds for each failure that a notice is chosen for", () => {
        const { absent, starting, unanswered, failed } = SUMMARY_WAIT_NOTICES;
        const coded = (code: string) => Object.assign(new Error(code), { code });
        // One that is busy has answered.
        expect(answersLater(new HostCallError("terminal", "full", "server_busy"))).toBe("absent");
        expect(absent).not.toContain("does not answer");
        // One that another command holds may be on its way down.
        expect(answersLater(coded("lifecycle_busy"))).toBe("starting");
        expect(starting).not.toContain("is starting");
        // One that ran all the time, and stayed busy, is told of so as well.
        expect(unanswered).not.toContain("once the daemon runs");
        // One of another install runs, and `eidnara doctor` finds nothing wrong with it.
        expect(answersLater(coded("incompatible_daemon"))).toBe("failed");
        expect(failed).not.toMatch(/`eidnara doctor` says/);
        expect(failed).toContain("notice on the start of its daemon");
        expect(failed).toContain("plugin log");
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
