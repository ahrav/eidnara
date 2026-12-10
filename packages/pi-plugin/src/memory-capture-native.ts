import { type Context, type SimpleStreamOptions, streamSimple } from "@earendil-works/pi-ai/compat";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
    NativeCaptureError,
    type NativeCaptureExecutor,
} from "@eidnara/opencode/shared/memory-capture";
import { resolveModelRefForHost } from "./subagent-runner";

/** Provider auth and transport failures say nothing about the model's output, so they must not
 * spend the daemon's model-failure allowance. Pi surfaces them only as `errorMessage` text at
 * this pin; the classes match Pi's own retry matcher plus credential rejections, including Pi's
 * request-setup diagnostics that open "Provider is not configured:", "Unknown provider:", or "No API key". */
const PROVIDER_UNAVAILABLE =
    /\b(?:401|403|429|5\d\d)\b|unauthori[sz]ed|forbidden|invalid.?api.?key|^(?:provider is not configured|unknown provider): |^no api key (?:found )?for |authentication|rate.?limit|too many requests|overloaded|service.?unavailable|server.?error|network|connection|fetch failed|socket|timed? ?out|timeout|terminated/i;

function failureCode(message: string | undefined, signal: AbortSignal): NativeCaptureError["code"] {
    if (signal.aborted) return "cancelled";
    return PROVIDER_UNAVAILABLE.test(message ?? "") ? "provider_unavailable" : "model_failed";
}

type Payload = Record<string, unknown>;

const isRecord = (value: unknown): value is Payload =>
    typeof value === "object" && value !== null && !Array.isArray(value);

/**
 * A capture call sends one user message and ends, so the only later request that can read its
 * cache entry is the daemon's retry of a failed capture that sends the same prompt again. A
 * marker on it pays the provider's cache-write premium on every call for an entry only such a
 * retry reads. This removes cache markers from user messages in the two spellings Pi's
 * providers emit, a Bedrock Converse `cachePoint` member and an Anthropic `cache_control`
 * member. A block's other members stay, and a block that held only a `cachePoint` is dropped.
 * The system prompt keeps its marker, whether the provider carries it beside `messages` or as
 * a `system` or `developer` message inside it, since the next capture call sends that prompt
 * again. The bundled model-execution hook
 * (`crates/host-runtime/assets/pi-model_execution-extension.mjs`) applies the same rule to
 * daemon-run calls.
 */
export function withoutConversationCacheMarkers(payload: unknown): unknown {
    if (!isRecord(payload) || !Array.isArray(payload.messages)) return payload;
    const messages = payload.messages.map((message: unknown) => {
        if (!isRecord(message) || message.role !== "user" || !Array.isArray(message.content)) {
            return message;
        }
        const content = message.content.flatMap((block: unknown) => {
            if (
                !isRecord(block) ||
                !(Object.hasOwn(block, "cachePoint") || Object.hasOwn(block, "cache_control"))
            ) {
                return [block];
            }
            const { cachePoint: _point, cache_control: _marker, ...rest } = block;
            const onlyMarker = Object.hasOwn(block, "cachePoint") && Object.keys(rest).length === 0;
            return onlyMarker ? [] : [rest];
        });
        return { ...message, content };
    });
    return { ...payload, messages };
}

/** Resolve auth inside the active harness, including its OAuth refresh and
 * registered custom providers. Neither credentials nor reasoning leave it. */
export function piMemoryCaptureExecutor(ctx: ExtensionContext): NativeCaptureExecutor {
    return async (work, signal) => {
        // The daemon's configured chain names canonical refs (`openai/...`); this host registers
        // the same provider under its own name (`openai-codex`). The lease keeps the daemon's ref.
        const native = resolveModelRefForHost(work.model);
        const separator = native.indexOf("/");
        const provider = native.slice(0, separator);
        const id = native.slice(separator + 1);
        const model =
            ctx.model?.provider === provider && ctx.model.id === id
                ? ctx.model
                : ctx.modelRegistry.find(provider, id);
        // A virtual model routes each request to a physical model the lease does not name, and
        // the answer would name that model; capture refuses it before any request leaves.
        if (!model || model.api === "pi-virtual")
            throw new NativeCaptureError("provider_unavailable");
        const controller = new AbortController();
        const abort = () => controller.abort();
        signal.addEventListener("abort", abort, { once: true });
        if (signal.aborted) abort();
        try {
            const auth = await ctx.modelRegistry.getApiKeyAndHeaders(model);
            if (!auth.ok) throw new NativeCaptureError("provider_unavailable");
            if (controller.signal.aborted) throw new NativeCaptureError("cancelled");
            const context: Context = {
                systemPrompt: work.system,
                messages: [{ role: "user", content: work.prompt, timestamp: Date.now() }],
                tools: [],
            };
            const options: SimpleStreamOptions = {
                signal: controller.signal,
                maxTokens: Math.max(
                    1,
                    Math.min(
                        work.maxOutputTokens,
                        model.maxTokens,
                        Math.floor(model.contextWindow / 4),
                    ),
                ),
                timeoutMs: work.maxDurationMs,
                maxRetries: 0,
                onPayload: withoutConversationCacheMarkers,
            };
            // A registry that streams resolves the provider, its credential, and the endpoint
            // that credential names at request time, which reaches providers an extension
            // registered. A registry without `streamSimple` streams through pi-ai with the
            // resolved credential applied to a request-local copy of the model.
            const stream =
                typeof ctx.modelRegistry.streamSimple === "function"
                    ? ctx.modelRegistry.streamSimple(model, context, options)
                    : streamSimple(
                          auth.baseUrl ? { ...model, baseUrl: auth.baseUrl } : model,
                          context,
                          {
                              ...options,
                              apiKey: auth.apiKey,
                              headers: auth.headers,
                              env: auth.env,
                          },
                      );
            let text = "";
            let bytes = 0;
            for await (const event of stream) {
                if (event.type === "text_delta") {
                    bytes += Buffer.byteLength(event.delta);
                    if (bytes > work.maxOutputBytes) {
                        controller.abort();
                        throw new NativeCaptureError("output_limit");
                    }
                    text += event.delta;
                }
                if (event.type === "error")
                    throw new NativeCaptureError(failureCode(event.error.errorMessage, signal));
                if (event.type === "done" && event.reason !== "stop")
                    throw new NativeCaptureError(
                        event.reason === "length" ? "output_limit" : "model_failed",
                    );
            }
            if (controller.signal.aborted) throw new NativeCaptureError("cancelled");
            const result = await stream.result();
            if (result.provider !== provider || result.model !== id || result.stopReason !== "stop")
                throw new NativeCaptureError("model_failed");
            return { model: work.model, text };
        } catch (error) {
            controller.abort();
            throw error instanceof NativeCaptureError
                ? error
                : new NativeCaptureError(
                      failureCode(error instanceof Error ? error.message : undefined, signal),
                  );
        } finally {
            signal.removeEventListener("abort", abort);
        }
    };
}
