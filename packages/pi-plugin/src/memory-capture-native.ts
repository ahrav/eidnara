import {
    type Api,
    type Context,
    type Model,
    type SimpleStreamOptions,
    streamSimple,
} from "@earendil-works/pi-ai/compat";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { resolveModelRefForPi } from "@eidnara/opencode/shared/harness-provider-map";
import {
    NativeCaptureError,
    type NativeCaptureExecutor,
} from "@eidnara/opencode/shared/memory-capture";

/** Provider status, auth, and transport failures say nothing about the model's output, so they
 * must not spend the daemon's model-failure allowance. This is a local text heuristic over the
 * `errorMessage` of a stream error event and the message of a thrown error; `setupFailure`
 * recognizes Pi's request-setup diagnostics by their full text for the capture's own target. */
const PROVIDER_UNAVAILABLE =
    /\b(?:401|403|429|5\d\d)\b|unauthori[sz]ed|forbidden|invalid.?api.?key|authentication|rate.?limit|too many requests|overloaded|service.?unavailable|server.?error|network|connection|fetch failed|socket|timed? ?out|timeout|terminated/i;

function failureCode(
    message: string | undefined,
    signal: AbortSignal,
    target: CaptureTarget,
): NativeCaptureError["code"] {
    if (signal.aborted) return "cancelled";
    const text = message ?? "";
    return PROVIDER_UNAVAILABLE.test(text) || setupFailure(text, target)
        ? "provider_unavailable"
        : "model_failed";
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

/** Resolve auth inside the active harness, including its OAuth refresh and
 * registered custom providers. Neither credentials nor reasoning leave it. The
 * answer names the lease's model as the daemon wrote it. */
export function piMemoryCaptureExecutor(ctx: ExtensionContext): NativeCaptureExecutor {
    return async (work, signal) => {
        const model = await leasedModel(ctx, work.model, signal);
        // A capture that has ended by now asks for no credential, which Pi could refresh for it.
        if (signal.aborted) throw new NativeCaptureError("cancelled");
        // A virtual model routes each request to a physical model that the lease does not name.
        if (!model || isVirtualModel(model)) throw new NativeCaptureError("provider_unavailable");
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
                    throw new NativeCaptureError(
                        failureCode(event.error.errorMessage, signal, model),
                    );
                if (event.type === "done" && event.reason !== "stop")
                    throw new NativeCaptureError(
                        event.reason === "length" ? "output_limit" : "model_failed",
                    );
            }
            if (controller.signal.aborted) throw new NativeCaptureError("cancelled");
            const result = await stream.result();
            if (
                result.provider !== model.provider ||
                result.model !== model.id ||
                result.stopReason !== "stop"
            )
                throw new NativeCaptureError("model_failed");
            return { model: work.model, text };
        } catch (error) {
            controller.abort();
            throw error instanceof NativeCaptureError
                ? error
                : new NativeCaptureError(
                      failureCode(
                          error instanceof Error ? error.message : undefined,
                          signal,
                          model,
                      ),
                  );
        } finally {
            signal.removeEventListener("abort", abort);
        }
    };
}

/** Whether `model` is a Pi virtual model, one that routes each request to a physical model. */
export function isVirtualModel(model: { api: string }): boolean {
    return model.api === "pi-virtual";
}

type CaptureTarget = { provider: string; id: string; api: string };

const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/**
 * Whether `message` is one of Pi's request-setup diagnostics, at 1.8 and 1.9, for the capture's
 * own provider, model, or API. Pi raises them before a request leaves: the provider is
 * unregistered, has no credential, or implements no adapter for the API; an adapter receives no
 * key; no adapter serves the API; or a virtual-model provider receives an unrouted request. These end with the provider or API name. When reading,
 * checking, refreshing, or resolving the credential fails, Pi wraps the cause as
 * `<diagnostic>: <detail>`, and a configured header or key that resolves to nothing names its
 * source. The two "No API key found" spellings follow the registry's `ok: false` text and the
 * first line of AgentSession's, as an extension provider can stream them; stock Pi's capture
 * path reports neither through this function. Text alone does not prove where a message came
 * from: a provider that answers with a copy of one of these diagnostics for the same target
 * matches as well.
 */
function setupFailure(message: string, { provider, id, api }: CaptureTarget): boolean {
    const source = String.raw`(?: from shell command: [\s\S]*| from environment variables?: [^\n]*)?$`;
    return (
        [
            `Provider is not configured: ${provider}`,
            `Unknown provider: ${provider}`,
            `Provider ${provider} has no API implementation for "${api}"`,
            `No API key for provider: ${provider}`,
            `No API key provided for provider "${provider}"`,
            // Pi 1.9's Google Interactions adapter with no Authorization header.
            api === "google-interactions" ? `No credentials for provider: ${provider}` : undefined,
            `Virtual model ${provider}/${id} must be routed before streaming`,
            `No API key found for "${provider}"`,
            `No API key found for ${provider}.`,
            `No API provider registered for api: ${api}`,
        ].includes(message) ||
        [
            `API key auth check failed for provider ${provider}`,
            `API key auth failed for provider ${provider}`,
            `Credential store read failed for ${provider}`,
            `Credential store modify failed for ${provider}`,
            `OAuth refresh failed for ${provider}`,
            `OAuth auth derivation failed for ${provider}`,
        ].some((head) => message === head || message.startsWith(`${head}: `)) ||
        new RegExp(
            `^Failed to resolve (?:(?:model "${escaped(`${provider}/${id}`)}"|provider "${escaped(provider)}") header "[^"]*"|API key for provider "${escaped(provider)}")${source}`,
        ).test(message)
    );
}
