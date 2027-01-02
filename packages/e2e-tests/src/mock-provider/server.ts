/**
 * The server emulates Anthropic's Messages API.
 *
 * The server accepts POST requests at `/messages`, matching `@ai-sdk/anthropic`'s `${baseURL}/messages` path.
 * The server captures each request body and returns scripted responses.
 * The mock controls input, output, cache-read, and cache-write token counts.
 *
 * The server supports Anthropic Messages SSE streaming and single-shot JSON responses.
 *
 * In forwarding mode (`new MockProvider({ forward })`) every request goes to the one selected
 * HTTPS provider through `Forwarder`, and scripting is unavailable. Scripted mode never sends a
 * request off the host.
 *
 * In cassette mode every request goes to the Rust oracle. Replay serves recorded frames or a
 * typed `cassette_miss` and never enters the scripted-selection block; record serves the script
 * only after the oracle admits the exchange. Misses and refusals are HTTP 400 because the AI SDK
 * retries 408, 409, 429, and 5xx.
 */

import { randomBytes } from "node:crypto";
import {
    type CassetteMiss,
    type CassetteMode,
    type CassetteOracle,
    CassetteRefused,
    isRecord,
    type OracleRequest,
    type RecordedResponse,
} from "./cassette-oracle";
import { type ForwardConfig, Forwarder, type ForwardingReport, redact } from "./forward";

export interface MockUsage {
    input_tokens: number;
    output_tokens: number;
    cache_read_input_tokens?: number;
    cache_creation_input_tokens?: number;
}

export interface MockResponse {
    /** The mock converts `text` into an Anthropic content array. */
    text?: string;
    /** `content` overrides `text` for tool calls or multiple content blocks. */
    content?: unknown[];
    stop_reason?: "end_turn" | "tool_use" | "max_tokens" | "stop_sequence";
    /**
     * Tests use these counts to exercise token thresholds.
     * `usage` is required unless `error` is set; errors omit usage.
     */
    usage?: MockUsage;
    delayMs?: number;
    /** The answer waits for this too. A failure of it is the caller's to tell. */
    until?: Promise<unknown>;
    /** `model` overrides the response model; otherwise the response echoes the request model. */
    model?: string;
    /** The stream closes after this many SSE frames, before `message_stop`, as a provider disconnect does. */
    abortAfterFrames?: number;
    /**
     * `error` returns an error response instead of an assistant message.
     * `error` simulates provider failures such as context overflow, rate limits, and authentication errors.
     * The harness emits Anthropic-shaped error bodies for rate limits and authentication errors.
     * The harness emits an Anthropic-shaped error body with the supplied HTTP status, type, and message.
     * `parseAPICallError` and Eidnara's overflow detector match these error bodies.
     */
    error?: {
        /** `status` is the HTTP status code, such as 400 for overflow or 413 for an oversized payload. */
        status: number;
        /** `type` is the Anthropic `error.type` value, such as `invalid_request_error`. */
        type: string;
        /** `message` is regex-matched to detect context overflow. */
        message: string;
    };
}

export interface CapturedRequest {
    receivedAt: number;
    /** Set when the mock has finished producing the response for this request. */
    responseCompletedAt?: number;
    method: string;
    path: string;
    headers: Record<string, string>;
    body: {
        model?: string;
        messages?: Array<{ role: string; content: unknown }>;
        system?: unknown;
        tools?: unknown;
        [k: string]: unknown;
    };
}

export interface MockServerOptions {
    port?: number;
}

/** Construction options: scripted responses or forwarding, never both. */
export interface MockProviderOptions {
    script?: MockResponse[];
    forward?: ForwardConfig;
}

/** One cassette bound to one world variant for the mock's lifetime in that mode. */
export interface CassetteSession {
    oracle: Pick<CassetteOracle, "lookup" | "record">;
    mode: CassetteMode;
    namespace: string;
}

/**
 * Return `null` to skip to the next matcher or the default response.
 *
 * Matchers run in insertion order; the first match wins.
 * If every matcher returns `null`, the provider consults the main queue, then `defaultResponse`.
 *
 */
export type RequestMatcher = (
    body: Record<string, unknown>,
    headers: Record<string, string>,
) => MockResponse | null;

const JSON_HEADERS = { "content-type": "application/json" };
/** The key OpenCode sends to a scripted mock. */
export const FIXTURE_KEY = "test-key-not-real";
/** Well above any provider body OpenCode sends (a 200k-token context is about 1 MiB). */
const MAX_REQUEST_BODY_BYTES = 16 * 1024 * 1024;

function errorBody(type: string, extra: Record<string, unknown>): string {
    return JSON.stringify({ type: "error", error: { type, ...extra } });
}

export class MockProvider {
    private server: ReturnType<typeof Bun.serve> | null = null;
    /** Every per-run mutable: script, captures, counters, cassette binding, logs. `reset()` replaces
     * the object, so a request that began under an earlier run keeps writing into that run. */
    private run: Run = freshRun();
    private readonly forwarder: Forwarder | null;
    /**
     * The key a client must send as `x-api-key` in forwarding mode, fresh per mock, so only
     * the OpenCode configured with it can spend the forwarding budget.
     */
    readonly inboundKey: string;

    constructor(options: MockProviderOptions = {}) {
        if (options.forward && options.script) {
            throw new Error("forwarding and scripted responses are mutually exclusive");
        }
        this.forwarder = options.forward ? new Forwarder(options.forward) : null;
        this.inboundKey = this.forwarder
            ? `forward-${randomBytes(16).toString("hex")}`
            : FIXTURE_KEY;
        if (options.script) this.run.responses = [...options.script];
    }

    /** The forwarding run's limits, sends, responses, and completeness. */
    forwardingReport(): ForwardingReport {
        if (!this.forwarder) throw new Error("this mock is not forwarding");
        return this.forwarder.report();
    }

    /** The current run, after asserting this mock serves scripted responses. */
    private scriptedRun(): Run {
        if (this.forwarder) throw new Error("a forwarding mock serves no scripted responses");
        return this.run;
    }

    async start(options: MockServerOptions = {}): Promise<{ port: number; baseURL: string }> {
        const port = options.port ?? 0; // 0 = pick any available port
        this.server = Bun.serve({
            port,
            // Bun defaults to `0.0.0.0`; bind `127.0.0.1` to restrict the scripted provider to the local host.
            hostname: "127.0.0.1",
            // An answer can wait longer than Bun keeps an idle connection, for a daemon's start as well.
            idleTimeout: 0,
            maxRequestBodySize: MAX_REQUEST_BODY_BYTES,
            fetch: async (req) => this.handle(req),
            // Bun's default error page carries the message, stack, and cwd; a fixed body carries nothing.
            error: () =>
                new Response(errorBody("mock_failure", {}), { status: 500, headers: JSON_HEADERS }),
        });
        const actualPort = this.server.port ?? 0;
        if (!actualPort) throw new Error("mock server failed to bind a port");
        return { port: actualPort, baseURL: `http://127.0.0.1:${actualPort}` };
    }

    async stop(): Promise<void> {
        this.forwarder?.close();
        if (this.server) {
            this.server.stop(true);
            this.server = null;
        }
    }
    script(responses: MockResponse[]): void {
        this.scriptedRun().responses = [...responses];
    }

    /** Set a default response to return when the queue is empty. */
    setDefault(response: MockResponse): void {
        this.scriptedRun().defaultResponse = response;
    }
    enqueue(response: MockResponse): void {
        this.scriptedRun().responses.push(response);
    }

    /**
     * Matchers run in insertion order; the first non-`null` result determines the response.
     * If no matcher returns a response, the provider consults the main queue, then `defaultResponse`.
     */
    addMatcher(matcher: RequestMatcher): void {
        this.scriptedRun().matchers.push(matcher);
    }
    requests(): CapturedRequest[] {
        return [...this.run.captured];
    }
    lastRequest(): CapturedRequest | null {
        return this.run.captured[this.run.captured.length - 1] ?? null;
    }
    /** Starts a new run: script, captures, counters, and the cassette binding with its logs are
     * fresh, and a request still in flight keeps writing into the run it began in. A forwarding
     * mock's limits, spend, and stop span its whole life, so its report survives a reset. */
    reset(): void {
        this.run = freshRun();
    }

    /** Counts `/messages` requests that fell through matchers and the queue to `defaultResponse`. */
    defaultHits(): number {
        return this.run.defaultHitCount;
    }

    /** Starts a new run bound to the cassette: every later `/messages` request goes through it until
     * `reset()`, with a fresh script, captures, counters, and logs; a request still in flight keeps
     * the run it began in. */
    useCassette(session: CassetteSession): void {
        this.scriptedRun();
        this.run = { ...freshRun(), cassette: session };
    }

    /** Every typed miss the replay produced; strict replay makes this empty or one entry. */
    cassetteMissLog(): CassetteMiss[] {
        return [...this.run.logs.misses];
    }

    /** Every oracle refusal, recording or replay; a refused exchange was never persisted. */
    cassetteRefusalLog(): CassetteRefused[] {
        return [...this.run.logs.refusals];
    }

    /** How many requests entered the scripted-selection block; a whole replay run leaves it at zero. */
    scriptedSelectionCount(): number {
        return this.run.scriptedSelections;
    }

    private async handle(req: Request): Promise<Response> {
        let url: URL;
        try {
            url = new URL(req.url);
        } catch {
            return new Response(
                JSON.stringify({
                    error: "bad_request",
                    message: "invalid request URL",
                }),
                {
                    status: 400,
                    headers: JSON_HEADERS,
                },
            );
        }
        const method = req.method;

        // `baseURL` may include `/v1`, so the mock accepts both paths.
        const isMessages = url.pathname === "/messages" || url.pathname === "/v1/messages";

        if (method === "POST" && isMessages) {
            // The run active when handling begins owns this exchange: a `reset()` or `useCassette()`
            // during the body upload, a scripted delay, or a pending oracle call must not let it read
            // the next run's script, count against it, or be served, recorded, or logged under it.
            const run = this.run;
            const session = run.cassette;
            const logs = run.logs;
            // The key is checked before the body is read, so an unauthenticated upload never
            // occupies the forwarding mock.
            if (this.forwarder && req.headers.get("x-api-key") !== this.inboundKey) {
                return new Response(errorBody("authentication_error", {}), {
                    status: 401,
                    headers: JSON_HEADERS,
                });
            }
            const stopped = this.forwarder?.stoppedRefusal();
            if (stopped) return stopped;
            const bodyBytes = new Uint8Array(await req.arrayBuffer());
            const bodyText = new TextDecoder().decode(bodyBytes);
            // Unparseable and non-object bodies script as `{}`; the oracle judges `bodyText` itself.
            // `JSON.parse` returns a defined value for valid JSON, so `undefined` marks a parse failure.
            let parsed: unknown;
            try {
                parsed = JSON.parse(bodyText);
            } catch {
                parsed = undefined;
            }
            const body: Record<string, unknown> = isRecord(parsed) ? parsed : {};

            const headers: Record<string, string> = {};
            req.headers.forEach((value, key) => {
                headers[key] = value;
            });

            const captured: CapturedRequest = {
                receivedAt: Date.now(),
                method,
                path: url.pathname,
                headers: this.forwarder ? redact(headers) : headers,
                body,
            };
            run.captured.push(captured);
            if (this.forwarder) {
                const forwarded = await this.forwarder.forward(
                    bodyBytes,
                    bodyText,
                    parsed,
                    headers,
                );
                captured.responseCompletedAt = Date.now();
                return forwarded;
            }

            const oracleRequest: OracleRequest = {
                path: url.pathname,
                headers,
                body_text: bodyText,
            };
            if (session?.mode === "replay") {
                return this.replay(session, oracleRequest, captured, logs);
            }

            run.scriptedSelections += 1;
            // First non-null matcher result determines the response.
            let matcherResponse: MockResponse | null = null;
            for (const matcher of run.matchers) {
                const resp = matcher(body, headers);
                if (resp !== null) {
                    matcherResponse = resp;
                    break;
                }
            }
            const fromQueue = matcherResponse === null ? run.responses.shift() : undefined;
            const scripted = matcherResponse ?? fromQueue ?? run.defaultResponse;
            if (
                matcherResponse === null &&
                fromQueue === undefined &&
                run.defaultResponse !== null
            ) {
                run.defaultHitCount += 1;
            }
            if (!scripted) {
                return new Response(
                    errorBody("mock_error", { message: "No scripted response available" }),
                    { status: 500, headers: JSON_HEADERS },
                );
            }
            // A script bug, like an empty queue, is the mock's own failure: served, never recorded.
            if (!isProducible(scripted)) {
                return new Response(
                    errorBody("mock_error", {
                        message: "MockResponse requires `usage` or `error`",
                    }),
                    { status: 500, headers: JSON_HEADERS },
                );
            }
            if (scripted.error && !isServableStatus(scripted.error.status)) {
                return new Response(
                    errorBody("mock_error", {
                        message: "MockResponse.error.status must be an integer from 200 to 599",
                    }),
                    { status: 500, headers: JSON_HEADERS },
                );
            }

            // Admission precedes the scripted delay, so equal-digest entries land in capture order
            // and replay hands the first-arrived request what the first-arrived request got.
            const produced = produce(scripted, body);
            if (session?.mode === "record") {
                try {
                    await session.oracle.record(session.namespace, oracleRequest, produced);
                } catch (error) {
                    return refuse("redaction_refused", error, logs);
                }
            }
            if (scripted.delayMs && scripted.delayMs > 0) {
                await Bun.sleep(scripted.delayMs);
            }
            await scripted.until?.catch(() => undefined);
            captured.responseCompletedAt = Date.now();
            return serve(produced);
        }

        return new Response(JSON.stringify({ error: "not_found", path: url.pathname }), {
            status: 404,
            headers: JSON_HEADERS,
        });
    }

    private async replay(
        session: CassetteSession,
        request: OracleRequest,
        captured: CapturedRequest,
        logs: CassetteLogs,
    ): Promise<Response> {
        let outcome: Awaited<ReturnType<CassetteOracle["lookup"]>>;
        try {
            outcome = await session.oracle.lookup(session.namespace, request);
        } catch (error) {
            return refuse("cassette_refused", error, logs);
        }
        captured.responseCompletedAt = Date.now();
        if ("miss" in outcome) {
            logs.misses.push(outcome.miss);
            return new Response(errorBody("cassette_miss", { ...outcome.miss }), {
                status: 400,
                headers: JSON_HEADERS,
            });
        }
        return serve(outcome.hit.response);
    }
}

interface CassetteLogs {
    misses: CassetteMiss[];
    refusals: CassetteRefused[];
}

/** One run's mutable state; see `MockProvider.run`. */
interface Run {
    responses: MockResponse[];
    captured: CapturedRequest[];
    defaultResponse: MockResponse | null;
    matchers: RequestMatcher[];
    defaultHitCount: number;
    scriptedSelections: number;
    cassette: CassetteSession | null;
    logs: CassetteLogs;
}

function freshRun(): Run {
    return {
        responses: [],
        captured: [],
        defaultResponse: null,
        matchers: [],
        defaultHitCount: 0,
        scriptedSelections: 0,
        cassette: null,
        logs: { misses: [], refusals: [] },
    };
}

/**
 * Every oracle failure becomes a typed 400 naming only the refusal kind: a `CassetteRefused`
 * keeps its Rust kind, anything else (a dead child, an unreadable reply) is `OracleUnavailable`.
 * No message text is served, because an unexpected error may quote what it was handling.
 */
function refuse(type: string, error: unknown, logs: CassetteLogs): Response {
    const refused =
        error instanceof CassetteRefused ? error : new CassetteRefused("OracleUnavailable", "");
    logs.refusals.push(refused);
    return new Response(errorBody(type, { kind: refused.kind }), {
        status: 400,
        headers: JSON_HEADERS,
    });
}

/** A `MockResponse` that names an outcome: a provider error or an assistant message with usage. */
type Producible =
    | (MockResponse & { error: NonNullable<MockResponse["error"]> })
    | (MockResponse & { error?: undefined; usage: MockUsage });

function isProducible(scripted: MockResponse): scripted is Producible {
    return scripted.error !== undefined || scripted.usage !== undefined;
}

/** The status range `Response` accepts; anything else would throw in `serve` after admission. */
function isServableStatus(status: number): boolean {
    return Number.isInteger(status) && status >= 200 && status <= 599;
}

/** The response scripted mode serves for `scripted` and the request `body`. */
export function scriptedResponse(
    scripted: MockResponse & { usage: MockUsage },
    body: Record<string, unknown>,
): Response {
    return serve(produce(scripted, body));
}

/** Builds the exact response the script describes, as status, content type, and frames. */
function produce(scripted: Producible, body: Record<string, unknown>): RecordedResponse {
    const single = (status: number, text: string): RecordedResponse => ({
        status,
        content_type: "application/json",
        frames: [text],
        aborted: false,
    });
    // When `scripted.error` is set, emit an Anthropic-shaped JSON error body with the requested HTTP status.
    // The error response bypasses the SSE streaming path.
    if (scripted.error) {
        return single(
            scripted.error.status,
            errorBody(scripted.error.type, { message: scripted.error.message }),
        );
    }
    const usage = scripted.usage;
    const content = scripted.content ?? [{ type: "text", text: scripted.text ?? "OK" }];
    const respModel =
        scripted.model ?? (typeof body.model === "string" ? body.model : "mock-model");
    const messageId = `msg_${crypto.randomUUID().replace(/-/g, "").slice(0, 24)}`;
    const fullUsage = {
        input_tokens: usage.input_tokens,
        output_tokens: usage.output_tokens,
        cache_creation_input_tokens: usage.cache_creation_input_tokens ?? 0,
        cache_read_input_tokens: usage.cache_read_input_tokens ?? 0,
    };
    const stopReason = scripted.stop_reason ?? "end_turn";
    if (body.stream !== true) {
        return single(
            200,
            JSON.stringify({
                id: messageId,
                type: "message",
                role: "assistant",
                model: respModel,
                content,
                stop_reason: stopReason,
                stop_sequence: null,
                usage: fullUsage,
            }),
        );
    }
    const frames = sseFrames(content, respModel, messageId, fullUsage, stopReason);
    const cut = scripted.abortAfterFrames;
    if (cut !== undefined && cut < frames.length) {
        return {
            status: 200,
            content_type: "text/event-stream",
            frames: frames.slice(0, cut),
            aborted: true,
        };
    }
    return { status: 200, content_type: "text/event-stream", frames, aborted: false };
}

/**
 * The stream emits `message_start`, then per block `content_block_start`, `content_block_delta`,
 * `content_block_stop`, then `message_delta` with the final usage, then `message_stop`.
 */
function sseFrames(
    content: unknown[],
    model: string,
    messageId: string,
    usage: Record<string, number>,
    stopReason: string,
): string[] {
    const frames: string[] = [];
    const send = (event: string, data: Record<string, unknown>) => {
        frames.push(`event: ${event}\ndata: ${JSON.stringify(data)}\n\n`);
    };
    send("message_start", {
        type: "message_start",
        message: {
            id: messageId,
            type: "message",
            role: "assistant",
            model,
            content: [],
            stop_reason: null,
            stop_sequence: null,
            usage: {
                input_tokens: usage.input_tokens,
                output_tokens: 0,
                cache_creation_input_tokens: usage.cache_creation_input_tokens,
                cache_read_input_tokens: usage.cache_read_input_tokens,
            },
        },
    });
    content.forEach((block: unknown, index: number) => {
        const blk = block as {
            type?: string;
            text?: string;
            thinking?: string;
            signature?: string;
            data?: string;
        };
        const blockType = blk.type ?? "text";

        if (blockType === "text") {
            send("content_block_start", {
                type: "content_block_start",
                index,
                content_block: { type: "text", text: "" },
            });
            send("content_block_delta", {
                type: "content_block_delta",
                index,
                delta: {
                    type: "text_delta",
                    text: blk.text ?? "",
                },
            });
            send("content_block_stop", {
                type: "content_block_stop",
                index,
            });
        } else if (blockType === "thinking") {
            // A thinking block emits a start event, a thinking delta, and a signature delta.
            // 4. content_block_stop
            send("content_block_start", {
                type: "content_block_start",
                index,
                content_block: {
                    type: "thinking",
                    thinking: "",
                },
            });
            if (blk.thinking) {
                send("content_block_delta", {
                    type: "content_block_delta",
                    index,
                    delta: {
                        type: "thinking_delta",
                        thinking: blk.thinking,
                    },
                });
            }
            if (blk.signature) {
                send("content_block_delta", {
                    type: "content_block_delta",
                    index,
                    delta: {
                        type: "signature_delta",
                        signature: blk.signature,
                    },
                });
            }
            send("content_block_stop", {
                type: "content_block_stop",
                index,
            });
        } else if (blockType === "redacted_thinking") {
            // The redacted-thinking block emits no deltas; its start event carries opaque `data`.
            send("content_block_start", {
                type: "content_block_start",
                index,
                content_block: {
                    type: "redacted_thinking",
                    data: blk.data ?? "",
                },
            });
            send("content_block_stop", {
                type: "content_block_stop",
                index,
            });
        } else if (blockType === "tool_use") {
            const toolBlock = block as {
                type: "tool_use";
                id?: string;
                name?: string;
                input?: Record<string, unknown>;
            };
            send("content_block_start", {
                type: "content_block_start",
                index,
                content_block: {
                    type: "tool_use",
                    id: toolBlock.id ?? `toolu_${index}`,
                    name: toolBlock.name ?? "mock_tool",
                    input: {},
                },
            });
            send("content_block_delta", {
                type: "content_block_delta",
                index,
                delta: {
                    type: "input_json_delta",
                    partial_json: JSON.stringify(toolBlock.input ?? {}),
                },
            });
            send("content_block_stop", {
                type: "content_block_stop",
                index,
            });
        } else {
            // Non-text blocks pass through unchanged.
            send("content_block_start", {
                type: "content_block_start",
                index,
                content_block: block,
            });
            send("content_block_stop", {
                type: "content_block_stop",
                index,
            });
        }
    });

    send("message_delta", {
        type: "message_delta",
        delta: {
            stop_reason: stopReason,
            stop_sequence: null,
        },
        usage: {
            // `message_delta.usage` repeats the cumulative usage sent in `message_start`.
            input_tokens: usage.input_tokens,
            cache_creation_input_tokens: usage.cache_creation_input_tokens,
            cache_read_input_tokens: usage.cache_read_input_tokens,
            output_tokens: usage.output_tokens,
        },
    });
    send("message_stop", { type: "message_stop" });
    return frames;
}

/** Serves a produced or recorded response byte for byte. */
function serve(response: RecordedResponse): Response {
    if (response.content_type !== "text/event-stream") {
        return new Response(response.frames.join(""), {
            status: response.status,
            headers: { "content-type": response.content_type },
        });
    }
    const encoder = new TextEncoder();
    // An aborted recording simply has no `message_stop` frame; the stream ends where the
    // recording ended, which is what a client of a disconnected provider observes.
    const stream = new ReadableStream({
        start(controller) {
            for (const frame of response.frames) controller.enqueue(encoder.encode(frame));
            controller.close();
        },
    });
    return new Response(stream, {
        status: response.status,
        headers: {
            "content-type": "text/event-stream",
            "cache-control": "no-cache",
            connection: "keep-alive",
        },
    });
}
