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
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            // Pi registers the OAuth provider as `openai-codex`; the daemon's configured chain
            // names the canonical `openai/...` ref.
            find: (provider: string, id: string) =>
                provider === "openai-codex" && id === model.id ? model : undefined,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
        },
    } as never);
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
    });
    expect(looked).toEqual(["google-antigravity/gemini-2.5-flash", "google/gemini-2.5-flash"]);
    expect(streamed).toEqual(["google-antigravity/gemini-2.5-flash"]);
});

it("reports provider auth and transport failures as provider_unavailable, not model_failed", async () => {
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
    const failed = (errorMessage: string): AssistantMessage => ({
        role: "assistant",
        content: [],
        api: source,
        provider: model.provider,
        model: model.id,
        stopReason: "error",
        errorMessage,
        timestamp: 0,
        usage: {
            input: 0,
            output: 0,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 0,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
    });
    let errorMessage = "";
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = () => {
        const events = createAssistantMessageEventStream();
        events.push({ type: "error", reason: "error", error: failed(errorMessage) });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => model,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
        },
    } as never);
    const codeFor = async (message: string): Promise<string> => {
        errorMessage = message;
        try {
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
        } catch (error) {
            return (error as { code: string }).code;
        }
        return "resolved";
    };
    expect(await codeFor("401 Unauthorized: invalid API key")).toBe("provider_unavailable");
    expect(await codeFor("429 Too Many Requests")).toBe("provider_unavailable");
    expect(await codeFor("fetch failed: ECONNREFUSED")).toBe("provider_unavailable");
    // Pi's request-setup diagnostics for this capture's provider and API, a wrapped cause included.
    for (const setup of [
        "Provider is not configured: custom-native",
        "Unknown provider: custom-native",
        "No API key for provider: custom-native",
        'No API key provided for provider "custom-native"',
        'No API key found for "custom-native"',
        "No API key found for custom-native.",
        `Provider custom-native has no API implementation for "${source}"`,
        "Virtual model custom-native/m must be routed before streaming",
        "API key auth check failed for provider custom-native: denied",
        "API key auth failed for provider custom-native: vault locked",
        "Credential store read failed for custom-native",
        "Credential store modify failed for custom-native: busy",
        "OAuth refresh failed for custom-native: invalid_grant",
        "OAuth auth derivation failed for custom-native",
        `No API provider registered for api: ${source}`,
        'Failed to resolve model "custom-native/m" header "x-team" from environment variable: TEAM',
        'Failed to resolve provider "custom-native" header "x-team" from shell command: team-token',
        'Failed to resolve model "custom-native/m" header "x-team" from shell command: first\nsecond',
        'Failed to resolve API key for provider "custom-native"',
    ]) {
        expect(await codeFor(setup)).toBe("provider_unavailable");
    }
    // A provider's own rejection that quotes these words, names another target, or carries the
    // diagnostic after other text is a model failure.
    for (const rejection of [
        "invalid_request_error: this model is not configured for json output",
        "invalid_request_error: unsupported parameter",
        "Unknown provider: other-provider",
        "Provider is not configured: other-provider",
        "Unknown provider: custom-native-2",
        "Unknown provider: custom-native: unsupported parameter",
        "No API key found for custom-native.\nUnsupported parameter",
        `No API provider registered for api: ${source}: unsupported parameter`,
        "No API provider registered for api: other-api",
        "upstream: Provider is not configured: custom-native",
        "upstream: Unknown provider: custom-native",
        "upstream says no API key for provider: custom-native",
        // Pi 1.9 raises this one only from its Google Interactions adapter.
        "No credentials for provider: custom-native",
        "Virtual model custom-native/other must be routed before streaming",
        'Provider custom-native has no API implementation for "other-api"',
        "Credential store read failed for other-provider",
        "Credential store read failed for custom-native-2",
        "Credential store read failed for custom-nativeX",
        "upstream: Credential store read failed for custom-native",
        'Failed to resolve model "custom-native/other" header "x-team"',
        'Failed to resolve model "custom-native/m" header "x-team"; see the docs',
    ]) {
        expect(await codeFor(rejection)).toBe("model_failed");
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
    await expect(call).rejects.toMatchObject({ code: "provider_unavailable" });
    expect(streams).toBe(0);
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
    expect([asked, auths]).toEqual([["openai-codex/missing"], 0]);
});

it("matches setup diagnostics against the host provider a canonical lease resolves to", async () => {
    // The lease names `openai/m`; Pi registers the model under `openai-codex`.
    const model: Model<Api> = { ...captureModel, provider: "openai-codex" };
    let failure: { thrown: boolean; message: string } = { thrown: false, message: "" };
    const stream: Parameters<typeof registerApiProvider>[0]["streamSimple"] = () => {
        if (failure.thrown) throw new Error(failure.message);
        const events = createAssistantMessageEventStream();
        const error = {
            ...captureResult(""),
            provider: model.provider,
            stopReason: "error" as const,
        };
        events.push({
            type: "error",
            reason: "error",
            error: { ...error, errorMessage: failure.message },
        });
        return events;
    };
    registerApiProvider({ api: source, stream, streamSimple: stream }, source);
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: (provider: string, id: string) =>
                provider === "openai-codex" && id === "m" ? model : undefined,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "key", headers: {} }),
        },
    } as never);
    const codeFor = async (thrown: boolean, message: string) => {
        failure = { thrown, message };
        try {
            await executor({ ...CAPTURE_WORK, model: "openai/m" }, new AbortController().signal);
        } catch (error) {
            return (error as { code: string }).code;
        }
        return "resolved";
    };
    for (const thrown of [false, true]) {
        expect(await codeFor(thrown, "Unknown provider: openai-codex")).toBe(
            "provider_unavailable",
        );
        expect(await codeFor(thrown, "Unknown provider: openai")).toBe("model_failed");
    }
});

it("reports Pi 1.9's Google Interactions keyless diagnostic only for that API", async () => {
    const interactions: Model<Api> = { ...captureModel, api: "google-interactions" };
    const reached: string[] = [];
    const stream = (model: Model<Api>) => {
        reached.push(model.api);
        const events = createAssistantMessageEventStream();
        const error = { ...captureResult(""), api: model.api, stopReason: "error" as const };
        events.push({
            type: "error",
            reason: "error",
            error: { ...error, errorMessage: "No credentials for provider: custom-native" },
        });
        return events;
    };
    const codeFor = async (model: Model<Api>) => {
        const executor = piMemoryCaptureExecutor({
            modelRegistry: {
                find: () => model,
                getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "key", headers: {} }),
                streamSimple: stream,
            },
        } as never);
        try {
            await executor(
                { ...CAPTURE_WORK, model: "custom-native/m" },
                new AbortController().signal,
            );
        } catch (error) {
            return (error as { code: string }).code;
        }
        return "resolved";
    };
    expect(await codeFor(interactions)).toBe("provider_unavailable");
    expect(await codeFor(captureModel)).toBe("model_failed");
    expect(reached).toEqual(["google-interactions", captureModel.api]);
});
