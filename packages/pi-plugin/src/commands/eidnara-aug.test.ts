import { afterEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "@eidnara/opencode/features/context/project-identity";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { everyLogCall } from "@eidnara/opencode/testing/every-log-call";
import { plain } from "@eidnara/opencode/testing/plain";
import { createFakePi, fakeContext } from "../__tests__/test-utils";
import * as subagentModule from "../subagent-runner";
import { registerCtxAugCommand } from "./eidnara-aug";

function installRunner(result: unknown) {
    const run = mock(async () => result);
    const runnerConstructor = spyOn(subagentModule, "PiSubagentRunner").mockImplementation(
        () => ({ harness: "pi", run }) as never,
    );
    return { run, constructor: runnerConstructor };
}

const noText = () => "";

const FOUND = { ok: true, assistantText: "Relevant memory context.", durationMs: 5 };
const AUGMENTED =
    "implement feature\n\n<context_researcher-augmentation>\nRelevant memory context.\n</context_researcher-augmentation>";
const HEARS_ESCAPE =
    "🔍 Preparing augmentation… Press Escape to cancel. Your prompt is then not sent.";
const CANCELLED = "/eidnara-aug: cancelled. Prompt not sent.";
const ESCAPE = "\x1b";

type Listener = (data: string) => { consume?: boolean } | undefined;

function typeInTerminal(given: object = {}) {
    const answer = Promise.withResolvers<unknown>();
    const run = mock(({ signal }: { signal: AbortSignal }) => {
        const error = "pi subagent aborted by caller";
        const aborted = { ok: false, reason: "abort", error, durationMs: 5 };
        signal.addEventListener("abort", () => answer.resolve(aborted), { once: true });
        return answer.promise;
    });
    spyOn(subagentModule, "PiSubagentRunner").mockImplementation(() => ({ run }) as never);
    const listeners = new Set<Listener>();
    const notify = mock((_text: string, _level: string) => undefined);
    const onTerminalInput = mock((listener: Listener) => {
        listeners.add(listener);
        return () => listeners.delete(listener);
    });
    const ui = { notify, onTerminalInput };
    const ctx = { ...fakeContext("ses-aug"), mode: "tui", isIdle: () => true, ui, ...given };
    const fake = createFakePi();
    registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
    const command = fake.commands.get("eidnara-aug") as {
        handler: (args: string, ctx: never) => Promise<void>;
    };
    const done = command.handler("implement feature", ctx as never);
    return {
        done,
        answer: () => answer.resolve(FOUND),
        isStopped: () => run.mock.calls[0]?.[0].signal.aborted,
        press: (data: string) =>
            [...listeners].some((listen) => listen(data)?.consume) ? "taken" : "passed",
        said: () => notify.mock.calls.map(([text]) => text),
        sent: fake.sentMessages,
        onTerminalInput,
    };
}

describe("registerCtxAugCommand", () => {
    afterEach(() => {
        mock.restore();
    });

    it("sends the prompt with context_researcher augmentation when context_researcher returns context", async () => {
        const runner = installRunner({
            ok: true,
            assistantText: "Relevant memory context.",
            durationMs: 5,
        });
        try {
            const fake = createFakePi();
            registerCtxAugCommand(
                fake.pi as never,
                { model: "test/model", timeoutMs: 123 },
                noText,
            );
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };

            await command.handler(" implement feature ", fakeContext("ses-aug") as never);

            expect(runner.run).toHaveBeenCalledWith(
                expect.objectContaining({
                    model: "test/model",
                    userMessage: "implement feature",
                    timeoutMs: 123,
                }),
            );
            expect(fake.sentMessages).toEqual([
                "implement feature\n\n<context_researcher-augmentation>\nRelevant memory context.\n</context_researcher-augmentation>",
            ]);
        } finally {
            runner.constructor.mockRestore();
        }
    });

    it("shows why there is no researcher and sends nothing", async () => {
        const fake = createFakePi();
        const notify = mock(() => undefined);
        registerCtxAugCommand(fake.pi as never, undefined, () => "A cause.");
        const command = fake.commands.get("eidnara-aug") as {
            handler: (args: string, ctx: never) => Promise<void>;
        };
        const ctx = { ...fakeContext("ses-aug"), ui: { notify } };

        await command.handler("implement feature", ctx as never);

        expect(notify).toHaveBeenCalledWith("/eidnara-aug: A cause.", "warning");
        expect(fake.sentMessages).toEqual([]);
    });

    it("sends the original prompt unchanged for an empty context_researcher result", async () => {
        const runner = installRunner({
            ok: true,
            assistantText: "No relevant memories found.",
            durationMs: 5,
        });
        try {
            const fake = createFakePi();
            registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };

            await command.handler("implement feature", fakeContext("ses-aug") as never);

            expect(fake.sentMessages).toEqual(["implement feature"]);
        } finally {
            runner.constructor.mockRestore();
        }
    });

    it("says where the prompt goes when a run is on by the time it is sent", async () => {
        for (const result of [
            { ok: true, assistantText: "Relevant memory context.", durationMs: 5 },
            { ok: true, assistantText: "No relevant memories found.", durationMs: 5 },
            { ok: false, reason: "timeout", error: "pi subagent timed out", durationMs: 5 },
        ]) {
            const runner = installRunner(result);
            try {
                const fake = createFakePi();
                registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
                const command = fake.commands.get("eidnara-aug") as {
                    handler: (args: string, ctx: never) => Promise<void>;
                };

                await command.handler("implement feature", fakeContext("ses-aug") as never);

                expect(fake.sentAs).toEqual(["steer"]);
            } finally {
                runner.constructor.mockRestore();
            }
        }
    });

    it("does not send the prompt when the context_researcher run was aborted", async () => {
        const runner = installRunner({
            ok: false,
            reason: "abort",
            error: "pi subagent aborted by caller",
            durationMs: 5,
        });
        try {
            const fake = createFakePi();
            const notify = mock(() => undefined);
            registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };
            const controller = new AbortController();
            controller.abort();
            const ctx = { ...fakeContext("ses-aug"), signal: controller.signal, ui: { notify } };

            await command.handler("implement feature", ctx as never);

            expect(runner.run).toHaveBeenCalledTimes(1);
            expect(fake.sentMessages).toEqual([]);
            expect(notify).toHaveBeenCalledWith(expect.stringContaining("cancelled"), "info");
        } finally {
            runner.constructor.mockRestore();
        }
    });

    it("sends the original prompt when the context_researcher fails for another reason", async () => {
        const runner = installRunner({
            ok: false,
            reason: "timeout",
            error: "pi subagent timed out",
            durationMs: 5,
        });
        try {
            const fake = createFakePi();
            registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };

            await command.handler("implement feature", fakeContext("ses-aug") as never);

            expect(fake.sentMessages).toEqual(["implement feature"]);
        } finally {
            runner.constructor.mockRestore();
        }
    });

    it("logs a failed run's error as its result shows it", async () => {
        const runner = installRunner({
            ok: false,
            reason: "timeout",
            error: plain("stderr: password¦: <REDACTED:password>"),
            durationMs: 5,
        });
        const log = spyOn(loggerModule, "log").mockImplementation(() => {});
        try {
            const fake = createFakePi();
            registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };

            await command.handler("implement feature", fakeContext("ses-aug") as never);

            expect(log.mock.calls.map(([line]) => line)).toEqual([
                expect.stringContaining(plain("(timeout): stderr: password¦: <REDACTED:password>")),
            ]);
        } finally {
            log.mockRestore();
            runner.constructor.mockRestore();
        }
    });

    it("notifies the user when the session directory has no project identity", async () => {
        const runner = installRunner({ ok: true, assistantText: "unused", durationMs: 1 });
        const home = mkdtempSync(join(tmpdir(), "eidnara-pi-eidnara-aug-home-"));
        try {
            __setProjectIdentityTestHooks({ homeDirectory: () => home });
            const fake = createFakePi();
            const notify = mock(() => undefined);
            registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };
            const ctx = { ...fakeContext("ses-aug", home), ui: { notify } };

            await command.handler("implement feature", ctx as never);

            expect(runner.run).not.toHaveBeenCalled();
            expect(fake.sentMessages).toEqual([]);
            expect(notify).toHaveBeenCalledWith(
                expect.stringContaining("no project identity"),
                "warning",
            );
        } finally {
            runner.constructor.mockRestore();
            __resetProjectIdentityForTests();
            rmSync(home, { recursive: true, force: true });
        }
    });

    it("sends the original prompt without a UI when the session directory has no project identity", async () => {
        const runner = installRunner({ ok: true, assistantText: "unused", durationMs: 1 });
        const home = mkdtempSync(join(tmpdir(), "eidnara-pi-eidnara-aug-home-"));
        try {
            __setProjectIdentityTestHooks({ homeDirectory: () => home });
            const fake = createFakePi();
            const notify = mock(() => undefined);
            registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };
            const ctx = { ...fakeContext("ses-aug", home), hasUI: false, ui: { notify } };

            await command.handler("implement feature", ctx as never);

            expect(runner.run).not.toHaveBeenCalled();
            expect(notify).not.toHaveBeenCalled();
            expect(fake.sentMessages).toEqual(["implement feature"]);
        } finally {
            runner.constructor.mockRestore();
            __resetProjectIdentityForTests();
            rmSync(home, { recursive: true, force: true });
        }
    });

    it("does not send the prompt without a UI when the signal is aborted and there is no project identity", async () => {
        const runner = installRunner({ ok: true, assistantText: "unused", durationMs: 1 });
        const home = mkdtempSync(join(tmpdir(), "eidnara-pi-eidnara-aug-home-"));
        try {
            __setProjectIdentityTestHooks({ homeDirectory: () => home });
            const fake = createFakePi();
            registerCtxAugCommand(fake.pi as never, { model: "test/model" }, noText);
            const command = fake.commands.get("eidnara-aug") as {
                handler: (args: string, ctx: never) => Promise<void>;
            };
            const controller = new AbortController();
            controller.abort();
            const ctx = {
                ...fakeContext("ses-aug", home),
                hasUI: false,
                signal: controller.signal,
            };

            await command.handler("implement feature", ctx as never);

            expect(runner.run).not.toHaveBeenCalled();
            expect(fake.sentMessages).toEqual([]);
        } finally {
            runner.constructor.mockRestore();
            __resetProjectIdentityForTests();
            rmSync(home, { recursive: true, force: true });
        }
    });

    it("ends the call on Escape and sends nothing, also where the answer comes with the key", async () => {
        for (const [key, isAnswering] of [
            [ESCAPE, false],
            ["\x1b[27u", false],
            [ESCAPE, true],
        ] as const) {
            const logged = everyLogCall(spyOn);
            const typed = typeInTerminal();
            if (isAnswering) typed.answer();
            expect(typed.press(key)).toBe("taken");
            expect(typed.press(key)).toBe("taken");
            await typed.done;

            expect(typed.isStopped()).toBe(true);
            expect(typed.sent).toEqual([]);
            expect(typed.said()).toEqual([HEARS_ESCAPE, CANCELLED]);
            expect(typed.press(key)).toBe("passed");
            expect(logged.text()).toContain("prompt not sent");
            expect(logged.text()).not.toContain("implement feature");
            logged.restore();
        }
    });

    it("leaves every other key to Pi, and Escape too once the prompt is sent", async () => {
        const typed = typeInTerminal();
        for (const key of ["x", "\r", "\x1b[A", "\x1bb", "\x03"])
            expect(typed.press(key)).toBe("passed");
        expect(typed.isStopped()).toBe(false);
        typed.answer();
        await typed.done;

        expect(typed.sent).toEqual([AUGMENTED]);
        expect(typed.press(ESCAPE)).toBe("passed");
        expect(typed.isStopped()).toBe(false);
        expect(typed.said()).toEqual([HEARS_ESCAPE]);
    });

    it("hands Escape on to Pi where the agent is at work, so that one press stops both", async () => {
        const typed = typeInTerminal({ isIdle: () => false });
        expect(typed.press(ESCAPE)).toBe("passed");
        await typed.done;

        expect(typed.isStopped()).toBe(true);
        expect(typed.sent).toEqual([]);
    });

    it("names no key and listens to none where Pi has no terminal", async () => {
        const typed = typeInTerminal({ mode: "rpc" });
        typed.answer();
        await typed.done;

        expect(typed.onTerminalInput).not.toHaveBeenCalled();
        expect(typed.said()).toEqual(["🔍 Preparing augmentation…"]);
        expect(typed.sent).toEqual([AUGMENTED]);
    });
});
