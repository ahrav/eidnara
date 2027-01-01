import { afterEach, expect, it, spyOn } from "bun:test";
import {
    createProvider,
    fauxAssistantMessage,
    fauxProvider,
    getCurrentSystemPrompt,
    getCurrentTools,
    InMemoryCredentialStore,
} from "@earendil-works/pi-ai";
import {
    type Api,
    type AssistantMessage,
    createAssistantMessageEventStream,
    type Model,
    piMessagesApi,
    registerApiProvider,
    streamSimple,
    unregisterApiProviders,
} from "@earendil-works/pi-ai/compat";
import {
    type ExtensionContext,
    ModelRegistry,
    ModelRuntime,
} from "@earendil-works/pi-coding-agent";
import { piMemoryCaptureExecutor, withoutConversationCacheMarkers } from "./memory-capture-native";

const source = "eidnara-capture-test";
afterEach(() => unregisterApiProviders(source));

it("uses native custom-provider auth without exposing credentials or reasoning", async () => {
    const model: Model<Api> = {
        id: "m",
        name: "custom",
        provider: "custom-native",
        api: source,
        baseUrl: "http://127.0.0.1",
        reasoning: false,
        input: ["text"],
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
        contextWindow: 32000,
        maxTokens: 16000,
    };
    const result: AssistantMessage = {
        role: "assistant",
        content: [{ type: "text", text: '{"ok":true}' }],
        api: source,
        provider: model.provider,
        model: model.id,
        stopReason: "stop",
        timestamp: 0,
        usage: {
            input: 1,
            output: 1,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 2,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
    };
    let calls = 0;
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = (
        requestModel,
        context,
        options,
    ) => {
        calls++;
        // The credential names no endpoint, so the request goes to the catalog model's.
        expect(requestModel.baseUrl).toBe("http://127.0.0.1");
        expect(getCurrentSystemPrompt(context.messages)).toBe("system");
        expect(getCurrentTools(context.messages)).toEqual([]);
        expect(context.messages.filter((message) => message.role !== "system")).toMatchObject([
            { role: "user", content: "source" },
        ]);
        expect(options?.apiKey).toBe("native-refreshed-access");
        expect(options?.headers).toEqual({ "x-native-account": "account" });
        expect(options?.maxTokens).toBe(8000);
        expect(options?.temperature).toBeUndefined();
        const events = createAssistantMessageEventStream();
        events.push({
            type: "thinking_delta",
            contentIndex: 0,
            delta: "hidden reasoning",
            partial: result,
        });
        events.push({ type: "text_delta", contentIndex: 0, delta: '{"ok":true}', partial: result });
        events.push({ type: "done", reason: "stop", message: result });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    let authCalls = 0;
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: (provider: string, id: string) =>
                provider === model.provider && id === model.id ? model : undefined,
            getApiKeyAndHeaders: async () => {
                authCalls++;
                return {
                    ok: true,
                    apiKey: "native-refreshed-access",
                    headers: { "x-native-account": "account" },
                };
            },
        },
    } as never);
    const output = await executor(
        {
            model: "custom-native/m",
            system: "system",
            prompt: "source",
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs: 90000,
        },
        new AbortController().signal,
    );
    expect(output).toEqual({ model: "custom-native/m", text: '{"ok":true}' });
    expect(authCalls).toBe(1);
    expect(calls).toBe(1);
});

it("resolves a canonical lease model to the host provider and returns the lease model", async () => {
    const model: Model<Api> = {
        id: "m",
        name: "codex",
        provider: "openai-codex",
        api: source,
        baseUrl: "http://127.0.0.1",
        reasoning: false,
        input: ["text"],
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
        contextWindow: 32000,
        maxTokens: 16000,
    };
    const result: AssistantMessage = {
        role: "assistant",
        content: [{ type: "text", text: "ok" }],
        api: source,
        provider: model.provider,
        model: model.id,
        stopReason: "stop",
        timestamp: 0,
        usage: {
            input: 1,
            output: 1,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 2,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
    };
    const streamed: string[] = [];
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = (streamModel) => {
        streamed.push(`${streamModel.provider}/${streamModel.id}`);
        const events = createAssistantMessageEventStream();
        events.push({ type: "text_delta", contentIndex: 0, delta: "ok", partial: result });
        events.push({ type: "done", reason: "stop", message: result });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    const booked: string[] = [];
    const executor = piMemoryCaptureExecutor(
        {
            modelRegistry: {
                // Pi registers the OAuth provider as `openai-codex`; the daemon's configured chain
                // names the canonical `openai/...` ref.
                find: (provider: string, id: string) =>
                    provider === "openai-codex" && id === model.id ? model : undefined,
                getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
            },
        } as never,
        (record) => booked.push(`${record.provider}/${record.model}`),
    );
    const output = await executor(
        {
            model: "openai/m",
            system: "system",
            prompt: "source",
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs: 90000,
        },
        new AbortController().signal,
    );
    expect(output).toEqual({ model: "openai/m", text: "ok" });
    expect(streamed).toEqual(["openai-codex/m"]);
    // Pi's totals name the model as Pi lists it, and not as the lease does.
    expect(booked).toEqual(["openai-codex/m"]);
});

function geminiCapture(registeredUnder: string) {
    const model: Model<Api> = {
        id: "gemini-2.5-flash",
        name: "gemini",
        provider: registeredUnder,
        api: source,
        baseUrl: "http://127.0.0.1",
        reasoning: false,
        input: ["text"],
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
        contextWindow: 32000,
        maxTokens: 16000,
    };
    const result: AssistantMessage = {
        role: "assistant",
        content: [{ type: "text", text: "ok" }],
        api: source,
        provider: model.provider,
        model: model.id,
        stopReason: "stop",
        timestamp: 0,
        usage: {
            input: 1,
            output: 1,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 2,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
    };
    const streamed: string[] = [];
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = (streamModel) => {
        streamed.push(`${streamModel.provider}/${streamModel.id}`);
        const events = createAssistantMessageEventStream();
        events.push({ type: "text_delta", contentIndex: 0, delta: "ok", partial: result });
        events.push({ type: "done", reason: "stop", message: result });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    const looked: string[] = [];
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: (provider: string, id: string) => {
                looked.push(`${provider}/${id}`);
                return provider === registeredUnder && id === model.id ? model : undefined;
            },
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
        },
    } as never);
    const capture = (lease: string) =>
        executor(
            {
                model: lease,
                system: "system",
                prompt: "source",
                maxOutputTokens: 8192,
                maxOutputBytes: 131072,
                maxDurationMs: 90000,
            },
            new AbortController().signal,
        );
    return { capture, looked, streamed };
}

it("resolves a google lease model under the google provider", async () => {
    const { capture, looked, streamed } = geminiCapture("google");
    expect(await capture("google/gemini-2.5-flash")).toEqual({
        model: "google/gemini-2.5-flash",
        text: "ok",
    });
    expect(looked).toEqual(["google/gemini-2.5-flash"]);
    expect(streamed).toEqual(["google/gemini-2.5-flash"]);
});

it("resolves a google-antigravity lease in a registry that holds google-antigravity alone", async () => {
    const { capture, looked, streamed } = geminiCapture("google-antigravity");
    expect(await capture("google-antigravity/gemini-2.5-flash")).toEqual({
        model: "google-antigravity/gemini-2.5-flash",
        text: "ok",
    });
    await expect(capture("google/gemini-2.5-flash")).rejects.toMatchObject({
        code: "provider_unavailable",
        obstacle: "Pi has no model google/gemini-2.5-flash",
    });
    expect(looked).toEqual(["google-antigravity/gemini-2.5-flash", "google/gemini-2.5-flash"]);
    expect(streamed).toEqual(["google-antigravity/gemini-2.5-flash"]);
});

/**
 * The word for a stream that ends with an `error` event of `end`, or for a request that throws its text. The adapter
 * reports the answer's status where one is given.
 */
function failedAs(
    end: { errorMessage?: unknown; rawStopReason?: unknown },
    { status, thrown }: { status?: number; thrown?: boolean } = {},
): Promise<string> {
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
            streamSimple: (
                _model: unknown,
                _context: unknown,
                options: { onResponse(response: object): void },
            ) => {
                if (thrown) throw new Error(String(end.errorMessage));
                if (status) options.onResponse({ status, headers: {} });
                const events = createAssistantMessageEventStream();
                const error = { ...captureResult(""), stopReason: "error", ...end } as never;
                events.push({ type: "error", reason: "error", error });
                return events;
            },
        },
    } as never);
    const work = { ...CAPTURE_WORK, model: "custom-native/m" };
    return executor(work, new AbortController().signal).then(
        () => "resolved",
        (error) => (error as { code: string }).code,
    );
}

it("takes a failed stream for the model's failure by its stop reason, whatever its text says of auth or the network", async () => {
    for (const errorMessage of [
        "401 Unauthorized: invalid API key",
        "fetch failed: ECONNREFUSED",
        "Provider is not configured: custom-native",
        "Unknown provider: other-provider",
        "invalid_request_error: unsupported parameter",
        "The model refused to complete the request",
    ]) {
        for (const thrown of [false, true])
            expect([errorMessage, await failedAs({ errorMessage }, { thrown })]).toEqual([
                errorMessage,
                "provider_unavailable",
            ]);
    }
    const errorMessage = "401 Unauthorized: network connection timed out";
    for (const [code, reasons] of [
        [
            "model_failed",
            [
                "refusal",
                "guardrail_intervened",
                "content_filter.refusal",
                "incomplete.content_filter",
                "SAFETY",
                "tool_use",
                // A word of the lists inside a reason, behind its dot or at its start is no such reason.
                "output_validation_failed",
                "failed_moderation",
                "content_filter.ERROR_TOXIC",
                "content_filter.stop",
                "stopped",
            ],
        ],
        // The answer was whole or cut, and its stream broke behind that.
        [
            "provider_unavailable",
            [
                "end",
                "end_turn",
                "pause_turn",
                "stop",
                "stop.end_turn",
                "STOP",
                "stop_sequence",
                "completed",
                "in_progress",
                "queued",
                "cancelled",
                "length",
                "model_length",
                "max_tokens",
                "model_context_window_exceeded",
                "CONTINUATION",
                "incomplete",
                "incomplete.max_output_tokens",
            ],
        ],
        // The reason names a failure of the network or of the server.
        [
            "provider_unavailable",
            [
                "network_error",
                "server_error",
                "upstream_error",
                "overloaded_error",
                "timeout_error",
                "rate_limit_error",
                "upstream_timeout",
                "error",
                "error.server",
                "failed",
                "insufficient_system_resource",
                // The names of the kind that an OpenAI-compatible server passes through, and a word in capitals.
                "connection_error",
                "internal_error",
                "internal_server_error",
                "api_error",
                "provider_error",
                "engine_error",
                "FAILED",
            ],
        ],
    ] as const)
        for (const rawStopReason of reasons)
            expect([rawStopReason, await failedAs({ errorMessage, rawStopReason })]).toEqual([
                rawStopReason,
                code,
            ]);
    // An adapter keeps what its peer sent. A value that is no text, or a blank one, is no reason.
    for (const rawStopReason of [3, "", " "])
        expect(await failedAs({ errorMessage, rawStopReason })).toBe("provider_unavailable");
});

const OVERFLOW = "prompt is too long: 213462 tokens > 200000 maximum";
const THROTTLE = "Too many tokens, please wait before trying again.";
const LONG = "x".repeat(5_000);

// The adapter reports no status here, as an extension's can. A text of the window or of the request's size is the
// model's. One that only counts tokens tells a throttle or a used-up quota as well, and is the provider's.
it.each([
    [
        "a window beside a throttle's word",
        `${OVERFLOW}. Requests can be throttled.`,
        "model_failed",
    ],
    ["a window beside a page's name", `${OVERFLOW}. See the page on rate limits.`, "model_failed"],
    ["a window behind a server's code", `server_error: ${OVERFLOW}`, "model_failed"],
    ["a window ahead of a long rest", `${OVERFLOW} ${LONG}`, "model_failed"],
    [
        "Copilot's window",
        "rate limits apply: prompt token count of 70000 exceeds the limit of 64000",
        "model_failed",
    ],
    ["z.ai's window", "Prompt exceeds max length. See the page on rate limits.", "model_failed"],
    ["z.ai's other text", "Prompt too long. See the page on rate limits.", "model_failed"],
    [
        "Anthropic's window with its answer",
        "input length and `max_tokens` exceed context limit: 188240 + 21333 > 200000",
        "model_failed",
    ],
    [
        "Cohere's window",
        "too many tokens: size limit exceeded by 168512 tokens. Try using shorter or fewer inputs.",
        "model_failed",
    ],
    ["a prompt's numeric limit", "Prompt exceeds the limit of 64000 tokens", "model_failed"],
    [
        "DashScope's window",
        "Range of input length should be [1, 98304]. See the page on rate limits.",
        "model_failed",
    ],
    [
        "Poolside's window",
        "Input length 265330 exceeds the maximum allowed input length of 262144 tokens. See the page on rate limits.",
        "model_failed",
    ],
    [
        "OpenCode Go's size",
        "decoded body exceeds 50331648 bytes. See the page on rate limits.",
        "model_failed",
    ],
    [
        "Anthropic's size",
        '{"error":{"type":"request_too_large","message":"See the page on rate limits."}}',
        "model_failed",
    ],
    [
        "LiteLLM's window",
        "Context Window exceeded for given call. See the page on rate limits.",
        "model_failed",
    ],
    [
        "Together's window",
        "The input (12000 tokens) is longer than the model's context length (8192 tokens). See the page on rate limits.",
        "model_failed",
    ],
    [
        "DS4's window",
        "Prompt has 230000 tokens, but the configured context size is 200000 tokens. See the page on rate limits.",
        "model_failed",
    ],
    [
        "LiteLLM's other text",
        "Requested token count exceeds the model's maximum context length of 131072 tokens. See the page on rate limits.",
        "model_failed",
    ],
    [
        "Cohere's older text",
        "too many tokens: total number of tokens in the prompt cannot exceed 4081 - received 4292.",
        "model_failed",
    ],
    // The status stands ahead of the text.
    ["a 413 beside a page's name", "413: See the page on rate limits.", "model_failed"],
    ["a 413 behind an adapter's name", "Mistral API error (413): Too many tokens", "model_failed"],
    ["a 400 at the head", "400: Too many tokens", "model_failed"],
    ["a 429 beside a window", `429: ${OVERFLOW}`, "provider_unavailable"],
    ["a 429 inside a window's text", `${OVERFLOW} (429)`, "model_failed"],
    [
        "a count of tokens ahead of a window",
        "429,512 tokens exceed the maximum context length of 200,000",
        "model_failed",
    ],
    ["a 413's words", "request entity too large", "model_failed"],
    ["a count of tokens", "Too many tokens", "provider_unavailable"],
    ["a used-up count", "Token limit exceeded", "provider_unavailable"],
    ["a numeric limit", "Usage exceeds the limit of 6000", "provider_unavailable"],
    ["a 429 at the head", "429 Too many tokens", "provider_unavailable"],
    [
        "a code at the head",
        "Error Code usage_not_included: Too many tokens",
        "provider_unavailable",
    ],
    [
        "a code in brackets",
        "403 Forbidden: Token limit exceeded (insufficient_quota)",
        "provider_unavailable",
    ],
    [
        "a server's code in a body",
        '503: {"error":{"code":"server_error","message":"Too many tokens in flight"}}',
        "provider_unavailable",
    ],
    [
        "a quota with a number",
        "insufficient_quota: Monthly account usage exceeds the limit of 1000 credits.",
        "provider_unavailable",
    ],
    [
        "a count of 413 in a server's text",
        "server_error: Internal error after 413 ms: context deadline exceeded",
        "provider_unavailable",
    ],
    [
        "a body that pi-ai cut",
        `503: {"message":"Too many tokens","detail":"${"x".repeat(3_950)}... [truncated 90 chars]`,
        "provider_unavailable",
    ],
    ["a throttle", THROTTLE, "provider_unavailable"],
    ["a throttle behind a long text", `${LONG} ${THROTTLE}`, "provider_unavailable"],
    ["a count ahead of a long text", `Too many tokens ${LONG} rate limit`, "provider_unavailable"],
    // The code of an invalid prompt tells nothing without a failed response.
    [
        "an invalid prompt's code",
        "invalid_prompt: The model did not answer.",
        "provider_unavailable",
    ],
] as const)("judges a failed stream with no stop reason by its text: %s", async (_name, errorMessage, code) => {
    expect(await failedAs({ errorMessage })).toBe(code);
});

it("judges a failed stream by its stop reason, then by its answer's status, then by its text", async () => {
    const counted = "Too many tokens";
    for (const [end, status, code] of [
        // A size and a throttle that the text does not tell.
        [{ errorMessage: "See the page on rate limits." }, 413, "model_failed"],
        [{ errorMessage: LONG }, 413, "model_failed"],
        // Groq's refusal of one request that is larger than a quota.
        [
            {
                errorMessage:
                    "Request too large for model `m` on tokens per minute (TPM): Limit 7000, Requested 7362, please reduce your message size and try again.",
            },
            413,
            "model_failed",
        ],
        [{ errorMessage: OVERFLOW }, 429, "provider_unavailable"],
        // A count of tokens is the request's fault with a 400 alone.
        [{ errorMessage: counted }, 400, "model_failed"],
        [{ errorMessage: "Token limit exceeded" }, 400, "model_failed"],
        [{ errorMessage: "Input exceeds the limit of 6000" }, 400, "model_failed"],
        [{ errorMessage: counted }, 200, "provider_unavailable"],
        // The stream was a 200, and it relays an answer with a status of its own.
        [{ errorMessage: `400: ${counted}` }, 200, "model_failed"],
        [{ errorMessage: `429: ${OVERFLOW}` }, 200, "provider_unavailable"],
        [{ errorMessage: counted }, 403, "provider_unavailable"],
        [{ errorMessage: counted }, 503, "provider_unavailable"],
        // A server can refuse a prompt over the window with a 500.
        [{ errorMessage: OVERFLOW }, 500, "model_failed"],
        // The status can be an earlier attempt's, and an answer that was refused is none.
        [{ errorMessage: "", rawStopReason: "refusal" }, 429, "model_failed"],
        [{ errorMessage: counted, rawStopReason: "rate_limit_error" }, 200, "provider_unavailable"],
        [{ errorMessage: OVERFLOW, rawStopReason: "rate_limit_error" }, 200, "model_failed"],
        [{ errorMessage: OVERFLOW, rawStopReason: " " }, 200, "model_failed"],
        // A peer's text that is no text tells nothing.
        [{ errorMessage: ["Prompt too long"] }, 200, "provider_unavailable"],
        [{ errorMessage: { message: OVERFLOW } }, 200, "provider_unavailable"],
        [{ errorMessage: [OVERFLOW], rawStopReason: "refusal" }, 200, "model_failed"],
    ] as const)
        expect([end, status, await failedAs(end, { status })]).toEqual([end, status, code]);
});

it("judges a stream by its last event, and one without a last event by its message", async () => {
    let finish: (events: ReturnType<typeof createAssistantMessageEventStream>) => void = () => {};
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
            streamSimple: () => {
                const events = createAssistantMessageEventStream();
                finish(events);
                return events;
            },
        },
    } as never);
    const codeOf = async (end: typeof finish) => {
        finish = end;
        const work = { ...CAPTURE_WORK, model: "custom-native/m" };
        return executor(work, new AbortController().signal).then(
            () => "resolved",
            (error) => (error as { code: string }).code,
        );
    };
    const whole = captureResult("ok");
    expect(await codeOf((s) => s.push({ type: "done", reason: "stop", message: whole }))).toBe(
        "resolved",
    );
    expect(
        await codeOf((s) =>
            s.push({
                type: "done",
                reason: "toolUse",
                message: { ...whole, stopReason: "toolUse" },
            }),
        ),
    ).toBe("model_failed");
    // A peer's record that gives no reason reports no end of the model's.
    for (const reason of [undefined, "", " ", 3, {}]) {
        const bare = { type: "done", reason, message: whole } as never;
        expect(await codeOf((s) => s.push(bare))).toBe("provider_unavailable");
    }
    const elsewhere = { ...whole, provider: "other" };
    expect(await codeOf((s) => s.push({ type: "done", reason: "stop", message: elsewhere }))).toBe(
        "model_failed",
    );
    // An extension's stream can end with a message and no last event.
    for (const stopReason of ["error", "length"] as const) {
        expect(await codeOf((s) => s.end({ ...whole, stopReason }))).toBe("provider_unavailable");
        // Another provider's or model's answer is the model's failure, however it ended.
        for (const other of [{ provider: "other" }, { model: "other" }])
            expect(await codeOf((s) => s.end({ ...whole, ...other, stopReason }))).toBe(
                "model_failed",
            );
    }
    expect(await codeOf((s) => s.end(whole))).toBe("resolved");
});

it("ends a stream that still sends text at the time limit, and its request with it", async () => {
    let request: AbortSignal | undefined;
    // The executor's timer is the first one behind the stream's start.
    const timers = spyOn(globalThis, "setTimeout");
    let earlier = 0;
    let events = createAssistantMessageEventStream();
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
            streamSimple: (
                _model: unknown,
                _context: unknown,
                options: { signal: AbortSignal },
            ) => {
                request = options.signal;
                events = createAssistantMessageEventStream();
                const message = captureResult("");
                // Text every 5 ms for a second, and then a whole answer.
                let left = 200;
                const sending = setInterval(() => {
                    events.push({
                        type: "text_delta",
                        contentIndex: 0,
                        delta: "x",
                        partial: message,
                    });
                    if (--left > 0) return;
                    clearInterval(sending);
                    events.push({ type: "done", reason: "stop", message });
                }, 5);
                earlier = timers.mock.calls.length;
                return events;
            },
        },
    } as never);
    const work = { ...CAPTURE_WORK, model: "custom-native/m", maxDurationMs: 53 };
    try {
        await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
            code: "provider_unavailable",
        });
        expect(timers.mock.calls[earlier]?.[1]).toBe(53);
    } finally {
        timers.mockRestore();
    }
    expect(request?.aborted).toBe(true);
    // The text that still comes is not kept: a reader meets the stream's end.
    expect((await events[Symbol.asyncIterator]().next()).done).toBe(true);
});

// Pi's context throws from each of its members once its session is replaced or reloaded.
it("reports a lookup of the model that throws as provider_unavailable, and as cancelled behind the caller's abort", async () => {
    const caller = new AbortController();
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => {
                throw new Error("This extension context is stale");
            },
        },
    } as never);
    const work = { ...CAPTURE_WORK, model: "custom-native/m" };
    await expect(executor(work, caller.signal)).rejects.toMatchObject({
        code: "provider_unavailable",
    });
    caller.abort();
    await expect(executor(work, caller.signal)).rejects.toMatchObject({ code: "cancelled" });
});

it("ends an answer at the byte limit, and its request with it, and reports the caller's abort ahead of any end", async () => {
    let request: AbortSignal | undefined;
    let send: (events: ReturnType<typeof createAssistantMessageEventStream>) => void = () => {};
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
            streamSimple: (
                _model: unknown,
                _context: unknown,
                options: { signal: AbortSignal },
            ) => {
                request = options.signal;
                const events = createAssistantMessageEventStream();
                send(events);
                return events;
            },
        },
    } as never);
    const work = {
        ...CAPTURE_WORK,
        model: "custom-native/m",
        maxOutputBytes: 4,
        maxDurationMs: 1_000,
    };
    const text = (delta: string) => ({
        type: "text_delta" as const,
        contentIndex: 0,
        delta,
        partial: captureResult(""),
    });
    // The stream stays open and goes on behind the abort: the executor ends it. Its text has five bytes in three
    // characters.
    let open = createAssistantMessageEventStream();
    send = (events) => {
        open = events;
        for (const delta of ["éa", "é"]) events.push(text(delta));
    };
    await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
        code: "output_limit",
    });
    expect(request?.aborted).toBe(true);
    open.push(text("f"));
    expect((await open[Symbol.asyncIterator]().next()).done).toBe(true);

    // An answer of the limit's own size is whole.
    send = (events) => {
        events.push(text("éé"));
        events.push({ type: "done", reason: "stop", message: captureResult("éé") });
    };
    expect(await executor(work, new AbortController().signal)).toEqual({
        model: "custom-native/m",
        text: "éé",
    });

    for (const reason of ["length", "toolUse"] as const) {
        const caller = new AbortController();
        send = (events) => {
            caller.abort();
            const message = { ...captureResult(""), stopReason: reason };
            events.push({ type: "done", reason, message });
        };
        await expect(executor(work, caller.signal)).rejects.toMatchObject({ code: "cancelled" });
    }
});

const captureModel: Model<Api> = {
    id: "m",
    name: "custom",
    provider: "custom-native",
    api: source,
    baseUrl: "http://127.0.0.1",
    reasoning: false,
    input: ["text"],
    cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
    contextWindow: 32000,
    maxTokens: 16000,
};

function captureResult(text: string): AssistantMessage {
    return {
        role: "assistant",
        content: [{ type: "text", text }],
        api: source,
        provider: captureModel.provider,
        model: captureModel.id,
        stopReason: "stop",
        timestamp: 0,
        usage: {
            input: 1,
            output: 1,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 2,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
    };
}

// Rejects a report with a cache count in the input or without the reasoning in the output, one for a message without whole
// counts, with reasoning alone or of another model, one of a broken stream's opening, and none for an answer that was cut.
// Pi's totals get the call once where the daemon gets its report: a copy of what Pi says it took, under the model's own
// provider, with the provider's cost or else the price that Pi lists. Rejects the wire's four counts in Pi's entry, an
// entry for a call that told no counts or whose whole input the daemon would not take, none for a cut answer, a cost
// that Pi's footer could not add up, and a report or an entry for a call that was cancelled ahead of its last event.
it("reports the call's counts with the reasoning in the output, and nothing where Pi names none", async () => {
    const cost = { input: 0.31, output: 0.17, cacheRead: 0.05, cacheWrite: 0.02, total: 0.55 };
    const counts = { input: 31, output: 17, cacheRead: 5, cacheWrite: 2, cost };
    // One, two, one and three USD a token: 31 + 34 + 5 + 6.
    const rates = { input: 1e6, output: 2e6, cacheRead: 1e6, cacheWrite: 3e6 };
    const listed = { input: 31, output: 34, cacheRead: 5, cacheWrite: 6, total: 76 };
    // An uncached input of zero is a report where a cache count stands beside it.
    const uncached = { ...counts, input: 0 };
    const cut = { stopReason: "length" };
    // The last members of each are whether the stream ends by its message alone, with no `done` event, and whether the
    // caller ends the call while its events wait to be read.
    for (const [usage, text, more, end, isReported, isAlone, isCancelled] of [
        [{ ...counts, reasoning: 9 }, "{}", {}, undefined, true],
        [counts, "{}", {}, undefined, true],
        [counts, "{}", cut, "output_limit", true],
        [counts, "{}", { stopReason: "toolUse" }, "model_failed", true],
        [counts, "{}", {}, undefined, true, true],
        [counts, "{}", cut, "provider_unavailable", true, true],
        [counts, "{}", { stopReason: "error" }, "provider_unavailable", false, true],
        [counts, "{}", { stopReason: "aborted" }, "provider_unavailable", false, true],
        [counts, "{}", { stopReason: "pending" }, "provider_unavailable", false, true],
        [counts, "{}", { ...cut, model: "other" }, "output_limit", false],
        [counts, "", {}, undefined, false],
        [undefined, "{}", {}, undefined, false],
        [{ ...counts, cacheRead: undefined }, "{}", {}, undefined, false],
        [{ ...counts, input: 30.5 }, "{}", {}, undefined, false],
        [{ ...counts, reasoning: 9.5 }, "{}", {}, undefined, false],
        [{ ...counts, reasoning: -9 }, "{}", {}, undefined, false],
        [{ ...counts, output: 9, reasoning: 9 }, "{}", {}, undefined, false],
        [{ ...counts, cost: undefined }, "{}", {}, undefined, true],
        [{ ...counts, cost: { ...cost, total: Number.NaN } }, "{}", {}, undefined, true],
        [{ ...counts, cost: { ...cost, total: "0.55" } }, "{}", {}, undefined, true],
        [uncached, "{}", {}, undefined, true],
        [{ ...counts, input: 0, cacheRead: 0, cacheWrite: 0 }, "{}", {}, undefined, false],
        [{ ...counts, input: Number.MAX_SAFE_INTEGER }, "{}", {}, undefined, false],
        [counts, "{}", cut, "cancelled", false, false, true],
        [counts, "{}", { stopReason: "toolUse" }, "cancelled", false, false, true],
    ] as const) {
        const reported: unknown[] = [];
        const booked: { usage: { cost?: unknown } }[] = [];
        const caller = new AbortController();
        const message = { ...captureResult(text), usage, ...more } as AssistantMessage;
        const ctx = {
            modelRegistry: {
                find: () => ({ ...captureModel, cost: rates }),
                getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "key" }),
                streamSimple: () => {
                    const events = createAssistantMessageEventStream();
                    if (text !== "")
                        events.push({
                            type: "text_delta",
                            contentIndex: 0,
                            delta: text,
                            partial: message,
                        });
                    if (isAlone) events.end(message);
                    else
                        events.push({ type: "done", reason: message.stopReason, message } as never);
                    if (isCancelled) caller.abort();
                    return events;
                },
            },
        };
        // Pi throws on a session that it has replaced, and the reading's answer stands all the same.
        const executor = piMemoryCaptureExecutor(ctx as never, (record) => {
            booked.push(record);
            throw new Error("Pi replaced the session");
        });
        const ended = await executor(
            { ...CAPTURE_WORK, model: "custom-native/m" },
            caller.signal,
            (said) => reported.push(said),
        ).catch((error) => error.code);
        expect(ended).toEqual(end ?? { model: "custom-native/m", text });
        const said = {
            input: usage === uncached ? 0 : 31,
            output: 17,
            cache_read: 5,
            cache_write: 2,
        };
        expect(reported).toEqual(isReported ? [said] : []);
        // The provider's cost where the message has the fixture's own, and else the listed price.
        const spent = {
            ...usage,
            cost: usage?.cost === cost ? cost : { ...listed, totalFromProvider: false },
        };
        const entry = {
            kind: "eidnara_extraction",
            provider: "custom-native",
            model: "m",
            usage: spent,
        };
        expect(booked).toEqual(isReported ? [entry] : []);
        // A copy, so that nothing a provider does to its message later changes Pi's entry.
        const shared = booked.filter(({ usage: { cost: sum } }) => sum === usage?.cost);
        expect([shared, booked.filter((record) => record.usage === usage)]).toEqual([[], []]);
    }
});

it("sends a capture payload whose only cache marker follows the system prompt", async () => {
    const result = captureResult("{}");
    const sent: unknown[] = [];
    const converse = {
        system: [{ text: "instructions" }, { cachePoint: { type: "default" } }],
        messages: [
            { role: "user", content: [{ text: "sources" }, { cachePoint: { type: "default" } }] },
        ],
    };
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = (
        requestModel,
        _context,
        options,
    ) => {
        const events = createAssistantMessageEventStream();
        void Promise.resolve(options?.onPayload?.(converse, requestModel)).then((payload) => {
            sent.push(payload ?? converse);
            events.push({ type: "text_delta", contentIndex: 0, delta: "{}", partial: result });
            events.push({ type: "done", reason: "stop", message: result });
        });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "key" }),
        },
    } as never);
    await executor(
        {
            model: "custom-native/m",
            system: "instructions",
            prompt: "sources",
            maxOutputTokens: 100,
            maxOutputBytes: 1000,
            maxDurationMs: 1000,
        } as never,
        new AbortController().signal,
    );
    expect(sent).toEqual([
        {
            system: [{ text: "instructions" }, { cachePoint: { type: "default" } }],
            messages: [{ role: "user", content: [{ text: "sources" }] }],
        },
    ]);
});

it("removes cache markers from user messages and keeps the system prompt's marker", () => {
    const marker = { type: "ephemeral" };
    const anthropic = {
        system: [{ type: "text", text: "instructions", cache_control: marker }],
        messages: [
            { role: "user", content: [{ type: "text", text: "sources", cache_control: marker }] },
        ],
    };
    expect(withoutConversationCacheMarkers(anthropic)).toEqual({
        system: anthropic.system,
        messages: [{ role: "user", content: [{ type: "text", text: "sources" }] }],
    });
    // An OpenAI-completions payload with Anthropic cache control carries the system prompt as a message.
    const completions = {
        max_completion_tokens: 100,
        messages: [
            {
                role: "system",
                content: [{ type: "text", text: "instructions", cache_control: marker }],
            },
            {
                role: "assistant",
                content: [{ type: "text", text: "earlier answer", cache_control: marker }],
            },
            { role: "user", content: [{ type: "text", text: "sources", cache_control: marker }] },
        ],
    };
    // Only user messages lose their marker: the system and assistant messages come back as sent.
    expect(withoutConversationCacheMarkers(completions)).toEqual({
        max_completion_tokens: 100,
        messages: [
            completions.messages[0],
            completions.messages[1],
            { role: "user", content: [{ type: "text", text: "sources" }] },
        ],
    });
    const developer = {
        messages: [
            { role: "developer", content: [{ type: "text", text: "i", cache_control: marker }] },
        ],
    };
    expect(withoutConversationCacheMarkers(developer)).toEqual(developer);
    const plain = { messages: [{ role: "user", content: "text" }], input: "x" };
    expect(withoutConversationCacheMarkers(plain)).toEqual(plain);
    // A payload that carries its conversation outside `messages` is returned as the same object.
    const responses = { input: [], max_output_tokens: 1 };
    expect(withoutConversationCacheMarkers(responses)).toBe(responses);
    // A marker member beside other members is removed and the rest of its block stays. A block
    // whose only own member is `cachePoint` is dropped, whatever the member's value.
    const point = { type: "default" };
    const mixed = {
        messages: [
            {
                role: "user",
                content: [
                    { text: "prompt text", cachePoint: point },
                    { cachePoint: null },
                    { cachePoint: "default" },
                    { type: "text", text: "both", cachePoint: point, cache_control: marker },
                    { cachePoint: point, cache_control: marker },
                    Object.assign(Object.create({ cachePoint: point }), { text: "inherited" }),
                    ["nested"],
                ],
            },
        ],
    };
    expect(JSON.parse(JSON.stringify(withoutConversationCacheMarkers(mixed)))).toEqual({
        messages: [
            {
                role: "user",
                content: [
                    { text: "prompt text" },
                    { type: "text", text: "both" },
                    { text: "inherited" },
                    ["nested"],
                ],
            },
        ],
    });
});

it("leaves the Bedrock payload Pi builds with one cache point, after the system prompt", async () => {
    const wire: unknown[] = [];
    const server = Bun.serve({
        hostname: "127.0.0.1",
        port: 0,
        async fetch(request) {
            wire.push(await request.json());
            return new Response("{}", { status: 400 });
        },
    });
    const bedrock: Model<Api> = {
        ...captureModel,
        id: "anthropic.claude-sonnet-4-5",
        name: "Claude Sonnet 4.5",
        provider: "amazon-bedrock",
        api: "bedrock-converse-stream",
        baseUrl: `http://127.0.0.1:${server.port}`,
    };
    let built: unknown;
    try {
        const stream = streamSimple(
            bedrock,
            {
                systemPrompt: "instructions",
                messages: [{ role: "user", content: "sources", timestamp: 0 }],
                tools: [],
            },
            {
                env: {
                    AWS_ACCESS_KEY_ID: "test",
                    AWS_SECRET_ACCESS_KEY: "test",
                    AWS_REGION: "us-west-2",
                    // The listener speaks HTTP/1.1; the SDK's default handler is HTTP/2.
                    AWS_BEDROCK_FORCE_HTTP1: "1",
                },
                maxRetries: 0,
                onPayload: (payload) => {
                    built = structuredClone(payload);
                    return withoutConversationCacheMarkers(payload);
                },
            },
        );
        for await (const _event of stream) void _event;
    } finally {
        await server.stop(true);
    }
    const point = { cachePoint: { type: "default" } };
    expect(built).toMatchObject({
        system: [{ text: "instructions" }, point],
        messages: [{ role: "user", content: [{ text: "sources" }, point] }],
    });
    // The request body the provider endpoint received is the payload `onPayload` returned.
    expect(wire).toHaveLength(1);
    expect(wire[0]).toMatchObject({
        system: [{ text: "instructions" }, point],
        messages: [{ role: "user", content: [{ text: "sources" }] }],
    });
});

it("streams through the registry of a Pi that registers its provider natively", async () => {
    // The provider exists only in the model runtime, as one an extension registers does, so a
    // capture that streamed through pi-ai's API registry would find no provider for its api.
    const faux = fauxProvider({
        api: "eidnara-capture-native-only",
        provider: "native-only",
        models: [{ id: "m", contextWindow: 32_000, maxTokens: 16_000 }],
    });
    const seen: { system: string; messages: unknown[]; tools: unknown[]; options: unknown }[] = [];
    faux.setResponses([
        (context, options) => {
            seen.push({
                system: getCurrentSystemPrompt(context.messages),
                messages: context.messages.filter((message) => message.role !== "system"),
                tools: getCurrentTools(context.messages),
                options,
            });
            return fauxAssistantMessage('{"ok":true}');
        },
    ]);
    const runtime = await ModelRuntime.create({
        credentials: new InMemoryCredentialStore(),
        modelsPath: null,
        refreshOnCreate: false,
    });
    runtime.registerNativeProvider(faux.provider);
    await runtime.setRuntimeApiKey("native-only", "native-key");
    const executor = piMemoryCaptureExecutor({
        modelRegistry: new ModelRegistry(runtime),
    } as unknown as ExtensionContext);
    const output = await executor(
        {
            model: "native-only/m",
            system: "capture instructions",
            prompt: "source",
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs: 90000,
        },
        new AbortController().signal,
    );
    expect(output).toEqual({ model: "native-only/m", text: '{"ok":true}' });
    // min(8192 requested, 16000 model maximum, 32000 / 4 of the context window)
    expect(seen[0]?.options).toMatchObject({ maxTokens: 8000, maxRetries: 0, timeoutMs: 90000 });
    const forwarded = seen[0]?.options as { signal?: unknown; onPayload?: unknown } | undefined;
    expect(forwarded?.signal).toBeInstanceOf(AbortSignal);
    expect(forwarded?.onPayload).toBe(withoutConversationCacheMarkers);
    expect(seen).toMatchObject([
        {
            system: "capture instructions",
            messages: [{ role: "user", content: "source" }],
            tools: [],
        },
    ]);
});

it("sends a capture to the endpoint its credential names on a registry that cannot stream", async () => {
    let requested: string | undefined;
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = (model) => {
        requested = model.baseUrl;
        const events = createAssistantMessageEventStream();
        events.push({ type: "done", reason: "stop", message: captureResult("ok") });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({
                ok: true,
                apiKey: "key",
                baseUrl: "http://127.0.0.2/account",
            }),
        },
    } as never);
    await executor(
        {
            model: "custom-native/m",
            system: "system",
            prompt: "source",
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs: 90000,
        },
        new AbortController().signal,
    );
    expect(requested).toBe("http://127.0.0.2/account");
    expect(captureModel.baseUrl).toBe("http://127.0.0.1");
});

async function runtimeWith(...providers: Parameters<ModelRuntime["registerNativeProvider"]>[0][]) {
    const runtime = await ModelRuntime.create({
        credentials: new InMemoryCredentialStore(),
        modelsPath: null,
        refreshOnCreate: false,
    });
    for (const provider of providers) runtime.registerNativeProvider(provider);
    return runtime;
}

const CAPTURE_WORK = {
    system: "capture instructions",
    prompt: "source",
    maxOutputTokens: 8192,
    maxOutputBytes: 131072,
    maxDurationMs: 90000,
};

it("reports a provider with no credential as provider_unavailable and sends nothing", async () => {
    let streams = 0;
    const counted = () => {
        streams++;
        const events = createAssistantMessageEventStream();
        events.push({ type: "done", reason: "stop", message: captureResult("ok") });
        return events;
    };
    const keyless = createProvider({
        id: "no-credential",
        auth: { apiKey: { name: "Key", resolve: async () => undefined } },
        models: [{ ...captureModel, provider: "no-credential", api: "eidnara-no-credential" }],
        api: { stream: counted, streamSimple: counted },
    });
    const executor = piMemoryCaptureExecutor({
        modelRegistry: new ModelRegistry(await runtimeWith(keyless)),
    } as unknown as ExtensionContext);
    const call = executor(
        { ...CAPTURE_WORK, model: "no-credential/m" },
        new AbortController().signal,
    );
    await expect(call).rejects.toMatchObject({
        code: "provider_unavailable",
        obstacle: "Pi reports no credential for no-credential/m",
    });
    expect(streams).toBe(0);
});

it("names a missing credential by Pi's own words for it alone, under the name that the user wrote", async () => {
    const model: Model<Api> = { ...captureModel, provider: "openai-codex" };
    let auth: unknown;
    let errorMessage = "";
    const streamSimple = () => {
        const events = createAssistantMessageEventStream();
        const error = { ...captureResult(""), stopReason: "error" as const, errorMessage };
        events.push({ type: "error", reason: "error", error });
        return events;
    };
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: (provider: string) => (provider === "openai-codex" ? model : undefined),
            getApiKeyAndHeaders: async () => auth,
            streamSimple,
        },
    } as never);
    const obstacleFor = async (): Promise<string | undefined> => {
        try {
            await executor({ ...CAPTURE_WORK, model: "openai/m" }, new AbortController().signal);
        } catch (error) {
            return (error as { obstacle?: string }).obstacle;
        }
        return "resolved";
    };
    const key = "key";
    auth = { ok: true, apiKey: key, headers: {} };
    for (const [words, obstacle] of [
        ["Provider is not configured: openai-codex", "Pi reports no credential for openai/m"],
        ["No API key for provider: openai-codex", "Pi reports no credential for openai/m"],
        ["Provider is not configured: openai", undefined],
        ["Unknown provider: openai-codex", undefined],
        ["OAuth refresh failed for openai-codex: invalid_grant", undefined],
        ["401 Unauthorized: invalid API key", undefined],
    ] as const) {
        errorMessage = words;
        expect(await obstacleFor(), words).toBe(obstacle);
    }
    auth = { ok: false, error: 'No API key found for "openai-codex"' };
    expect(await obstacleFor()).toBe("Pi reports no credential for openai/m");
    auth = { ok: false, error: "vault locked" };
    expect(await obstacleFor()).toBeUndefined();
});

it.each([
    ["403 Forbidden", undefined, "event", true],
    ["401 Unauthorized", undefined, "throw", true],
    // The adapters for Bedrock and Codex write no status, so what they report tells it alone.
    ["AccessDeniedException: no access to the model", 403, "event", true],
    ["Your login has ended.", 401, "event", true],
    ["Your login has ended.", 401, "throw", true],
    ["Your login has ended.", 403, "message", true],
    ["401 Unauthorized", undefined, "message", true],
    ["Your login has ended.", 503, "event", false],
    ["Your login has ended.", 503, "throw", false],
    ["Your login has ended.", 503, "message", false],
    ["429 Too Many Requests", undefined, "event", false],
] as const)("tells %j with the reported status %p, by an %s, for a refused key: %p", async (errorMessage, status, end, isKeyRefused) => {
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
            streamSimple: (
                _model: unknown,
                _context: unknown,
                options: { onResponse(response: object): void },
            ) => {
                if (status) options.onResponse({ status, headers: {} });
                if (end === "throw") throw new Error(errorMessage);
                const events = createAssistantMessageEventStream();
                const error = { ...captureResult(""), stopReason: "error" as const, errorMessage };
                if (end === "message") {
                    events.end(error);
                    return events;
                }
                events.push({ type: "error", reason: "error", error });
                return events;
            },
        },
    } as never);
    await expect(
        executor({ ...CAPTURE_WORK, model: "custom-native/m" }, new AbortController().signal),
    ).rejects.toMatchObject({ code: "provider_unavailable", isKeyRefused });
});

it("refuses a virtual model before its router or the physical provider runs", async () => {
    const faux = fauxProvider({
        provider: "physical",
        models: [{ id: "m", contextWindow: 32_000, maxTokens: 16_000 }],
    });
    let physical = 0;
    faux.setResponses([
        () => {
            physical++;
            return fauxAssistantMessage("routed");
        },
    ]);
    const runtime = await runtimeWith(faux.provider);
    await runtime.setRuntimeApiKey("physical", "key");
    let routed = 0;
    runtime.registerVirtualModel({
        provider: "physical",
        id: "auto",
        name: "auto",
        route: () => {
            routed++;
            return { model: faux.getModel(), thinkingLevel: "off" };
        },
    });
    const executor = piMemoryCaptureExecutor({
        modelRegistry: new ModelRegistry(runtime),
    } as unknown as ExtensionContext);
    await expect(
        executor({ ...CAPTURE_WORK, model: "physical/auto" }, new AbortController().signal),
    ).rejects.toMatchObject({ code: "provider_unavailable" });
    expect([routed, physical]).toEqual([0, 0]);
    // The physical model the router names answers a lease that names it.
    expect(
        await executor({ ...CAPTURE_WORK, model: "physical/m" }, new AbortController().signal),
    ).toEqual({ model: "physical/m", text: "routed" });
});

it("reports a request-time credential failure after a passing precheck as provider_unavailable", async () => {
    let streams = 0;
    const answered = () => {
        streams++;
        const events = createAssistantMessageEventStream();
        events.push({
            type: "done",
            reason: "stop",
            message: { ...captureResult(""), provider: "flaky", api: "eidnara-flaky" },
        });
        return events;
    };
    // Armed, the resolver passes the executor's precheck and fails the registry's request-time
    // resolution, as a credential store that locks between the two reads does.
    let armed = false;
    let resolved = 0;
    const flaky = createProvider({
        id: "flaky",
        auth: {
            apiKey: {
                name: "Key",
                // Pi's availability refresh asks `check`, so only the capture's own lookups reach
                // the counted resolver.
                check: async () => ({ source: "test", type: "api_key" as const }),
                resolve: async () => {
                    if (armed && resolved++ > 0) throw new Error("vault locked");
                    return { auth: { apiKey: "key" }, source: "test" };
                },
            },
        },
        models: [{ ...captureModel, provider: "flaky", api: "eidnara-flaky" }],
        api: { stream: answered, streamSimple: answered },
    });
    const executor = piMemoryCaptureExecutor({
        modelRegistry: new ModelRegistry(await runtimeWith(flaky)),
    } as unknown as ExtensionContext);
    expect(
        await executor({ ...CAPTURE_WORK, model: "flaky/m" }, new AbortController().signal),
    ).toEqual({ model: "flaky/m", text: "" });
    expect(streams).toBe(1);
    armed = true;
    await expect(
        executor({ ...CAPTURE_WORK, model: "flaky/m" }, new AbortController().signal),
    ).rejects.toMatchObject({ code: "provider_unavailable" });
    expect([resolved, streams]).toEqual([2, 1]);
});

it("reports a session model whose API lost its adapter as provider_unavailable", async () => {
    // The session keeps its selected model after an extension unregisters the model's API, so the
    // lease resolves to `ctx.model` and the compat stream finds no adapter for it.
    const api = "eidnara-removed-api";
    const model: Model<Api> = { ...captureModel, api };
    let streams = 0;
    const answered: Parameters<typeof registerApiProvider>[0]["streamSimple"] = () => {
        streams++;
        const events = createAssistantMessageEventStream();
        events.push({ type: "done", reason: "stop", message: { ...captureResult(""), api } });
        return events;
    };
    const executor = piMemoryCaptureExecutor({
        model,
        modelRegistry: {
            find: () => undefined,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "key", headers: {} }),
        },
    } as never);
    const work = { ...CAPTURE_WORK, model: "custom-native/m" };
    registerApiProvider({ api, stream: answered, streamSimple: answered }, source);
    expect(await executor(work, new AbortController().signal)).toEqual({
        model: "custom-native/m",
        text: "",
    });
    unregisterApiProviders(source);
    await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
        code: "provider_unavailable",
    });
    expect(streams).toBe(1);
});

it("reports an extension provider whose API has no adapter as provider_unavailable", async () => {
    // Pi 1.8 composes a provider an extension registers by config; a model whose API neither the
    // extension nor an adapter serves fails in the composed stream before any request.
    const api = "eidnara-composed-api";
    const runtime = await runtimeWith();
    const registry = new ModelRegistry(runtime);
    registry.registerProvider("composed", {
        baseUrl: "http://127.0.0.1",
        apiKey: "EIDNARA_TEST_COMPOSED_KEY",
        api,
        models: [
            {
                id: "m",
                name: "m",
                reasoning: false,
                input: ["text"],
                cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
                contextWindow: 32000,
                maxTokens: 16000,
            },
        ],
    });
    await runtime.setRuntimeApiKey("composed", "key");
    let streams = 0;
    const answered: Parameters<typeof registerApiProvider>[0]["streamSimple"] = () => {
        streams++;
        const events = createAssistantMessageEventStream();
        events.push({
            type: "done",
            reason: "stop",
            message: { ...captureResult(""), api, provider: "composed" },
        });
        return events;
    };
    const executor = piMemoryCaptureExecutor({
        modelRegistry: registry,
    } as unknown as ExtensionContext);
    const work = { ...CAPTURE_WORK, model: "composed/m" };
    await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
        code: "provider_unavailable",
    });
    registerApiProvider({ api, stream: answered, streamSimple: answered }, source);
    expect(await executor(work, new AbortController().signal)).toEqual({
        model: "composed/m",
        text: "",
    });
    expect(streams).toBe(1);
});

it("reports a Pi Messages credential that resolves no key as provider_unavailable and fetches nothing", async () => {
    // The credential resolves to headers alone, so the registry admits the request and the Pi
    // Messages adapter refuses it before its fetch.
    let apiKey: string | undefined;
    const adapter = piMessagesApi();
    const entered = spyOn(adapter, "streamSimple");
    const messages = createProvider({
        id: "messages",
        auth: {
            apiKey: {
                name: "Key",
                resolve: async () => ({
                    auth: { apiKey, headers: { "x-test": "1" } },
                    source: "test",
                }),
            },
        },
        models: [{ ...captureModel, provider: "messages", api: "pi-messages" }],
        api: adapter,
    });
    const executor = piMemoryCaptureExecutor({
        modelRegistry: new ModelRegistry(await runtimeWith(messages)),
    } as unknown as ExtensionContext);
    const fetched = spyOn(globalThis, "fetch").mockImplementation(
        async () => new Response("unavailable", { status: 503 }),
    );
    try {
        const work = { ...CAPTURE_WORK, model: "messages/m" };
        await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
            code: "provider_unavailable",
        });
        // The adapter itself refused: it ran with the resolved header and no key.
        expect(entered).toHaveBeenCalledTimes(1);
        expect(entered.mock.calls[0]?.[2]).toMatchObject({
            apiKey: undefined,
            headers: { "x-test": "1" },
        });
        expect(fetched).toHaveBeenCalledTimes(0);
        // With a key the same adapter fetches, so the observer sees a request when one leaves.
        apiKey = "key";
        await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
            code: "provider_unavailable",
        });
        expect(fetched).toHaveBeenCalledTimes(1);
        expect(entered).toHaveBeenCalledTimes(2);
    } finally {
        fetched.mockRestore();
    }
});

it("reports a native provider with no adapter for the model's API as provider_unavailable", async () => {
    let streams = 0;
    const answered = () => {
        streams++;
        const events = createAssistantMessageEventStream();
        events.push({
            type: "done",
            reason: "stop",
            message: { ...captureResult(""), provider: "mapped", api: "eidnara-mapped" },
        });
        return events;
    };
    const mapped = createProvider({
        id: "mapped",
        auth: {
            apiKey: {
                name: "Key",
                resolve: async () => ({ auth: { apiKey: "key" }, source: "test" }),
            },
        },
        models: [
            { ...captureModel, id: "served", provider: "mapped", api: "eidnara-mapped" },
            { ...captureModel, id: "unserved", provider: "mapped", api: "eidnara-unmapped" },
        ],
        api: { "eidnara-mapped": { stream: answered, streamSimple: answered } },
    });
    const executor = piMemoryCaptureExecutor({
        modelRegistry: new ModelRegistry(await runtimeWith(mapped)),
    } as unknown as ExtensionContext);
    await expect(
        executor({ ...CAPTURE_WORK, model: "mapped/unserved" }, new AbortController().signal),
    ).rejects.toMatchObject({ code: "provider_unavailable" });
    expect(streams).toBe(0);
    await expect(
        executor({ ...CAPTURE_WORK, model: "mapped/served" }, new AbortController().signal),
    ).rejects.toMatchObject({ code: "model_failed" });
    // The served model's adapter ran; its answer names `m`, not `served`, so the identity check
    // reports a model failure after the call.
    expect(streams).toBe(1);
});

it("reports a model header that stops resolving after the precheck as provider_unavailable", async () => {
    const variable = "EIDNARA_TEST_CAPTURE_MODEL_HEADER";
    const api = "eidnara-header-api";
    const runtime = await runtimeWith();
    const registry = new ModelRegistry(runtime);
    let streams = 0;
    registry.registerProvider("headered", {
        baseUrl: "http://127.0.0.1",
        apiKey: "EIDNARA_TEST_HEADERED_KEY",
        api,
        streamSimple: () => {
            streams++;
            const events = createAssistantMessageEventStream();
            events.push({
                type: "done",
                reason: "stop",
                message: { ...captureResult(""), provider: "headered", api },
            });
            return events;
        },
        models: [
            {
                id: "m",
                name: "m",
                reasoning: false,
                input: ["text"],
                cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
                contextWindow: 32000,
                maxTokens: 16000,
                headers: { "x-team": `$${variable}` },
            },
        ],
    });
    await runtime.setRuntimeApiKey("headered", "key");
    // The variable disappears after the precheck resolves, as a rotated environment does.
    let unsetAfterPrecheck = false;
    const precheck = registry.getApiKeyAndHeaders.bind(registry);
    registry.getApiKeyAndHeaders = async (model) => {
        const auth = await precheck(model);
        if (unsetAfterPrecheck) delete process.env[variable];
        return auth;
    };
    const executor = piMemoryCaptureExecutor({
        modelRegistry: registry,
    } as unknown as ExtensionContext);
    const work = { ...CAPTURE_WORK, model: "headered/m" };
    const original = process.env[variable];
    process.env[variable] = "team";
    try {
        expect(await executor(work, new AbortController().signal)).toEqual({
            model: "headered/m",
            text: "",
        });
        expect(streams).toBe(1);
        unsetAfterPrecheck = true;
        await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
            code: "provider_unavailable",
        });
        expect(streams).toBe(1);
    } finally {
        if (original === undefined) delete process.env[variable];
        else process.env[variable] = original;
    }
});

it("reports cancelled ahead of a setup diagnostic when the caller aborts mid-stream", async () => {
    const caller = new AbortController();
    let abortMidStream = true;
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = () => {
        if (abortMidStream) caller.abort();
        const events = createAssistantMessageEventStream();
        const error = { ...captureResult(""), stopReason: "error" as const };
        events.push({
            type: "error",
            reason: "error",
            error: { ...error, errorMessage: "Unknown provider: custom-native" },
        });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "key", headers: {} }),
        },
    } as never);
    const work = { ...CAPTURE_WORK, model: "custom-native/m" };
    await expect(executor(work, caller.signal)).rejects.toMatchObject({ code: "cancelled" });
    // The same diagnostic on a live signal is a setup failure.
    abortMidStream = false;
    await expect(executor(work, new AbortController().signal)).rejects.toMatchObject({
        code: "provider_unavailable",
    });
});

it("refuses a lease whose model neither the session nor the registry holds before any auth", async () => {
    const asked: string[] = [];
    let auths = 0;
    const executor = piMemoryCaptureExecutor({
        model: { ...captureModel, id: "selected" },
        modelRegistry: {
            find: (provider: string, id: string) => {
                asked.push(`${provider}/${id}`);
                return undefined;
            },
            getApiKeyAndHeaders: async () => {
                auths++;
                return { ok: true, apiKey: "key", headers: {} };
            },
        },
    } as never);
    await expect(
        executor({ ...CAPTURE_WORK, model: "openai/missing" }, new AbortController().signal),
    ).rejects.toMatchObject({ code: "provider_unavailable" });
    expect([asked, auths]).toEqual([["openai-codex/missing", "openai/missing"], 0]);
});

/**
 * OpenAI as Pi has it, under `openai-codex` and `openai`, each with an account of its own. `configured` names the
 * providers with a credential. `listed` names those that list the model, `virtual` those whose entry is a virtual model,
 * and `named` changes the entry of one. Pi cannot tell the credential of an `untold` provider and cannot refresh that of
 * a `denied` one. `failure` is what a request on a credential ends with.
 */
function twoOpenAis(
    configured: string[],
    {
        listed = ["openai-codex", "openai"],
        virtual = [],
        named = {},
        untold = [],
        denied = [],
        failure,
    }: {
        listed?: string[];
        virtual?: string[];
        named?: Record<string, Partial<Model<Api>>>;
        untold?: string[];
        denied?: string[];
        failure?: string;
    } = {},
) {
    const authorized: string[] = [];
    const streamed: string[] = [];
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: (provider: string, id: string) =>
                listed.includes(provider)
                    ? {
                          ...captureModel,
                          provider,
                          id,
                          ...(virtual.includes(provider) ? { api: "pi-virtual" } : {}),
                          ...named[provider],
                      }
                    : undefined,
            getProviderAuth: async (provider: string) => {
                if (untold.includes(provider)) throw new Error("the store cannot be read");
                return configured.includes(provider) ? { auth: {} } : undefined;
            },
            // Pi answers `ok` for a provider without a credential as well, and its request then fails.
            getApiKeyAndHeaders: async (model: Model<Api>) => {
                authorized.push(model.provider);
                return denied.includes(model.provider)
                    ? { ok: false, error: `OAuth refresh failed for ${model.provider}` }
                    : { ok: true, headers: {} };
            },
            streamSimple: (model: Model<Api>) => {
                streamed.push(`${model.provider}/${model.id}`);
                const events = createAssistantMessageEventStream();
                const { provider, id } = model;
                const message = { ...captureResult("ok"), provider, model: id };
                const errorMessage = configured.includes(model.provider)
                    ? failure
                    : `Provider is not configured: ${model.provider}`;
                if (errorMessage === undefined) {
                    const delta = "ok";
                    events.push({ type: "text_delta", contentIndex: 0, delta, partial: message });
                    events.push({ type: "done", reason: "stop", message });
                } else {
                    const error = { ...message, stopReason: "error" as const, errorMessage };
                    events.push({ type: "error", reason: "error", error });
                }
                return events;
            },
        },
    } as never);
    const capture = (lease = "openai/m") =>
        executor({ ...CAPTURE_WORK, model: lease }, new AbortController().signal);
    return { capture, authorized, streamed };
}

const BOTH = ["openai-codex", "openai"];
const UNAVAILABLE = { code: "provider_unavailable" };

it("runs an openai lease on Pi's `openai` where `openai-codex` has no credential", async () => {
    const { capture, streamed } = twoOpenAis(["openai"]);
    expect(await capture()).toEqual({ model: "openai/m", text: "ok" });
    expect(streamed).toEqual(["openai/m"]);
});

it("runs an openai lease on `openai-codex` where that has a credential, also beside one of `openai`", async () => {
    for (const configured of [["openai-codex"], BOTH]) {
        const { capture, streamed } = twoOpenAis(configured);
        expect(await capture()).toEqual({ model: "openai/m", text: "ok" });
        expect(streamed).toEqual(["openai-codex/m"]);
    }
});

it("does not turn to `openai` when a request on the ChatGPT login is refused", async () => {
    for (const failure of ["401 Unauthorized", "429 Too Many Requests"]) {
        const { capture, streamed } = twoOpenAis(BOTH, { failure });
        await expect(capture()).rejects.toMatchObject(UNAVAILABLE);
        expect(streamed).toEqual(["openai-codex/m"]);
    }
});

it("does not turn to `openai` when the ChatGPT login fails ahead of the request", async () => {
    const refreshed = twoOpenAis(BOTH, { denied: ["openai-codex"] });
    await expect(refreshed.capture()).rejects.toMatchObject(UNAVAILABLE);
    expect([refreshed.authorized, refreshed.streamed]).toEqual([["openai-codex"], []]);

    const unread = twoOpenAis(BOTH, { untold: ["openai-codex"] });
    await expect(unread.capture()).rejects.toMatchObject(UNAVAILABLE);
    expect([unread.authorized, unread.streamed]).toEqual([[], []]);
});

it("runs an openai lease on the provider that lists the model, and fails as before with no credential", async () => {
    const other = twoOpenAis(BOTH, { listed: ["openai"] });
    expect(await other.capture()).toEqual({ model: "openai/m", text: "ok" });
    expect(other.streamed).toEqual(["openai/m"]);

    const none = twoOpenAis([]);
    await expect(none.capture()).rejects.toMatchObject(UNAVAILABLE);
    expect(none.streamed).toEqual(["openai-codex/m"]);
});

it("refuses the lease that goes to a virtual model of `openai-codex`, and passes over an unused one", async () => {
    const chosen = twoOpenAis(BOTH, { virtual: ["openai-codex"] });
    await expect(chosen.capture()).rejects.toMatchObject(UNAVAILABLE);
    expect([chosen.authorized, chosen.streamed]).toEqual([[], []]);

    for (const [configured, virtual, runs] of [
        [["openai"], ["openai-codex"], "openai/m"],
        [BOTH, ["openai"], "openai-codex/m"],
    ] as const) {
        const { capture, streamed } = twoOpenAis([...configured], { virtual: [...virtual] });
        expect(await capture()).toEqual({ model: "openai/m", text: "ok" });
        expect(streamed).toEqual([runs]);
    }
});

it("takes no registry entry that names another provider or model than the one looked up", async () => {
    const all = ["openai-codex", "openai", "anthropic", "custom-native"];
    for (const entry of [{ provider: "custom-native" }, { id: "other" }]) {
        const alone = twoOpenAis(all, { listed: ["anthropic"], named: { anthropic: entry } });
        await expect(alone.capture("anthropic/m")).rejects.toMatchObject(UNAVAILABLE);
        expect([alone.authorized, alone.streamed]).toEqual([[], []]);

        const beside = twoOpenAis(all, { named: { "openai-codex": entry } });
        expect(await beside.capture()).toEqual({ model: "openai/m", text: "ok" });
        expect(beside.streamed).toEqual(["openai/m"]);
    }
});

it("ends a capture as cancelled while Pi still looks for the credential", async () => {
    let asked = 0;
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: (provider: string, id: string) => ({ ...captureModel, provider, id }),
            getProviderAuth: () => {
                asked += 1;
                return new Promise(() => {});
            },
        },
    } as never);
    const caller = new AbortController();
    const running = executor({ ...CAPTURE_WORK, model: "openai/m" }, caller.signal);
    caller.abort();
    await expect(running).rejects.toMatchObject({ code: "cancelled" });
    expect(asked).toBe(1);
});

it("asks for no credential once the capture has ended behind the choice of the model", async () => {
    let authorized = 0;
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => captureModel,
            getApiKeyAndHeaders: async () => {
                authorized += 1;
                return { ok: true, apiKey: "key", headers: {} };
            },
        },
    } as never);
    const caller = new AbortController();
    // One provider lists the model, so the choice waits for nothing and the call returns behind it.
    const running = executor({ ...CAPTURE_WORK, model: "custom-native/m" }, caller.signal);
    caller.abort();
    await expect(running).rejects.toMatchObject({ code: "cancelled" });
    expect(authorized).toBe(0);
});

it("asks Pi for the credential as it is, after a login and a logout in another Pi", async () => {
    const credentials = new InMemoryCredentialStore();
    const runtime = await ModelRuntime.create({
        credentials,
        modelsPath: null,
        refreshOnCreate: false,
    });
    const registry = new ModelRegistry(runtime);
    const codex = runtime
        .getModels()
        .find(({ provider, id }) => provider === "openai-codex" && registry.find("openai", id));
    if (!codex) throw new Error("Pi lists no model under both of its OpenAI providers");
    const streamed: string[] = [];
    const streams = spyOn(registry, "streamSimple").mockImplementation(({ provider, id }) => {
        streamed.push(provider);
        const events = createAssistantMessageEventStream();
        const message = { ...captureResult("ok"), provider, model: id };
        events.push({ type: "done", reason: "stop", message });
        return events;
    });
    const executor = piMemoryCaptureExecutor({
        modelRegistry: registry,
    } as unknown as ExtensionContext);
    const capture = () =>
        executor({ ...CAPTURE_WORK, model: `openai/${codex.id}` }, new AbortController().signal);
    try {
        await credentials.modify("openai", async () => ({ type: "api_key", key: "key" }));
        await runtime.getAvailable();
        await capture();
        // The other Pi writes the store that both read. What this one saw at its last look stays as it was.
        await credentials.modify("openai-codex", async () => ({
            type: "oauth",
            access: "access",
            refresh: "refresh",
            expires: Date.now() + 86_400_000,
        }));
        expect(registry.hasConfiguredAuth(codex)).toBe(false);
        await capture();
        await credentials.delete("openai-codex");
        await capture();
        expect(streamed).toEqual(["openai", "openai-codex", "openai"]);
    } finally {
        streams.mockRestore();
    }
});
