// What the capture executor tells the daemon when the endpoint of the extraction model is at fault.
//
// The executor's own rule (`memory-capture-native.ts`) is that provider status, auth and transport failures
// say nothing about the model's output, so they must not spend the daemon's model-failure allowance. The
// daemon erases a queued source at a model failure of its ninth dispatch
// (`crates/daemon/tests/capture_model_faults.rs`), so a transport fault reported as `model_failed` costs the
// user the statement they typed. Each test here runs the executor over pi-ai's own `anthropic-messages`
// provider against a local peer that ends, delays or corrupts its answer.
//
// Found by the outside seat `outside-attack-faults` (h96) of the portable memory interface campaign.
import { afterEach, describe, expect, it } from "bun:test";
import net from "node:net";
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
afterEach(async () => {
    for (const socket of sockets.splice(0)) socket.destroy();
    await Promise.all(
        servers.splice(0).map((server) => new Promise((resolve) => server.close(resolve))),
    );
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
            fault(socket);
        });
    });
    servers.push(server);
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    return `http://127.0.0.1:${(server.address() as net.AddressInfo).port}`;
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

/**
 * The word the executor reports for a call to `baseUrl`, the output where it reports none, or
 * `still running` where the call neither answers nor fails within its time limit and
 * `PAST_THE_LIMIT_MS`.
 */
/** The provider adapters of pi-ai the tests run the executor over. */
const ADAPTERS = {
    anthropic: {
        provider: "anthropic",
        api: "anthropic-messages",
        id: "m",
        auth: { ok: true, apiKey: "k", headers: {} },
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

async function reported(
    baseUrl: string,
    maxDurationMs = 2_000,
    adapter: keyof typeof ADAPTERS = "anthropic",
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
    const executor = piMemoryCaptureExecutor({
        modelRegistry: { find: () => model, getApiKeyAndHeaders: async () => auth },
    } as never);
    const caller = new AbortController();
    let watch: ReturnType<typeof setTimeout> | undefined;
    const running = new Promise<string>((resolve) => {
        watch = setTimeout(() => resolve("still running"), maxDurationMs + PAST_THE_LIMIT_MS);
    });
    const call = executor(
        {
            model: `${provider}/${id}`,
            system: "system",
            prompt: "source",
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs,
        },
        caller.signal,
    ).then(
        (output) => `output ${output.text}`,
        (error) => (error as { code?: string }).code ?? String(error),
    );
    try {
        return await Promise.race([call, running]);
    } finally {
        clearTimeout(watch);
        caller.abort();
    }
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

    it("reports a peer that sends no byte inside the time limit as provider_unavailable", async () => {
        const url = await peer(() => {});
        expect(await reported(url, 1_000)).toBe("provider_unavailable");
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

// Each of these faults is the endpoint's or the way's to it, and none shows an answer of the model's, so
// each belongs to `provider_unavailable`. The executor reports `model_failed`, which the daemon counts
// against the statement.
describe("the capture executor at an endpoint whose answer is ended, held or replaced", () => {
    it("reports a stream cut behind its first text as provider_unavailable", async () => {
        const url = await peer((socket) => {
            socket.write(http200("text/event-stream") + events(CUT_ANSWER).slice(0, 3).join(""));
            setTimeout(() => socket.destroy(), 30);
        });
        expect(await reported(url)).toBe("provider_unavailable");
    });

    it("reports a stream that ends with no stop event as provider_unavailable", async () => {
        const url = await peer((socket) =>
            socket.end(http200("text/event-stream") + events(CUT_ANSWER).slice(0, 3).join("")),
        );
        expect(await reported(url)).toBe("provider_unavailable");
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

    it("ends a stream that stalls behind its headers at the call's time limit", async () => {
        const url = await peer((socket) => socket.write(http200("text/event-stream")));
        expect(await reported(url, 1_000)).toBe("provider_unavailable");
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

describe("the capture executor over the Bedrock adapter", () => {
    it("reports a throttled call as provider_unavailable", async () => {
        const url = await peer(
            bedrockError(
                "429 Too Many Requests",
                "ThrottlingException",
                "Too many requests, please wait before trying again.",
            ),
        );
        expect(await reported(url, 2_000, "bedrock")).toBe("provider_unavailable");
    });

    it("reports a 503 as provider_unavailable", async () => {
        const url = await peer(
            bedrockError(
                "503 Service Unavailable",
                "ServiceUnavailableException",
                "The service is not available.",
            ),
        );
        expect(await reported(url, 2_000, "bedrock")).toBe("provider_unavailable");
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
        expect(await reported(url, 2_000, "bedrock")).toBe("provider_unavailable");
    });

    it("ends an event stream that stalls behind its headers at the call's time limit", async () => {
        const url = await peer((socket) =>
            socket.write(
                "HTTP/1.1 200 OK\r\ncontent-type: application/vnd.amazon.eventstream\r\nx-amzn-requestid: 1\r\ntransfer-encoding: chunked\r\n\r\n",
            ),
        );
        expect(await reported(url, 1_000, "bedrock")).toBe("provider_unavailable");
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
        await flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const sent = body as Record<string, unknown>;
                    if (sent.method === "memory.capture.submit") submitted.push(sent);
                    return replies.shift();
                },
            },
            { sessionId: "s", projectRoot: "/project", model: "custom/model" },
            () => new Promise(() => {}),
        ).catch(() => {});
        expect(submitted.map((sent) => sent.error)).toEqual(["provider_unavailable"]);
    }, 45_000);
});
