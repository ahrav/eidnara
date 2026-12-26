import { isContextOverflow } from "@earendil-works/pi-ai";
import {
    type Api,
    type AssistantMessage,
    type Context,
    type Model,
    type SimpleStreamOptions,
    streamSimple,
} from "@earendil-works/pi-ai/compat";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
    detectOverflow,
    MAX_SCAN_CHARS,
} from "@eidnara/opencode/features/context/overflow-detection";
import { isThrottle } from "@eidnara/opencode/hooks/context/refusals";
import { resolveModelRefForPi } from "@eidnara/opencode/shared/harness-provider-map";
import {
    NativeCaptureError,
    type NativeCaptureExecutor,
} from "@eidnara/opencode/shared/memory-capture";
import { withTimeout } from "@eidnara/opencode/shared/with-timeout";

/**
 * The `rawStopReason`s of a stream's `error` event that are no failure of the model's, as the adapters of
 * pi-ai 1.10.0 keep them. The whole reason decides, or its head where a dot follows: OpenRouter's own reason
 * stands behind the dot. A reason of neither list counts as the model's. The user's Pi brings its own pi-ai,
 * so a new version of it can keep words that have to be read again.
 *
 * These name a network or server error, DeepSeek's `insufficient_system_resource` among them.
 */
const FAULT_STOP =
    /^(?:error|(?:network|connection|timeout|server|internal|internal_server|overloaded|rate_limit|upstream|provider|api|engine)_error|upstream_timeout|failed|insufficient_system_resource)(?:\.|$)/i;
/**
 * These are the reasons of a whole or cut answer, whose stream broke behind it, of one that the provider
 * cancelled or left unfinished, and of one it calls incomplete for no reason or for its length.
 */
const ANSWER_STOP =
    /^(?:end|end_turn|pause_turn|stop|stop_sequence|completed|cancelled|in_progress|queued|length|model_length|max_tokens|model_context_window_exceeded|continuation|incomplete$|incomplete\.max_output_tokens)(?:\.|$)/i;

/**
 * A code of the endpoint's or the account's fault, as pi-ai's texts hold it: ahead of the provider's message,
 * or in the body of the answer. `rate_limit_exceeded` in a body also names a request larger than a quota.
 */
const ENDPOINT_CODE =
    /^(?:Error Code )?(?:server_error|rate_limit_exceeded|insufficient_quota): |"(?:insufficient_quota|usage_not_included|rate_limit_error)"/;

/**
 * Whether an `error` event is the model's failure: the provider stopped a completed answer, or the prompt was
 * over the model's window, for which the daemon then sends a smaller extraction. A text that names the window
 * tells it, whatever code or throttle's words stand beside it. pi-ai's own test knows more providers' texts,
 * and takes some throttles that count tokens for one. So it is asked only of a text that has no such code or
 * words and that `isThrottle` reads whole. Both of the package's tests read the head of a text alone.
 */
function isModelFailure(message: AssistantMessage): boolean {
    const reason = message.rawStopReason;
    if (
        typeof reason === "string" &&
        reason &&
        !FAULT_STOP.test(reason) &&
        !ANSWER_STOP.test(reason)
    )
        return true;
    const text = message.errorMessage ?? "";
    // A failed response whose code alone tells that the model cannot take the prompt. The Codex adapter keeps
    // neither the reason nor the code, and a stream's `error` event has no reason, so there it is not told.
    if (reason === "failed" && text.startsWith("invalid_prompt: ")) return true;
    return (
        detectOverflow(text).isOverflow ||
        (text.length <= MAX_SCAN_CHARS &&
            !ENDPOINT_CODE.test(text) &&
            !isThrottle(text) &&
            isContextOverflow(message))
    );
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

/** Whether Pi has a credential for `provider` now. A login that cannot be read or refreshed is one, so it ends the capture. */
async function hasCredential(
    ctx: ExtensionContext,
    provider: string,
    signal: AbortSignal,
): Promise<boolean> {
    const left = Promise.withResolvers<never>();
    const leave = () => left.reject(signal.reason);
    signal.addEventListener("abort", leave, { once: true });
    try {
        signal.throwIfAborted();
        const auth = ctx.modelRegistry.getProviderAuth(provider);
        return (await Promise.race([auth, left.promise])) !== undefined;
    } catch {
        throw new NativeCaptureError(signal.aborted ? "cancelled" : "provider_unavailable");
    } finally {
        signal.removeEventListener("abort", leave);
    }
}

/**
 * The model of this Pi that a lease goes to. The daemon's configured chain names canonical refs, and Pi lists OpenAI's
 * models under two providers, `openai-codex` and `openai`, which can be two accounts. An `openai/...` lease goes to the
 * first of the two, in this order, that lists the model and has a credential at that moment, and to the first that
 * lists it where neither has one. A request that is refused does not move to the other.
 */
async function leasedModel(
    ctx: ExtensionContext,
    lease: string,
    signal: AbortSignal,
): Promise<Model<Api> | undefined> {
    const listed = [...new Set([resolveModelRefForPi(lease), lease])].flatMap((ref) => {
        const separator = ref.indexOf("/");
        const provider = ref.slice(0, separator);
        const id = ref.slice(separator + 1);
        const model =
            ctx.model?.provider === provider && ctx.model.id === id
                ? ctx.model
                : ctx.modelRegistry.find(provider, id);
        // A provider that an extension registers can list a model under another provider's name.
        return model?.provider === provider && model.id === id ? [model] : [];
    });
    if (listed.length > 1)
        for (const model of listed)
            if (await hasCredential(ctx, model.provider, signal)) return model;
    return listed[0];
}

/**
 * Resolve auth inside the active harness, including its OAuth refresh and
 * registered custom providers. Neither credentials nor reasoning leave it. The
 * answer names the lease's model as the daemon wrote it.
 *
 * The daemon counts an extraction's `model_failed` against the turn the user typed, so a failed call is the
 * model's only where its answer was seen to its end, or its prompt was refused as one that the model cannot
 * take: a `done` event with a reason that is neither whole nor cut, an `error` event that `isModelFailure`
 * takes, or a result that names another provider or model. An answer cut at an output limit is
 * `output_limit`, and one that the caller ended is `cancelled`. Every other failure is
 * `provider_unavailable`: a status, a stream that breaks, stalls or is no event stream, a thrown error, and
 * the time limit, which this executor holds from the stream's start. The pump bounds the waits ahead of it.
 */
export function piMemoryCaptureExecutor(ctx: ExtensionContext): NativeCaptureExecutor {
    return async (work, signal) => {
        const controller = new AbortController();
        const abort = () => controller.abort();
        signal.addEventListener("abort", abort, { once: true });
        if (signal.aborted) abort();
        try {
            const model = await leasedModel(ctx, work.model, signal);
            // A capture that has ended by now asks for no credential, which Pi could refresh for it.
            if (signal.aborted) throw new NativeCaptureError("cancelled");
            // A virtual model routes each request to a physical model that the lease does not name.
            if (!model || isVirtualModel(model))
                throw new NativeCaptureError("provider_unavailable");
            const auth = await ctx.modelRegistry.getApiKeyAndHeaders(model);
            if (!auth.ok) throw new NativeCaptureError("provider_unavailable");
            if (controller.signal.aborted) throw new NativeCaptureError("cancelled");
            const context: Context = {
                systemPrompt: work.system,
                messages: [{ role: "user", content: work.prompt, timestamp: Date.now() }],
                tools: [],
            };
            let status: number | undefined;
            const options: SimpleStreamOptions = {
                signal: controller.signal,
                onResponse: (response) => {
                    status = response.status;
                },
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
            const read = async () => {
                let text = "";
                let bytes = 0;
                for await (const event of stream) {
                    if (event.type === "text_delta") {
                        bytes += Buffer.byteLength(event.delta);
                        if (bytes > work.maxOutputBytes)
                            throw new NativeCaptureError("output_limit");
                        text += event.delta;
                    }
                    // A 429 is a throttle, whatever its text says of tokens.
                    if (event.type === "error")
                        throw new NativeCaptureError(
                            status !== 429 && isModelFailure(event.error)
                                ? "model_failed"
                                : "provider_unavailable",
                        );
                    // The Pi Messages adapter passes its peer's record on as it is, also one with no reason.
                    if (
                        event.type === "done" &&
                        (typeof event.reason !== "string" || !event.reason)
                    )
                        throw new NativeCaptureError("provider_unavailable");
                    if (event.type === "done" && event.reason !== "stop")
                        throw new NativeCaptureError(
                            event.reason === "length" ? "output_limit" : "model_failed",
                        );
                }
                if (controller.signal.aborted) throw new NativeCaptureError("cancelled");
                const result = await stream.result();
                if (result.provider !== model.provider || result.model !== model.id)
                    throw new NativeCaptureError("model_failed");
                // A stream can end with a message alone, and no `done` or `error` event.
                if (result.stopReason !== "stop")
                    throw new NativeCaptureError("provider_unavailable");
                return { model: work.model, text };
            };
            return await withTimeout(read(), work.maxDurationMs, "native capture timed out");
        } catch (error) {
            controller.abort();
            // A caller's abort outranks what the interrupted stream reported.
            if (signal.aborted) throw new NativeCaptureError("cancelled");
            throw error instanceof NativeCaptureError
                ? error
                : new NativeCaptureError("provider_unavailable");
        } finally {
            signal.removeEventListener("abort", abort);
        }
    };
}

/** Whether `model` is a Pi virtual model, one that routes each request to a physical model. */
export function isVirtualModel(model: { api: string }): boolean {
    return model.api === "pi-virtual";
}
