import { afterEach, describe, expect, it, jest, mock, spyOn } from "bun:test";
import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { KERNEL_NOTICES } from "../../shared/host-lifecycle/start-notice";
import { log } from "../../shared/logger";
import {
    __resetNotificationStateForTests,
    type RpcNotification,
    registerNotificationSink,
} from "../../shared/rpc-notifications";
import { HOST_SDK_READ_TIMEOUT_MS } from "../../shared/with-timeout";
import { leaveLink, linkedSentence } from "../../testing/linked-directory";
import {
    __ignoredNotificationTest,
    flushIgnoredMessages,
    MAX_QUEUED_IGNORED_NOTIFICATIONS,
    MAX_QUEUED_NOTIFICATION_DELIVERY_ATTEMPTS,
    PromptRefusedError,
    sendIgnoredMessage,
    sendUserPrompt,
    showHostToast,
    showKernelRefusal,
} from "./send-session-notification";

const DEFAULT_TITLE = "New session - 2026-06-11T12:00:00.000Z";

describe("showHostToast", () => {
    const shown = (showToast: () => unknown) =>
        showHostToast({ tui: { showToast } } as never, {
            title: "Eidnara memory",
            message: "text",
            variant: "info",
            duration: 1_000,
        });

    it("answers false only for a toast the host refused", async () => {
        expect(await shown(async () => ({ data: true }))).toBe(true);
        expect(await shown(async () => ({ error: "no TUI" }))).toBe(false);
        expect(await shown(async () => Promise.reject(new Error("disposed")))).toBe(false);
        expect(
            await shown(() => {
                throw new Error("disposed");
            }),
        ).toBe(false);
    });

    it("counts a toast the host has not answered as shown, since it can still appear", async () => {
        jest.useFakeTimers();
        try {
            const answer = shown(() => new Promise(() => {}));
            await Promise.resolve();
            jest.advanceTimersByTime(HOST_SDK_READ_TIMEOUT_MS);
            expect(await answer).toBe(true);
        } finally {
            jest.useRealTimers();
        }
    });
});

describe("showKernelRefusal", () => {
    it("names a link in the place of the Kernel's directory, and logs no path", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "kernel-linked-")));
        const saved = process.env.XDG_DATA_HOME;
        process.env.XDG_DATA_HOME = join(root, "data");
        const error = spyOn(log, "error").mockImplementation(() => undefined);
        try {
            const place = "eidnara/context/kernel";
            leaveLink(join(root, "data", place), join(root, "disk"));
            const link = linkedSentence(join(root, "data"), place, { isNotice: true });
            const showToast = mock(async (_toast: { body: { message: string } }) => ({
                data: true,
            }));
            const client = { tui: { showToast } } as never;
            expect(await showKernelRefusal(client, "store_unavailable", () => true)).toBe(true);
            expect(showToast.mock.calls.map(([{ body }]) => body.message)).toEqual([
                "Eidnara's project memory is off: the Kernel store could not be opened or read " +
                    `(kernel_unavailable: store_unavailable). ${link} Then open the harness again.`,
            ]);
            expect(error.mock.calls).toEqual([[`[eidnara] ${KERNEL_NOTICES.store_unavailable}`]]);
        } finally {
            error.mockRestore();
            if (saved === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = saved;
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("sendIgnoredMessage", () => {
    afterEach(() => {
        __ignoredNotificationTest.reset();
    });

    it("returns skipped and does not post when the session never gets a real title", async () => {
        __ignoredNotificationTest.setSafeTargetOptions({ attempts: 4, delayMs: 1 });
        const prompt = mock(async () => ({}));
        const get = mock(async () => {
            await null;
            return { title: DEFAULT_TITLE };
        });
        const result = await sendIgnoredMessage(
            { session: { get, prompt } },
            "ses-never-titled",
            "persistent notification",
            {},
        );

        expect(result).toBe("skipped");
        expect(get).toHaveBeenCalledTimes(4);
        expect(prompt).not.toHaveBeenCalled();
    });

    it("retains a forced warning until the session gets a real title", async () => {
        __ignoredNotificationTest.setSafeTargetOptions({ attempts: 4, delayMs: 1 });
        let title = DEFAULT_TITLE;
        const prompt = mock(async () => ({}));
        const get = mock(async () => {
            await null;
            return { title };
        });
        const client = { session: { get, prompt } };

        const result = await sendIgnoredMessage(
            client,
            "ses-command-result",
            "full warning",
            {},
            true,
        );
        expect(result).toBe("queued");
        expect(get).toHaveBeenCalledTimes(1);
        expect(prompt).not.toHaveBeenCalled();
        expect(__ignoredNotificationTest.pendingTexts("ses-command-result")).toEqual([
            "full warning",
        ]);

        title = "Real title";
        await flushIgnoredMessages("ses-command-result");
        expect(prompt).toHaveBeenCalledTimes(1);
        expect(__ignoredNotificationTest.pendingTexts("ses-command-result")).toEqual([]);
    });

    it("uses one title read per retry for a forced warning that remains untitled", async () => {
        const get = mock(async () => ({ title: DEFAULT_TITLE }));
        const prompt = mock(async () => ({}));
        const client = { session: { get, prompt } };

        expect(
            await sendIgnoredMessage(client, "ses-still-untitled", "forced warning", {}, true),
        ).toBe("queued");
        await flushIgnoredMessages("ses-still-untitled");
        await flushIgnoredMessages("ses-still-untitled");

        expect(get).toHaveBeenCalledTimes(3);
        expect(prompt).not.toHaveBeenCalled();
        expect(__ignoredNotificationTest.pendingTexts("ses-still-untitled")).toEqual([
            "forced warning",
        ]);
    });

    it("retains forced warnings and skips ordinary notices when the title read times out", async () => {
        __ignoredNotificationTest.setSafeTargetOptions({
            attempts: 4,
            delayMs: 1,
            readTimeoutMs: 10,
        });
        const client = {
            session: {
                get: () => new Promise<never>(() => {}),
                prompt: mock(async () => ({})),
            },
        };

        expect(
            await sendIgnoredMessage(client, "ses-timeout-forced", "forced warning", {}, true),
        ).toBe("queued");
        expect(__ignoredNotificationTest.pendingTexts("ses-timeout-forced")).toEqual([
            "forced warning",
        ]);
        expect(
            await sendIgnoredMessage(client, "ses-timeout-ordinary", "ordinary notice", {}),
        ).toBe("skipped");
        expect(client.session.prompt).not.toHaveBeenCalled();
    });

    // `messages` supplies the last assistant turn to `resolvePromptContext`.
    // `get` supplies a title so `sendIgnoredMessage` does not skip the session.
    function titledClientWithLastTurn() {
        const prompt = mock(async (_input: unknown) => ({}));
        const get = mock(async () => ({ title: "Real title" }));
        const messages = mock(async () => ({
            data: [
                {
                    info: {
                        role: "assistant",
                        agent: "build",
                        providerID: "anthropic",
                        modelID: "claude-opus-4-8",
                        variant: "thinking",
                    },
                },
            ],
        }));
        return { prompt, get, messages };
    }

    function lastPromptBody(prompt: ReturnType<typeof mock>): Record<string, unknown> {
        const call = prompt.mock.calls.at(-1)?.[0] as { body?: Record<string, unknown> };
        return call?.body ?? {};
    }

    it("queues without creating a user row while the session is active", async () => {
        const session = titledClientWithLastTurn();
        __ignoredNotificationTest.setMidTurnDetector(() => true);

        const result = await sendIgnoredMessage({ session }, "ses-active", "background status", {});

        expect(result).toBe("queued");
        expect(session.prompt).not.toHaveBeenCalled();
        expect(__ignoredNotificationTest.pendingTexts("ses-active")).toEqual(["background status"]);
    });

    it("reports an unknown outcome and aborts when the prompt endpoint never settles", async () => {
        const session = titledClientWithLastTurn();
        let signal: AbortSignal | undefined;
        session.prompt = mock((input: unknown) => {
            signal = (input as { signal?: AbortSignal }).signal;
            return new Promise<never>(() => {});
        });
        __ignoredNotificationTest.setMidTurnDetector(() => false);
        __ignoredNotificationTest.setSendTimeoutMs(20);

        const result = await sendIgnoredMessage({ session }, "ses-hung-prompt", "status", {});

        expect(result).toBe("unknown");
        expect(session.prompt).toHaveBeenCalledTimes(1);
        expect(signal).toBeInstanceOf(AbortSignal);
        expect(signal?.aborted).toBe(true);
        expect(__ignoredNotificationTest.pendingTexts("ses-hung-prompt")).toEqual([]);
    });

    it("does not retry or requeue a deferred notification whose send times out", async () => {
        const session = titledClientWithLastTurn();
        let active = true;
        let signal: AbortSignal | undefined;
        session.prompt = mock((input: unknown) => {
            signal = (input as { signal?: AbortSignal }).signal;
            return new Promise<never>(() => {});
        });
        __ignoredNotificationTest.setMidTurnDetector(() => active);
        __ignoredNotificationTest.setSendTimeoutMs(20);

        await sendIgnoredMessage({ session }, "ses-timeout-flush", "status", {});
        active = false;
        await flushIgnoredMessages("ses-timeout-flush");
        await flushIgnoredMessages("ses-timeout-flush");

        expect(session.prompt).toHaveBeenCalledTimes(1);
        expect(signal?.aborted).toBe(true);
        expect(__ignoredNotificationTest.pendingTexts("ses-timeout-flush")).toEqual([]);
    });

    it("flushes queued notices in order after the session becomes idle", async () => {
        const session = titledClientWithLastTurn();
        let active = true;
        __ignoredNotificationTest.setMidTurnDetector(() => active);

        await sendIgnoredMessage({ session }, "ses-idle-flush", "first status", {});
        await sendIgnoredMessage({ session }, "ses-idle-flush", "second status", {});
        expect(session.prompt).not.toHaveBeenCalled();

        active = false;
        await flushIgnoredMessages("ses-idle-flush");

        expect(
            session.prompt.mock.calls.map((call) => {
                const input = call[0] as { body?: { parts?: Array<{ text?: string }> } };
                return input.body?.parts?.[0]?.text;
            }),
        ).toEqual(["first status", "second status"]);
        expect(__ignoredNotificationTest.pendingTexts("ses-idle-flush")).toEqual([]);
    });

    it("keeps only the newest notices when the active queue is full", async () => {
        const session = titledClientWithLastTurn();
        __ignoredNotificationTest.setMidTurnDetector(() => true);

        for (let index = 0; index < MAX_QUEUED_IGNORED_NOTIFICATIONS + 3; index += 1) {
            await sendIgnoredMessage({ session }, "ses-bounded", `status ${index}`, {});
        }

        expect(__ignoredNotificationTest.pendingTexts("ses-bounded")).toEqual(
            Array.from(
                { length: MAX_QUEUED_IGNORED_NOTIFICATIONS },
                (_, index) => `status ${index + 3}`,
            ),
        );
        expect(session.prompt).not.toHaveBeenCalled();
    });

    it("stops the flush at a retained failure so later notices are not delivered first", async () => {
        const session = titledClientWithLastTurn();
        let failNext = true;
        session.prompt.mockImplementation(async () => {
            if (failNext) {
                failNext = false;
                throw new Error("transient prompt failure");
            }
            return {};
        });
        let active = true;
        __ignoredNotificationTest.setMidTurnDetector(() => active);

        await sendIgnoredMessage({ session }, "ses-order", "older", {});
        await sendIgnoredMessage({ session }, "ses-order", "newer", {});
        active = false;

        await flushIgnoredMessages("ses-order");
        expect(session.prompt).toHaveBeenCalledTimes(1);
        expect(__ignoredNotificationTest.pendingTexts("ses-order")).toEqual(["older", "newer"]);

        await flushIgnoredMessages("ses-order");
        expect(
            session.prompt.mock.calls.map((call) => {
                const input = call[0] as { body?: { parts?: Array<{ text?: string }> } };
                return input.body?.parts?.[0]?.text;
            }),
        ).toEqual(["older", "older", "newer"]);
        expect(__ignoredNotificationTest.pendingTexts("ses-order")).toEqual([]);
    });

    it("retains a queued notice whose deferred flush is skipped for a default title", async () => {
        const originalSetTimeout = globalThis.setTimeout;
        globalThis.setTimeout = ((
            handler: Parameters<typeof setTimeout>[0],
            _timeout?: number,
            ...args: unknown[]
        ) => {
            if (typeof handler === "function") handler(...args);
            return 0 as never;
        }) as typeof setTimeout;

        try {
            const session = titledClientWithLastTurn();
            let title = DEFAULT_TITLE;
            session.get.mockImplementation(async () => ({ title }));
            let active = true;
            __ignoredNotificationTest.setMidTurnDetector(() => active);

            await sendIgnoredMessage({ session }, "ses-untitled", "queued status", {});
            await sendIgnoredMessage({ session }, "ses-untitled", "later status", {});
            active = false;

            await flushIgnoredMessages("ses-untitled");
            expect(session.prompt).not.toHaveBeenCalled();
            expect(__ignoredNotificationTest.pendingTexts("ses-untitled")).toEqual([
                "queued status",
                "later status",
            ]);

            title = "Real title";
            await flushIgnoredMessages("ses-untitled");
            expect(
                session.prompt.mock.calls.map((call) => {
                    const input = call[0] as { body?: { parts?: Array<{ text?: string }> } };
                    return input.body?.parts?.[0]?.text;
                }),
            ).toEqual(["queued status", "later status"]);
            expect(__ignoredNotificationTest.pendingTexts("ses-untitled")).toEqual([]);
        } finally {
            globalThis.setTimeout = originalSetTimeout;
        }
    });

    it("drops a notice at the attempt cap and delivers the tail in the same flush", async () => {
        const session = titledClientWithLastTurn();
        session.prompt.mockImplementation(async (input: unknown) => {
            const text = (input as { body?: { parts?: Array<{ text?: string }> } }).body?.parts?.[0]
                ?.text;
            if (text === "poison") throw new Error("permanent prompt failure");
            return {};
        });
        let active = true;
        __ignoredNotificationTest.setMidTurnDetector(() => active);

        await sendIgnoredMessage({ session }, "ses-poison", "poison", {});
        await sendIgnoredMessage({ session }, "ses-poison", "healthy", {});
        active = false;

        for (let attempt = 1; attempt < MAX_QUEUED_NOTIFICATION_DELIVERY_ATTEMPTS; attempt += 1) {
            await flushIgnoredMessages("ses-poison");
            expect(__ignoredNotificationTest.pendingTexts("ses-poison")).toEqual([
                "poison",
                "healthy",
            ]);
        }

        await flushIgnoredMessages("ses-poison");
        expect(__ignoredNotificationTest.pendingTexts("ses-poison")).toEqual([]);
        expect(
            session.prompt.mock.calls.map((call) => {
                const input = call[0] as { body?: { parts?: Array<{ text?: string }> } };
                return input.body?.parts?.[0]?.text;
            }),
        ).toEqual(["poison", "poison", "poison", "healthy"]);
    });

    it("re-inserts an interrupted flush batch ahead of notices queued during the flush", async () => {
        const session = titledClientWithLastTurn();
        let active = true;
        __ignoredNotificationTest.setMidTurnDetector(() => active);

        await sendIgnoredMessage({ session }, "ses-reorder", "old-1", {});
        await sendIgnoredMessage({ session }, "ses-reorder", "old-2", {});
        active = false;

        // The title lookup is the flush's first await; use it to interleave a new notice and a
        // new active run before the first delivery calls `session.prompt`.
        session.get.mockImplementation(async () => {
            active = true;
            await sendIgnoredMessage({ session }, "ses-reorder", "new", {});
            return { title: "Real title" };
        });

        await flushIgnoredMessages("ses-reorder");

        expect(session.prompt).not.toHaveBeenCalled();
        expect(__ignoredNotificationTest.pendingTexts("ses-reorder")).toEqual([
            "old-1",
            "old-2",
            "new",
        ]);
    });

    it("evicts the oldest entries when an interrupted flush batch overflows the cap", async () => {
        const session = titledClientWithLastTurn();
        let active = true;
        __ignoredNotificationTest.setMidTurnDetector(() => active);

        for (let index = 0; index < MAX_QUEUED_IGNORED_NOTIFICATIONS; index += 1) {
            await sendIgnoredMessage({ session }, "ses-cap", `old-${index}`, {});
        }
        active = false;

        session.get.mockImplementation(async () => {
            active = true;
            await sendIgnoredMessage({ session }, "ses-cap", "new", {});
            return { title: "Real title" };
        });

        await flushIgnoredMessages("ses-cap");

        const pending = __ignoredNotificationTest.pendingTexts("ses-cap");
        expect(pending).toHaveLength(MAX_QUEUED_IGNORED_NOTIFICATIONS);
        expect(pending[0]).toBe("old-1");
        expect(pending.at(-1)).toBe("new");
    });

    it("pins the last assistant turn's agent+model+variant by default (mid-session)", async () => {
        const session = titledClientWithLastTurn();
        const result = await sendIgnoredMessage(
            { session },
            "ses-titled",
            "history_summarizer failed",
            {},
        );
        expect(result).toBe("sent");
        const body = lastPromptBody(session.prompt);
        expect(body.agent).toBe("build");
        expect(body.model).toEqual({ providerID: "anthropic", modelID: "claude-opus-4-8" });
        expect(body.variant).toBe("thinking");
        expect(body.noReply).toBe(true);
    });

    it("queues when prompt context cannot be read and drops the notice after repeated unavailable reads", async () => {
        const session = titledClientWithLastTurn();
        session.messages.mockImplementation(async () => {
            throw new Error("message read failed");
        });

        const result = await sendIgnoredMessage(
            { session },
            "ses-context-unavailable",
            "status",
            {},
        );
        expect(result).toBe("queued");
        expect(session.prompt).not.toHaveBeenCalled();
        expect(__ignoredNotificationTest.pendingTexts("ses-context-unavailable")).toEqual([
            "status",
        ]);

        for (let attempt = 0; attempt < MAX_QUEUED_NOTIFICATION_DELIVERY_ATTEMPTS; attempt++) {
            await flushIgnoredMessages("ses-context-unavailable");
        }

        expect(session.prompt).not.toHaveBeenCalled();
        expect(session.messages).toHaveBeenCalledTimes(
            MAX_QUEUED_NOTIFICATION_DELIVERY_ATTEMPTS + 1,
        );
        expect(__ignoredNotificationTest.pendingTexts("ses-context-unavailable")).toEqual([]);
    });

    it("sends unset context only after a successful empty context read", async () => {
        const session = titledClientWithLastTurn();
        session.messages.mockImplementation(async () => ({ data: [] }));

        const result = await sendIgnoredMessage({ session }, "ses-empty-context", "status", {});

        expect(result).toBe("sent");
        const body = lastPromptBody(session.prompt);
        expect(body.agent).toBeUndefined();
        expect(body.model).toBeUndefined();
        expect(body.variant).toBeUndefined();
    });

    it("passes noReply to promptAsync as well as prompt", async () => {
        const promptAsync = mock(async () => ({}));
        const get = mock(async () => ({ title: "Real title" }));
        const messages = mock(async () => ({
            data: [
                {
                    info: {
                        role: "assistant",
                        agent: "build",
                        providerID: "anthropic",
                        modelID: "claude-opus-4-8",
                    },
                },
            ],
        }));
        await sendIgnoredMessage(
            { session: { get, messages, promptAsync } },
            "ses-prompt-async",
            "async notification",
            {},
        );

        const input = promptAsync.mock.calls[0]?.[0] as { body?: Record<string, unknown> };
        expect(input.body?.noReply).toBe(true);
        expect((input as { signal?: AbortSignal }).signal).toBeInstanceOf(AbortSignal);
    });

    it("caller-supplied model/agent win over resolution", async () => {
        const session = titledClientWithLastTurn();
        await sendIgnoredMessage({ session }, "ses-titled", "explicit", {
            agent: "plan",
            providerId: "openai",
            modelId: "gpt-5.5",
            variant: "high",
        });
        const body = lastPromptBody(session.prompt);
        expect(body.agent).toBe("plan");
        expect(body.model).toEqual({ providerID: "openai", modelID: "gpt-5.5" });
        expect(body.variant).toBe("high");
        expect(session.messages).not.toHaveBeenCalled();
    });

    it("does not inherit the resolved variant when the caller overrides the model", async () => {
        const session = titledClientWithLastTurn();
        await sendIgnoredMessage({ session }, "ses-titled", "explicit model", {
            providerId: "openai",
            modelId: "gpt-5.5",
        });
        const body = lastPromptBody(session.prompt);
        expect(body.agent).toBe("build");
        expect(body.model).toEqual({ providerID: "openai", modelID: "gpt-5.5" });
        expect(body.variant).toBeUndefined();
    });

    it("inherits the resolved variant when the caller names the same model", async () => {
        const session = titledClientWithLastTurn();
        await sendIgnoredMessage({ session }, "ses-titled", "same model", {
            providerId: "anthropic",
            modelId: "claude-opus-4-8",
        });
        const body = lastPromptBody(session.prompt);
        expect(body.model).toEqual({ providerID: "anthropic", modelID: "claude-opus-4-8" });
        expect(body.variant).toBe("thinking");
    });
});

describe("TUI toast delivery", () => {
    afterEach(() => {
        __ignoredNotificationTest.reset();
        __resetNotificationStateForTests();
    });

    async function toastPayloadFor(params: Parameters<typeof sendIgnoredMessage>[3]) {
        const sent: RpcNotification[] = [];
        const unregister = registerNotificationSink({
            sessionId: "ses-tui",
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        try {
            const prompt = mock(async () => ({}));
            const result = await sendIgnoredMessage(
                { session: { prompt } },
                "ses-tui",
                "hello",
                params,
            );
            expect(result).toBe("sent");
            expect(prompt).not.toHaveBeenCalled();
            expect(sent).toHaveLength(1);
            expect(sent[0]?.type).toBe("toast");
            return sent[0]?.payload ?? {};
        } finally {
            unregister();
        }
    }

    it("omits duration when the caller supplies none so the TUI applies toast_duration_ms", async () => {
        const payload = await toastPayloadFor({});
        expect(payload).not.toHaveProperty("duration");
        expect(payload.message).toBe("hello");
    });
});

describe("sendUserPrompt", () => {
    it("prefers promptAsync and sends the text as a single user part", async () => {
        const prompt = mock(async () => ({}));
        const promptAsync = mock(async () => ({}));

        await sendUserPrompt({ session: { prompt, promptAsync } }, "ses-user", "hello");

        expect(prompt).not.toHaveBeenCalled();
        expect(promptAsync).toHaveBeenCalledWith({
            path: { id: "ses-user" },
            signal: expect.any(AbortSignal),
            body: { parts: [{ type: "text", text: "hello" }] },
        });
    });

    it("carries the caller's agent, model, and variant and omits absent ones", async () => {
        const promptAsync = mock(async () => ({}));
        await sendUserPrompt({ session: { promptAsync } }, "ses-user-ctx", "hello", {
            agent: "plan",
            providerId: "anthropic",
            modelId: "claude-opus-4-8",
        });
        expect(promptAsync).toHaveBeenCalledWith({
            path: { id: "ses-user-ctx" },
            signal: expect.any(AbortSignal),
            body: {
                agent: "plan",
                model: { providerID: "anthropic", modelID: "claude-opus-4-8" },
                parts: [{ type: "text", text: "hello" }],
            },
        });
    });

    it("falls back to prompt when promptAsync is absent", async () => {
        const prompt = mock(() => ({}));

        await sendUserPrompt({ session: { prompt } }, "ses-user-sync", "hello");

        expect(prompt).toHaveBeenCalledTimes(1);
    });

    it("sends an augmentation as a second synthetic part on the prompt fallback and omits an empty one", async () => {
        const prompt = mock((_input: unknown) => ({}));
        await sendUserPrompt({ session: { prompt } }, "ses-aug-sync", "hello", {}, "<block>");
        expect(prompt.mock.calls).toEqual([
            [
                {
                    path: { id: "ses-aug-sync" },
                    body: {
                        parts: [
                            { type: "text", text: "hello" },
                            { type: "text", text: "<block>", synthetic: true },
                        ],
                    },
                },
            ],
        ]);

        const promptAsync = mock(async (_input: unknown) => ({}));
        await sendUserPrompt({ session: { promptAsync } }, "ses-aug-blank", "hello", {}, "");
        expect(promptAsync).toHaveBeenCalledWith({
            path: { id: "ses-aug-blank" },
            signal: expect.any(AbortSignal),
            body: { parts: [{ type: "text", text: "hello" }] },
        });
    });

    it("aborts a timed-out promptAsync so it cannot enqueue the prompt later", async () => {
        let signal: AbortSignal | undefined;
        let enqueued = false;
        const promptAsync = mock((input: unknown) => {
            signal = (input as { signal?: AbortSignal }).signal;
            return new Promise<void>((resolve, reject) => {
                const timer = setTimeout(() => {
                    enqueued = true;
                    resolve();
                }, 60);
                signal?.addEventListener(
                    "abort",
                    () => {
                        clearTimeout(timer);
                        reject(signal?.reason);
                    },
                    { once: true },
                );
            });
        });
        __ignoredNotificationTest.setSendTimeoutMs(20);
        try {
            await expect(
                sendUserPrompt({ session: { promptAsync } }, "ses-user-hung", "hello"),
            ).rejects.toThrow("user prompt delivery timed out");
        } finally {
            __ignoredNotificationTest.reset();
        }

        await new Promise((resolve) => setTimeout(resolve, 60));
        expect(promptAsync).toHaveBeenCalledTimes(1);
        expect(signal).toBeInstanceOf(AbortSignal);
        expect(signal?.aborted).toBe(true);
        expect(enqueued).toBe(false);
    });

    /** The error that a send ends in, and whether it says that the prompt is in no session. */
    async function failureOf(session: unknown): Promise<{ message: string; refused: boolean }> {
        const error = await sendUserPrompt({ session }, "ses-refused", "hello").catch(
            (thrown: unknown) => thrown,
        );
        if (!(error instanceof Error)) throw new Error("the prompt was sent");
        return { message: error.message, refused: error instanceof PromptRefusedError };
    }

    it("refuses without a call when the session prompt API is unavailable", async () => {
        const refusal = { message: expect.stringContaining("API unavailable"), refused: true };
        for (const session of [null, {}]) expect(await failureOf(session)).toEqual(refusal);
    });

    it("propagates a rejected prompt call", async () => {
        const promptAsync = mock(async () => {
            throw new Error("session is busy");
        });

        await expect(
            sendUserPrompt({ session: { promptAsync } }, "ses-busy", "hello"),
        ).rejects.toThrow("session is busy");
    });

    // The host's SDK client has no `throwOnError`, so an HTTP error answer resolves as `{ error, response }`.
    it("takes only a client error of promptAsync for a refusal", async () => {
        const stored: string[] = [];
        const answering = (method: string, status?: number) => ({
            [method]: async () => {
                stored.push(method);
                const response = status === undefined ? undefined : new Response(null, { status });
                return { error: { name: "BadRequest", data: { message: "bad part" } }, response };
            },
        });
        for (const [method, status, refused] of [
            ["promptAsync", 400, true],
            ["promptAsync", 404, true],
            // Something between the client and the server can give these behind a prompt that was taken.
            ["promptAsync", 502, false],
            ["promptAsync", undefined, false],
            // The message is stored ahead of the turn that this call waits for.
            ["prompt", 400, false],
            ["prompt", 500, false],
        ] as const)
            expect(await failureOf(answering(method, status)), `${method} ${status}`).toEqual({
                message:
                    'session prompt rejected: {"name":"BadRequest","data":{"message":"bad part"}}',
                refused,
            });
        expect(stored).toHaveLength(6);
    });

    it("accepts a sync prompt whose model turn ended with an error", async () => {
        const prompt = mock(async () => ({ data: { info: { error: { name: "APIError" } } } }));
        await sendUserPrompt({ session: { prompt } }, "ses-turn-error", "hello");
        expect(prompt).toHaveBeenCalledTimes(1);
    });
});
