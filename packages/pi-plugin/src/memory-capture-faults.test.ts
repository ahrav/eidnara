// What the capture executor tells the daemon when the endpoint of the extraction model is at fault.
//
// The executor's own rule (`memory-capture-native.ts`) is that an endpoint's fault says nothing about the
// model's output, so it must not spend the daemon's model-failure allowance: the daemon erases a queued
// source once the model has failed it too often, and the user loses the statement they typed. Each test
// here runs the executor over one of pi-ai's own providers against a local peer that ends, delays or
// corrupts its answer.
//
// Found by the outside seat `outside-attack-faults` (h96) of the portable memory interface campaign.
import { afterAll, afterEach, beforeAll, describe, expect, it } from "bun:test";
import net from "node:net";
import { crc32 } from "node:zlib";
import { type Api, type Context, type Model, streamSimple } from "@earendil-works/pi-ai/compat";
import { flushMemoryCapture } from "@eidnara/opencode/shared/memory-capture";
import { piMemoryCaptureExecutor } from "./memory-capture-native";

type Fault = (socket: net.Socket) => void;

const http200 = (type: string) =>
    `HTTP/1.1 200 OK\r\ncontent-type: ${type}\r\ncache-control: no-cache\r\nconnection: close\r\n\r\n`;

/** The events of one Anthropic stream that answers `text` and stops with `stop`. */
function events(text: string, stop = "end_turn"): string[] {
    const data = (event: string, body: unknown) =>
        `event: ${event}\ndata: ${JSON.stringify(body)}\n\n`;
    return [
        data("message_start", {
            type: "message_start",
            message: {
                id: "msg_1",
                type: "message",
                role: "assistant",
                model: "m",
                content: [],
                stop_reason: null,
                stop_sequence: null,
                usage: { input_tokens: 5, output_tokens: 1 },
            },
        }),
        data("content_block_start", {
            type: "content_block_start",
            index: 0,
            content_block: { type: "text", text: "" },
        }),
        data("content_block_delta", {
            type: "content_block_delta",
            index: 0,
            delta: { type: "text_delta", text },
        }),
        data("content_block_stop", { type: "content_block_stop", index: 0 }),
        data("message_delta", {
            type: "message_delta",
            delta: { stop_reason: stop, stop_sequence: null },
            usage: { output_tokens: 9 },
        }),
        data("message_stop", { type: "message_stop" }),
    ];
}

/** The first bytes of an extraction answer, as a stream holds them when it is cut. */
const CUT_ANSWER = '{"version":1,"decisions":[{"message_id":"m1","memories":[{"categ';

const servers: net.Server[] = [];
const sockets: net.Socket[] = [];
/** The peers of the running test that no request has reached. */
const unreached = new Set<string>();
// The AWS SDK takes its number of attempts from the machine and waits between them, which can outlast a test's watch.
const attempts = process.env.AWS_MAX_ATTEMPTS;
beforeAll(() => {
    process.env.AWS_MAX_ATTEMPTS = "1";
});
afterAll(() => {
    if (attempts === undefined) delete process.env.AWS_MAX_ATTEMPTS;
    else process.env.AWS_MAX_ATTEMPTS = attempts;
});

afterEach(async () => {
    for (const socket of sockets.splice(0)) socket.destroy();
    await Promise.all(
        servers.splice(0).map((server) => new Promise((resolve) => server.close(resolve))),
    );
    // A call that fails ahead of its request gets the same word as most faults of an endpoint.
    const left = [...unreached];
    unreached.clear();
    expect(left).toEqual([]);
});

/** A local peer that reads one whole request and then answers as `fault` does. */
async function peer(fault: Fault): Promise<string> {
    const server = net.createServer((socket) => {
        sockets.push(socket);
        socket.on("error", () => {});
        let request = "";
        let served = false;
        socket.on("data", (chunk) => {
            request += chunk.toString("latin1");
            const head = request.indexOf("\r\n\r\n");
            if (head < 0 || served) return;
            const length = Number(/content-length: (\d+)/i.exec(request)?.[1] ?? 0);
            if (request.length - head - 4 < length) return;
            served = true;
            unreached.delete(url);
            fault(socket);
        });
    });
    servers.push(server);
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    const url = `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;
    unreached.add(url);
    return url;
}

/** An Anthropic error answer: the status line and the error's type and message. */
function anthropicError(status: string, type: string, message: string): Fault {
    const body = JSON.stringify({ type: "error", error: { type, message } });
    return (socket) =>
        socket.end(
            `HTTP/1.1 ${status}\r\ncontent-type: application/json\r\nconnection: close\r\n\r\n${body}`,
        );
}

/** The longest a test waits for the executor past the call's own time limit. */
const PAST_THE_LIMIT_MS = 3_000;
const STILL_RUNNING = "still running";

/** The provider adapters of pi-ai the tests run the executor over. */
const ADAPTERS = {
    anthropic: {
        provider: "anthropic",
        api: "anthropic-messages",
        id: "m",
        auth: { ok: true, apiKey: "k", headers: {} },
    },
    responses: {
        provider: "openai",
        api: "openai-responses",
        id: "m",
        auth: { ok: true, apiKey: "k", headers: {} },
    },
    // The adapter reads an account from the key, which has the form of a token. It asks for a WebSocket first and
    // falls back to a stream.
    codex: {
        provider: "openai-codex",
        api: "openai-codex-responses",
        id: "m",
        auth: {
            ok: true,
            apiKey: [
                "head",
                btoa(
                    JSON.stringify({ "https://api.openai.com/auth": { chatgpt_account_id: "a" } }),
                ),
                "tail",
            ].join("."),
            headers: {},
        },
    },
    // The adapter signs nothing and speaks HTTP/1.1 to the local peer.
    bedrock: {
        provider: "amazon-bedrock",
        api: "bedrock-converse-stream",
        id: "anthropic.claude-test-v1:0",
        auth: {
            ok: true,
            headers: {},
            env: {
                AWS_BEDROCK_SKIP_AUTH: "1",
                AWS_BEDROCK_FORCE_HTTP1: "1",
                AWS_REGION: "us-east-1",
            },
        },
    },
};

/**
 * The word the executor reports for a call to `baseUrl`, the output where it reports none, or
 * `still running` where the call neither answers nor fails in `PAST_THE_LIMIT_MS` behind its time limit.
 * A call without a limit of its own has one that the test does not wait for, since the time limit gives the
 * same word as most faults. `onText` runs at each text that the adapter gives the executor.
 */
async function reported(
    baseUrl: string,
    adapter: keyof typeof ADAPTERS = "anthropic",
    maxDurationMs?: number,
    onText?: () => void,
): Promise<string> {
    const { provider, api, id, auth } = ADAPTERS[adapter];
    const model = {
        id,
        name: "m",
        provider,
        api,
        baseUrl,
        reasoning: false,
        input: ["text"],
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
        contextWindow: 200_000,
        maxTokens: 16_000,
    };
    // The adapter's own stream, watched on its way to the executor.
    const watched = (leased: Model<Api>, context: Context, options: object) => {
        const stream = streamSimple(leased, context, { ...options, ...auth });
        return {
            async *[Symbol.asyncIterator]() {
                for await (const event of stream) {
                    if (event.type === "text_delta") onText?.();
                    yield event;
                }
            },
            result: () => stream.result(),
            end: () => stream.end(),
        };
    };
    const executor = piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => model,
            getApiKeyAndHeaders: async () => auth,
            ...(onText && { streamSimple: watched }),
        },
    } as never);
    const caller = new AbortController();
    let watch: ReturnType<typeof setTimeout> | undefined;
    const running = new Promise<string>((resolve) => {
        const waits = (maxDurationMs ?? 0) + PAST_THE_LIMIT_MS;
        watch = setTimeout(() => resolve(STILL_RUNNING), waits);
    });
    const call = executor(
        {
            model: `${provider}/${id}`,
            system: "system",
            prompt: "source",
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs: maxDurationMs ?? 60_000,
        },
        caller.signal,
    ).then(
        (output) => `output ${output.text}`,
        (error) => (error as { code?: string }).code ?? String(error),
    );
    const word = await Promise.race([call, running]);
    clearTimeout(watch);
    // A call that has ended has to let its own connection go.
    if (word === STILL_RUNNING) caller.abort();
    return word;
}

/**
 * The word for a call of one second to a peer that sends `bytes` and holds its answer open. The whole call takes
 * between 0.95 s and 2 s. `dropped` settles once the call's connection has gone, ahead of the test's end.
 */
async function held(bytes: string, adapter?: keyof typeof ADAPTERS, onText?: () => void) {
    const { promise: dropped, resolve } = Promise.withResolvers<void>();
    const url = await peer((socket) => {
        socket.on("close", () => resolve());
        if (bytes) socket.write(bytes);
    });
    const start = performance.now();
    const word = await reported(url, adapter, 1_000, onText);
    const took = performance.now() - start;
    expect(took).toBeGreaterThan(950);
    expect(took).toBeLessThan(2_000);
    return { word, dropped };
}

describe("the capture executor at an endpoint that answers", () => {
    it("returns a whole answer", async () => {
        const url = await peer((socket) =>
            socket.end(http200("text/event-stream") + events('{"ok":true}').join("")),
        );
        expect(await reported(url)).toBe('output {"ok":true}');
    });

    it("reports an answer cut at the output limit as output_limit", async () => {
        const url = await peer((socket) =>
            socket.end(http200("text/event-stream") + events(CUT_ANSWER, "max_tokens").join("")),
        );
        expect(await reported(url)).toBe("output_limit");
    });

    // The provider reports it, by a status or a stop reason, and the fault is the request's.
    it("reports a prompt over the model's window as model_failed, and a throttle that counts tokens as provider_unavailable", async () => {
        const over = await peer(
            anthropicError(
                "400 Bad Request",
                "invalid_request_error",
                "prompt is too long: 213462 tokens > 200000 maximum",
            ),
        );
        expect(await reported(over)).toBe("model_failed");
        const full = await peer((socket) =>
            socket.end(
                http200("text/event-stream") +
                    events(CUT_ANSWER, "model_context_window_exceeded").join(""),
            ),
        );
        expect(await reported(full)).toBe("model_failed");
        const throttled = await peer(
            bedrockError(
                "429 Too Many Requests",
                "ThrottlingException",
                "Too many tokens, please wait before trying again.",
            ),
        );
        expect(await reported(throttled, "bedrock")).toBe("provider_unavailable");
        const quota = await peer(
            anthropicError(
                "429 Too Many Requests",
                "too_many_tokens_error",
                "Tokens per minute limit exceeded - too many tokens processed.",
            ),
        );
        expect(await reported(quota)).toBe("provider_unavailable");
        // A throttle, an account's fault and a server's by the status, with words that count tokens alike.
        for (const [status, type, message] of [
            ["429 Too Many Requests", "too_many_tokens_error", "Too many tokens"],
            [
                "429 Too Many Requests",
                "too_many_tokens_error",
                "prompt is too long for this minute",
            ],
            ["403 Forbidden", "billing_error", "Monthly token limit exceeded"],
            ["503 Service Unavailable", "overloaded_error", "Too many tokens per second"],
        ] as const) {
            const url = await peer(anthropicError(status, type, message));
            expect([status, message, await reported(url)]).toEqual([
                status,
                message,
                "provider_unavailable",
            ]);
        }
        // A size by the status alone, beside a page's name that speaks of a throttle.
        const large = await peer(
            anthropicError(
                "413 Request Entity Too Large",
                "invalid_request_error",
                "See the page on rate limits.",
            ),
        );
        expect(await reported(large)).toBe("model_failed");
    });

    // The provider ends the answer itself, so its end was seen, and it is neither whole nor cut.
    it("reports a refusal as model_failed", async () => {
        const url = await peer((socket) =>
            socket.end(http200("text/event-stream") + events("I cannot", "refusal").join("")),
        );
        expect(await reported(url)).toBe("model_failed");
    });
});

describe("the capture executor at an endpoint it does not reach", () => {
    it("reports a refused connection as provider_unavailable", async () => {
        const closed = net.createServer();
        await new Promise<void>((resolve) => closed.listen(0, "127.0.0.1", resolve));
        const port = (closed.address() as net.AddressInfo).port;
        await new Promise((resolve) => closed.close(resolve));
        expect(await reported(`http://127.0.0.1:${port}`)).toBe("provider_unavailable");
    });

    it("reports a peer that closes before any byte as provider_unavailable", async () => {
        const url = await peer((socket) => socket.destroy());
        expect(await reported(url)).toBe("provider_unavailable");
    });

    // The adapter's own request can end the call as well, whose time limit is the same.
    it("reports a peer that sends no byte inside the time limit as provider_unavailable", async () => {
        const { word, dropped } = await held("");
        expect(word).toBe("provider_unavailable");
        await dropped;
    });

    it("reports a gateway's 502 as provider_unavailable", async () => {
        const url = await peer((socket) =>
            socket.end(
                "HTTP/1.1 502 Bad Gateway\r\ncontent-type: text/html\r\nconnection: close\r\n\r\n<html>bad gateway</html>",
            ),
        );
        expect(await reported(url)).toBe("provider_unavailable");
    });

    it("reports a throttled call as provider_unavailable", async () => {
        const url = await peer(
            anthropicError("429 Too Many Requests", "rate_limit_error", "Rate limited."),
        );
        expect(await reported(url)).toBe("provider_unavailable");
    });
});

// Each of these faults is the endpoint's or the way's to it, and none shows a failed answer of the model's,
// so each belongs to `provider_unavailable`, which the daemon does not count against the statement.
describe("the capture executor at an endpoint whose answer is ended, held or replaced", () => {
    // The connection goes inside a chunk's framing, once the executor has the first text, so the read of the body
    // fails.
    it("reports a stream cut behind its first text as provider_unavailable", async () => {
        let cut = () => {};
        const url = await peer((socket) => {
            const first = events(CUT_ANSWER).slice(0, 3).join("");
            cut = () => socket.destroy();
            socket.write(
                `HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n${Buffer.byteLength(first).toString(16)}\r\n${first}\r\n`,
            );
        });
        const word = await reported(url, "anthropic", undefined, () => cut());
        expect(word).toBe("provider_unavailable");
    });

    it("reports a stream that ends with no stop event as provider_unavailable", async () => {
        const url = await peer((socket) =>
            socket.end(http200("text/event-stream") + events(CUT_ANSWER).slice(0, 3).join("")),
        );
        expect(await reported(url)).toBe("provider_unavailable");
    });

    // The provider has given its stop reason, and the event that closes the message does not come.
    it("reports a stream cut behind the stop reason of a whole or cut answer as provider_unavailable", async () => {
        for (const stop of ["end_turn", "max_tokens"]) {
            const url = await peer((socket) =>
                socket.end(
                    http200("text/event-stream") + events(CUT_ANSWER, stop).slice(0, 5).join(""),
                ),
            );
            expect([stop, await reported(url)]).toEqual([stop, "provider_unavailable"]);
        }
    });

    // The provider's own report that it failed: a failed response, or an `error` event, whose error stands in it or is
    // it. pi-ai puts the error's code ahead of its text, and its Codex adapter keeps the text alone.
    it("reports a response that the provider ends as failed by its error's code", async () => {
        for (const [code, message, word] of [
            ["server_error", "The model did not answer.", "provider_unavailable"],
            ["server_error", "Monthly token limit exceeded", "provider_unavailable"],
            ["usage_not_included", "Too many tokens", "provider_unavailable"],
            [
                "rate_limit_exceeded",
                "Too many tokens: usage this minute exceeds the limit of 6000.",
                "provider_unavailable",
            ],
            ["insufficient_quota", "Token limit exceeded", "provider_unavailable"],
            ["invalid_prompt", "The model did not answer.", "model_failed"],
            ["context_length_exceeded", "The model did not answer.", "model_failed"],
            [
                "context_length_exceeded",
                "Your input exceeds the context window of this model.",
                "model_failed",
            ],
        ]) {
            const failed = {
                type: "response.failed",
                response: { id: "resp_1", status: "failed", error: { code, message } },
            };
            const flat = { type: "error", code, message };
            const nested = { type: "error", error: { code, message } };
            for (const [adapter, end] of [
                ["responses", failed],
                ["responses", flat],
                ["codex", failed],
                ["codex", flat],
                ["codex", nested],
            ] as const) {
                const url = await peer((socket) =>
                    socket.end(`${http200("text/event-stream")}data: ${JSON.stringify(end)}\n\n`),
                );
                expect([adapter, end, await reported(url, adapter)]).toEqual([adapter, end, word]);
            }
        }
    });

    // The Responses adapter's SDK throws the text of an `error` event that holds its error inside, or that has an
    // `event:` line, and the code is lost with it.
    it("reports a refused prompt as provider_unavailable where the SDK drops its code", async () => {
        const error = { code: "invalid_prompt", message: "The model did not answer." };
        for (const frame of [
            `data: ${JSON.stringify({ type: "error", error })}\n\n`,
            `event: error\ndata: ${JSON.stringify({ type: "error", ...error })}\n\n`,
        ]) {
            const url = await peer((socket) => socket.end(http200("text/event-stream") + frame));
            expect([frame, await reported(url, "responses")]).toEqual([
                frame,
                "provider_unavailable",
            ]);
        }
    });

    it("reports a proxy's page in the stream's place as provider_unavailable", async () => {
        const url = await peer((socket) =>
            socket.end(`${http200("text/html")}<html><body>Sign in to the network</body></html>`),
        );
        expect(await reported(url)).toBe("provider_unavailable");
    });

    it("reports a 400 that names an expired credential as provider_unavailable", async () => {
        const url = await peer(
            anthropicError(
                "400 Bad Request",
                "invalid_request_error",
                "The security token included in the request is expired",
            ),
        );
        expect(await reported(url)).toBe("provider_unavailable");
    });

    // The account's fault: Anthropic answers an account with no credit so, whatever the request holds.
    it("reports an account with no credit as provider_unavailable", async () => {
        const url = await peer(
            anthropicError(
                "400 Bad Request",
                "invalid_request_error",
                "Your credit balance is too low to access the Anthropic API. Please go to Plans & Billing to upgrade or purchase credits.",
            ),
        );
        expect(await reported(url)).toBe("provider_unavailable");
    });

    it("ends a stream that stalls behind its headers or its first text at the call's time limit", async () => {
        const headers = http200("text/event-stream");
        const silent = await held(headers);
        expect(silent.word).toBe("provider_unavailable");
        await silent.dropped;
        let texts = 0;
        const begun = await held(
            headers + events(CUT_ANSWER).slice(0, 3).join(""),
            "anthropic",
            () => {
                texts += 1;
            },
        );
        expect([texts, begun.word]).toEqual([1, "provider_unavailable"]);
        await begun.dropped;
    });
});

/** A Bedrock error answer: the status line, the error type header and the service's message. */
function bedrockError(status: string, type: string, message: string): Fault {
    const body = JSON.stringify({ message });
    return (socket) =>
        socket.end(
            `HTTP/1.1 ${status}\r\ncontent-type: application/json\r\nx-amzn-errortype: ${type}\r\nx-amzn-requestid: 1\r\ncontent-length: ${Buffer.byteLength(body)}\r\nconnection: close\r\n\r\n${body}`,
        );
}

/** One event of a Bedrock stream in the framing of `application/vnd.amazon.eventstream`. */
function bedrockEvent(type: string, body: unknown): Buffer {
    const header = (name: string, value: string) => {
        const length = Buffer.alloc(2);
        length.writeUInt16BE(value.length);
        // 7 is the type of a string value.
        return Buffer.concat([
            Buffer.from([name.length]),
            Buffer.from(name),
            Buffer.from([7]),
            length,
            Buffer.from(value),
        ]);
    };
    const headers = Buffer.concat([
        header(":message-type", "event"),
        header(":event-type", type),
        header(":content-type", "application/json"),
    ]);
    const payload = Buffer.from(JSON.stringify(body));
    const frame = Buffer.alloc(12 + headers.length + payload.length + 4);
    frame.writeUInt32BE(frame.length, 0);
    frame.writeUInt32BE(headers.length, 4);
    frame.writeUInt32BE(crc32(frame.subarray(0, 8)), 8);
    headers.copy(frame, 12);
    payload.copy(frame, 12 + headers.length);
    frame.writeUInt32BE(crc32(frame.subarray(0, -4)), frame.length - 4);
    return frame;
}

/** A whole Bedrock stream that answers `text` and stops with `stop`. */
function bedrockAnswer(text: string, stop: string): Fault {
    return (socket) => {
        socket.write(
            "HTTP/1.1 200 OK\r\ncontent-type: application/vnd.amazon.eventstream\r\nx-amzn-requestid: 1\r\nconnection: close\r\n\r\n",
        );
        socket.end(
            Buffer.concat([
                bedrockEvent("messageStart", { role: "assistant" }),
                bedrockEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text } }),
                bedrockEvent("contentBlockStop", { contentBlockIndex: 0 }),
                bedrockEvent("messageStop", { stopReason: stop }),
            ]),
        );
    };
}

describe("the capture executor over the Bedrock adapter", () => {
    it("returns a whole answer, and reports a refusal as model_failed", async () => {
        const whole = await peer(bedrockAnswer('{"ok":true}', "end_turn"));
        expect(await reported(whole, "bedrock")).toBe('output {"ok":true}');
        const refused = await peer(bedrockAnswer("I cannot", "refusal"));
        expect(await reported(refused, "bedrock")).toBe("model_failed");
    });

    it("reports a throttled call as provider_unavailable", async () => {
        const url = await peer(
            bedrockError(
                "429 Too Many Requests",
                "ThrottlingException",
                "Too many requests, please wait before trying again.",
            ),
        );
        expect(await reported(url, "bedrock")).toBe("provider_unavailable");
    });

    it("reports a 503 as provider_unavailable", async () => {
        const url = await peer(
            bedrockError(
                "503 Service Unavailable",
                "ServiceUnavailableException",
                "The service is not available.",
            ),
        );
        expect(await reported(url, "bedrock")).toBe("provider_unavailable");
    });

    // The credential's fault, the commonest of a session credential, and none of the model's.
    it("reports an expired security token as provider_unavailable", async () => {
        const url = await peer(
            bedrockError(
                "403 Forbidden",
                "ExpiredTokenException",
                "The security token included in the request is expired",
            ),
        );
        expect(await reported(url, "bedrock")).toBe("provider_unavailable");
    });

    // Bun's `node:http` keeps the AWS SDK's connection open at an abort behind the headers, where Node closes it,
    // so this case holds the call's end alone.
    it("ends an event stream that stalls behind its headers at the call's time limit", async () => {
        const headers =
            "HTTP/1.1 200 OK\r\ncontent-type: application/vnd.amazon.eventstream\r\nx-amzn-requestid: 1\r\ntransfer-encoding: chunked\r\n\r\n";
        expect((await held(headers, "bedrock")).word).toBe("provider_unavailable");
    });
});

describe("the capture pump behind an executor that never ends", () => {
    // The pump bounds an executor at the work's time limit and 30 s of grace. The call it ends showed no
    // answer of the model's.
    it("reports the call its own bound ended as provider_unavailable", async () => {
        const submitted: Array<Record<string, unknown>> = [];
        const replies = [
            {
                state: "work",
                lease: "a".repeat(32),
                model: "custom/model",
                system: "Extract facts.",
                prompt: "A fact.",
                max_output_tokens: 8192,
                max_output_bytes: 131072,
                max_duration_ms: 20,
            },
            { state: "pending" },
        ];
        let started = 0;
        let running: AbortSignal | undefined;
        await flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const sent = body as Record<string, unknown>;
                    if (sent.method === "memory.capture.submit") submitted.push(sent);
                    return replies.shift();
                },
            },
            { sessionId: "s", projectRoot: "/project", model: "custom/model" },
            (_work, signal) => {
                started = performance.now();
                running = signal;
                return new Promise(() => {});
            },
        ).catch(() => {});
        const took = performance.now() - started;
        expect(submitted).toMatchObject([{ lease: "a".repeat(32), error: "provider_unavailable" }]);
        expect(running?.aborted).toBe(true);
        expect(took).toBeGreaterThan(29_000);
        expect(took).toBeLessThan(35_000);
    }, 45_000);
});
