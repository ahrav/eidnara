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
    countsTokens,
    MAX_SCAN_CHARS,
    namesWindow,
} from "@eidnara/opencode/features/context/overflow-detection";
import { resolveModelRefForPi } from "@eidnara/opencode/shared/harness-provider-map";
import {
    NativeCaptureError,
    type NativeCaptureExecutor,
    type NativeCaptureWork,
} from "@eidnara/opencode/shared/memory-capture";
import { isTokenCount } from "@eidnara/opencode/shared/model-usage";
import { withTimeout } from "@eidnara/opencode/shared/with-timeout";

/**
 * The `rawStopReason`s of a stream's `error` event that are no failure of the model's, as the adapters of
 * pi-ai 1.10.0 keep them. The whole reason decides, or its head where a dot follows, behind which OpenRouter's own
 * reason stands. Of `incomplete` the provider's own detail behind the dot decides. A reason of neither list is the
 * model's. The user's Pi brings its own pi-ai, so a new version of it can keep words that have to be read again.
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

/** Whether a peer's record gives a reason. */
const isReason = (reason: unknown): reason is string =>
    typeof reason === "string" && /\S/.test(reason);

/**
 * The status of a refusal, or `NaN`. The SDKs and pi-ai write it ahead of the refusal's text, which tells it where the
 * adapter `reported` none or that of a stream that relays its peer's error. A count such as 429,512 is no status.
 */
function refusalStatus(text: string, reported: number | undefined): number {
    const written = /^(?:[\w -]+ API error \()?(\d{3})\b(?![,.]\d)/.exec(text)?.[1];
    return reported && reported >= 400 ? reported : Number(written);
}

/**
 * Whether pi-ai's `error` event is the model's failure: the provider stopped a completed answer, or the prompt was
 * over the model's window or the size of a request. `model_failed` is the word by which the daemon can make a later
 * extraction smaller. `reported` is the last status that the adapter gave.
 *
 * A stop reason of neither list decides first, then a 413 or a 429, then the text. A text that names the window tells
 * it, whatever code or throttle's words stand beside it. pi-ai's own test knows more providers' texts. It also takes
 * words that count tokens, by which a throttle and a used-up quota are told as well, so those count with a 400 alone.
 */
function isModelFailure(message: AssistantMessage, reported: number | undefined): boolean {
    const reason = message.rawStopReason;
    if (isReason(reason) && !FAULT_STOP.test(reason) && !ANSWER_STOP.test(reason)) return true;
    // The Pi Messages adapter passes its peer's text on as it is.
    const text = typeof message.errorMessage === "string" ? message.errorMessage : "";
    const status = refusalStatus(text, reported);
    if (status === 413 || status === 429) return status === 413;
    return (
        namesWindow(text) ||
        ((status === 400 || !countsTokens(text)) &&
            isContextOverflow({ ...message, errorMessage: text.slice(0, MAX_SCAN_CHARS) }))
    );
}

/**
 * Whether `message` is one of Pi's own diagnostics, at 1.8 to 1.10, for a request that did not leave since the model's
 * provider has neither a login nor a key. The two "No API key found" spellings are those of the registry's `ok: false`
 * answer and of AgentSession, as an extension provider can stream them.
 */
function lacksCredential(
    message: unknown,
    { provider, api }: { provider: string; api: string },
): boolean {
    return [
        `Provider is not configured: ${provider}`,
        `No API key for provider: ${provider}`,
        `No API key provided for provider "${provider}"`,
        // The Google Interactions adapter of pi-ai with no Authorization header.
        ...(api === "google-interactions" ? [`No credentials for provider: ${provider}`] : []),
        `No API key found for "${provider}"`,
        `No API key found for ${provider}.`,
    ].some((words) => words === message);
}

/** A failure that is not the model's. `lease` is the model as the user wrote it. */
function notReached(
    message: unknown,
    model: Model<Api>,
    lease: string,
    reported?: number,
): NativeCaptureError {
    const status = refusalStatus(typeof message === "string" ? message : "", reported);
    return new NativeCaptureError(
        "provider_unavailable",
        lacksCredential(message, model) ? `Pi reports no credential for ${lease}` : undefined,
        status === 401 || status === 403,
    );
}

type Payload = Record<string, unknown>;
/** The Responses API's events for an answer that failed, as far as they are read. */
type Failed = {
    code?: unknown;
    error?: { code?: unknown };
    response?: { error?: { code?: unknown } };
};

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

/**
 * Outside seat h432, prototype. The prompt of `work` in the pieces that a prompt cache can keep and read: one piece up
 * to each place that the work names (`promptCuts`), and what follows the last. `marked` holds the pieces that end at
 * a place where a mark is worth setting (`promptMarks`). A work that names no place is one piece with no mark. The
 * places stand behind a row's closing brace, so no piece is cut inside a character.
 */
export function promptPieces(work: NativeCaptureWork): { pieces: string[]; marked: number[] } {
    const cuts = work.promptCuts ?? [];
    if (cuts.length === 0) return { pieces: [work.prompt], marked: [] };
    const bytes = Buffer.from(work.prompt);
    const pieces: string[] = [];
    let from = 0;
    for (const at of [...cuts, bytes.length]) {
        pieces.push(bytes.subarray(from, at).toString());
        from = at;
    }
    const marks = work.promptMarks ?? [];
    return { pieces, marked: cuts.flatMap((at, piece) => (marks.includes(at) ? [piece] : [])) };
}

/** The first cache marker that Pi's provider set on a user message of `payload`, in its spelling. */
function conversationMarker(payload: unknown): Payload | undefined {
    if (!isRecord(payload) || !Array.isArray(payload.messages)) return undefined;
    for (const message of payload.messages) {
        if (!isRecord(message) || message.role !== "user" || !Array.isArray(message.content))
            continue;
        for (const block of message.content) {
            if (!isRecord(block)) continue;
            if (Object.hasOwn(block, "cache_control"))
                return { cache_control: block.cache_control };
            if (Object.hasOwn(block, "cachePoint")) return { cachePoint: block.cachePoint };
        }
    }
    return undefined;
}

/** The marks that one request may carry at Anthropic and at Bedrock. */
const MOST_MARKS = 4;

/**
 * Outside seat h432, prototype. `withoutConversationCacheMarkers`, and the marker that Pi's provider had set on the
 * user message stands behind each of its pieces `marked` instead, in the same spelling: there the queue's next work
 * can read what this one kept. With the marks that the payload carries elsewhere they are four at the most, the last
 * ones first. A payload on which Pi set no marker gets none, so a user who turned Pi's cache off keeps it off, and a
 * provider that caches without markers is sent the pieces alone.
 */
export function withCacheMarkersBehind(marked: number[]): (payload: unknown) => unknown {
    return (payload) => {
        const marker = conversationMarker(payload);
        const bare = withoutConversationCacheMarkers(payload);
        if (!marker || !isRecord(bare) || !Array.isArray(bare.messages)) return bare;
        let at = bare.messages.length - 1;
        const isUser = (message: unknown) =>
            isRecord(message) && message.role === "user" && Array.isArray(message.content);
        while (at >= 0 && !isUser(bare.messages[at])) at--;
        const message = bare.messages[at];
        if (!isRecord(message) || !Array.isArray(message.content)) return bare;
        const others = JSON.stringify(bare).match(/"cache_control":|"cachePoint":/g)?.length ?? 0;
        const room = Math.max(0, MOST_MARKS - others);
        const content = [...message.content];
        // From the last piece to the first, so a point that is put in moves no piece that is still to be marked.
        for (const piece of marked.slice(marked.length - Math.min(room, marked.length)).reverse()) {
            if (piece < 0 || piece >= content.length || !isRecord(content[piece])) continue;
            if (Object.hasOwn(marker, "cache_control"))
                content[piece] = { ...content[piece], cache_control: marker.cache_control };
            else content.splice(piece + 1, 0, { cachePoint: marker.cachePoint });
        }
        const messages = [...bare.messages];
        messages[at] = { ...message, content };
        return { ...bare, messages };
    };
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
 * What Pi says a call took that wrote `text`, in the wire's four counts. Pi's totals hold nothing of it. Its output count
 * has the reasoning in it, and reasoning alone does not tell what was written. An extension's stream can end with a
 * message without counts.
 */
function usageOf(usage: AssistantMessage["usage"] | undefined, text: string) {
    if (!usage || text === "") return undefined;
    const { input, output, cacheRead, cacheWrite } = usage;
    const reasoning = usage.reasoning ?? 0;
    const isCounted = [input, output, cacheRead, cacheWrite, reasoning].every(isTokenCount);
    if (!isCounted || output <= reasoning) return undefined;
    return { input, output, cache_read: cacheRead, cache_write: cacheWrite };
}

/**
 * Resolve auth inside the active harness, including its OAuth refresh and
 * registered custom providers. Neither credentials nor reasoning leave it. The
 * answer names the lease's model as the daemon wrote it.
 *
 * The daemon counts an extraction's `model_failed` against the turn the user typed, so a failed call is the
 * model's only where its answer was seen to its end, or its prompt was refused as one that the model cannot
 * take: a `done` event with a reason that is neither whole nor cut, an `error` event that `isModelFailure`
 * takes or whose provider's event names a refused prompt, or a result that names another provider or model.
 * An answer over the byte limit and a `done` event with the reason `length` are `output_limit`, and a call that
 * the caller ended is `cancelled`. Every other failure is `provider_unavailable`: any other status, a stream that
 * breaks, also behind a cut answer, stalls or is no event stream, a thrown error, and the time limit, which this
 * executor holds from the stream's start. The pump bounds the waits ahead of it.
 */
export function piMemoryCaptureExecutor(ctx: ExtensionContext): NativeCaptureExecutor {
    return async (work, signal, reportUsage) => {
        const controller = new AbortController();
        const abort = () => controller.abort();
        signal.addEventListener("abort", abort, { once: true });
        let asked: Model<Api> | undefined;
        let status: number | undefined;
        try {
            const model = await leasedModel(ctx, work.model, signal);
            // A capture that has ended by now asks for no credential, which Pi could refresh for it.
            if (signal.aborted) throw new NativeCaptureError("cancelled");
            // A virtual model routes each request to a physical model that the lease does not name.
            if (model && isVirtualModel(model))
                throw new NativeCaptureError("provider_unavailable");
            if (!model)
                throw new NativeCaptureError(
                    "provider_unavailable",
                    `Pi has no model ${work.model}`,
                );
            asked = model;
            const auth = await ctx.modelRegistry.getApiKeyAndHeaders(model);
            if (!auth.ok) throw notReached(auth.error, model, work.model);
            if (controller.signal.aborted) throw new NativeCaptureError("cancelled");
            const { pieces, marked } = promptPieces(work);
            const context: Context = {
                systemPrompt: work.system,
                messages: [
                    {
                        role: "user",
                        content:
                            pieces.length === 1
                                ? work.prompt
                                : pieces.map((text) => ({ type: "text" as const, text })),
                        timestamp: Date.now(),
                    },
                ],
                tools: [],
            };
            let refusedPrompt = false;
            const options: SimpleStreamOptions = {
                signal: controller.signal,
                onResponse: (response) => {
                    status = response.status;
                },
                // The code of the Responses API's `response.failed` or `error` event alone can tell that the model
                // cannot take the prompt. pi-ai's Codex adapter leaves it off the message. Its Responses adapter gets
                // an `error` event from the SDK in one form alone: flat, and with no `event:` line. Of the others the
                // SDK throws the text, and the code is lost.
                onProviderStreamEvent: (data) => {
                    const event = data as Failed | null;
                    const code = (event?.response?.error ?? event?.error ?? event)?.code;
                    if (code === "invalid_prompt" || code === "context_length_exceeded")
                        refusedPrompt = true;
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
                onPayload:
                    pieces.length === 1
                        ? withoutConversationCacheMarkers
                        : withCacheMarkersBehind(marked),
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
            // An extension's stream can go on behind the abort. Ended, it wakes a waiting reader and keeps no later event.
            controller.signal.addEventListener("abort", () => stream.end(), { once: true });
            // A message of a broken or unfinished stream can carry the counts of its opening.
            const report = (answer: AssistantMessage | undefined, text: string) => {
                if (answer?.provider !== model.provider || answer.model !== model.id) return;
                if (!["stop", "length", "toolUse"].includes(answer.stopReason)) return;
                const usage = usageOf(answer.usage, text);
                if (usage) reportUsage?.(usage);
            };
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
                    if (event.type === "error") {
                        if (refusedPrompt || isModelFailure(event.error, status))
                            throw new NativeCaptureError("model_failed");
                        throw notReached(event.error.errorMessage, model, work.model, status);
                    }
                    if (event.type === "done" && event.reason !== "stop")
                        report(event.message, text);
                    if (event.type === "done" && event.reason === "length")
                        throw new NativeCaptureError("output_limit");
                    // The Pi Messages adapter passes its peer's record on as it is, also one with no reason.
                    if (event.type === "done" && event.reason !== "stop")
                        throw new NativeCaptureError(
                            isReason(event.reason) ? "model_failed" : "provider_unavailable",
                        );
                }
                if (controller.signal.aborted) throw new NativeCaptureError("cancelled");
                const result = await stream.result();
                if (result.provider !== model.provider || result.model !== model.id)
                    throw new NativeCaptureError("model_failed");
                report(result, text);
                // A stream can end with a message alone, and no `done` or `error` event.
                if (result.stopReason !== "stop")
                    throw notReached(result.errorMessage, model, work.model, status);
                return { model: work.model, text };
            };
            return await withTimeout(read(), work.maxDurationMs, "native capture timed out");
        } catch (error) {
            controller.abort();
            // A caller's abort outranks what the interrupted stream reported.
            if (signal.aborted) throw new NativeCaptureError("cancelled");
            if (error instanceof NativeCaptureError || !asked)
                throw error instanceof NativeCaptureError
                    ? error
                    : new NativeCaptureError("provider_unavailable");
            const text = error instanceof Error ? error.message : undefined;
            throw notReached(text, asked, work.model, status);
        } finally {
            signal.removeEventListener("abort", abort);
        }
    };
}

/** Whether `model` is a Pi virtual model, one that routes each request to a physical model. */
export function isVirtualModel(model: { api: string }): boolean {
    return model.api === "pi-virtual";
}
