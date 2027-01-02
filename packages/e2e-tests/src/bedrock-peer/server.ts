import {
    createServer as createHttp1Server,
    type IncomingHttpHeaders,
    type IncomingMessage,
    type Server,
    type ServerResponse,
} from "node:http";
import {
    createServer as createHttp2Server,
    type IncomingHttpHeaders as Http2Headers,
    type Http2Server,
    type ServerHttp2Stream,
} from "node:http2";
import { createServer as createHttpsServer } from "node:https";
import type { AddressInfo } from "node:net";
import {
    answer,
    type Caller,
    type ConverseRequest,
    callerOf,
    type ScriptedCapture,
} from "./answers";
import { encodeEvent, textEvents, toolUseEvents } from "./eventstream";
import { type BedrockCredentials, parseAuthorization, verifySigned } from "./sigv4";

export type { BedrockCredentials } from "./sigv4";

export interface CapturedBedrockRequest {
    transport: "http1" | "h2";
    method: string;
    path: string;
    modelId: string | undefined;
    caller: Caller | undefined;
    accessKeyId: string | undefined;
    signatureValid: boolean;
    sessionToken: string | undefined;
    headerNames: string[];
    userAgent: string;
    status: number;
    system: string;
    /** `system` as the request sent it, with its cache points. */
    systemBlocks: readonly unknown[];
    /** The names of the tools that the request itself defines, so none of the provider's own (`systemTool`). */
    toolNames: readonly string[];
    /** The tool results in the last message by the calls that they answer. `request` holds none of their texts. */
    toolResults: readonly ToolResult[];
    /** Its first 4,000 characters. `request` has all of it. */
    lastUser: string;
    request: ConverseRequest | undefined;
    /** The input tokens that the answer reported. */
    inputTokens: number;
}

export interface ToolResult {
    readonly id: string | undefined;
    readonly text: string;
}

/** An answer of the model that calls a tool and says nothing. */
export interface ToolCall {
    readonly id: string;
    readonly tool: string;
    readonly input: Record<string, unknown>;
}

interface Received {
    method: string;
    path: string;
    headers: Record<string, string>;
    body: Buffer;
}

interface Reply {
    status: number;
    headers: Record<string, string>;
    body: Buffer;
}

/** The peer knows every model id but this one, and refuses it in Bedrock's words. */
export const UNKNOWN_MODEL = "no-such-model-v1:0";

const ROUTE = /^\/model\/([^/]+)\/converse-stream$/;

function flatHeaders(headers: IncomingHttpHeaders | Http2Headers): Record<string, string> {
    const flat: Record<string, string> = {};
    for (const [name, value] of Object.entries(headers)) {
        if (value === undefined) continue;
        flat[name.toLowerCase()] = Array.isArray(value) ? value.join(",") : String(value);
    }
    return flat;
}

function converseText(body: unknown): ConverseRequest {
    const record = (body ?? {}) as {
        system?: Array<{ text?: unknown }>;
        messages?: Array<{ role?: unknown; content?: Array<{ text?: unknown }> }>;
    };
    const text = (blocks: Array<{ text?: unknown }> | undefined): string =>
        (blocks ?? [])
            .map((block) => (typeof block.text === "string" ? block.text : ""))
            .filter((part) => part.length > 0)
            .join("\n");
    const messages = record.messages ?? [];
    const lastUser = [...messages].reverse().find((message) => message.role === "user");
    return {
        system: text(record.system),
        messages: messages.map((message) => text(message.content)).join("\n"),
        lastUser: text(lastUser?.content),
    };
}

function toolResultTexts(body: {
    messages?: {
        content?: { toolResult?: { toolUseId?: string; content?: { text?: string }[] } }[];
    }[];
}): ToolResult[] {
    const blocks = body.messages?.at(-1)?.content ?? [];
    return blocks.flatMap(({ toolResult }) => {
        const text = (toolResult?.content ?? []).map(({ text }) => text ?? "").join("\n");
        return toolResult ? [{ id: toolResult.toolUseId, text }] : [];
    });
}

const errorReply = (status: number, type: string, message: string): Reply => ({
    status,
    headers: { "content-type": "application/json", "x-amzn-errortype": type },
    body: Buffer.from(JSON.stringify({ message })),
});

export class BedrockPeer {
    readonly requests: CapturedBedrockRequest[] = [];
    /** `conversationInputTokens` is the input usage a conversation answer reports, so a scenario can raise context pressure. */
    conversationInputTokens = 10;
    /** A conversation answer reports a token for each four bytes of its request, in place of that number. */
    countsBytes = false;
    /** What a memory capture answers with, in place of `CAPTURED_FACT`. */
    captures: readonly ScriptedCapture[] | undefined;
    /** What a test answers in place of the script, or `undefined` where the script holds. */
    says: ((caller: Caller, request: ConverseRequest) => string | ToolCall | undefined) | undefined;
    /** Keeps back the answer to a request until what it returns has settled. */
    holds: ((captured: CapturedBedrockRequest) => Promise<void> | undefined) | undefined;
    private http1: Server | undefined;
    private h2: Http2Server | undefined;
    private https: Server | undefined;

    constructor(readonly credentials: BedrockCredentials) {}

    get http1Url(): string {
        return `http://127.0.0.1:${(this.http1?.address() as AddressInfo).port}`;
    }

    get h2Url(): string {
        return `http://127.0.0.1:${(this.h2?.address() as AddressInfo).port}`;
    }

    async start(): Promise<void> {
        this.http1 = createHttp1Server(this.serveHttp1);
        this.h2 = createHttp2Server();
        this.h2.on("stream", (stream: ServerHttp2Stream, headers: Http2Headers) => {
            const chunks: Buffer[] = [];
            stream.on("data", (chunk: Buffer) => chunks.push(chunk));
            // A caller that ends while its answer is kept back resets the stream.
            stream.on("error", () => undefined);
            stream.on("end", async () => {
                const flat = flatHeaders(headers);
                flat.host = flat[":authority"] ?? "";
                const reply = await this.reply("h2", {
                    method: flat[":method"] ?? "",
                    path: flat[":path"] ?? "",
                    headers: flat,
                    body: Buffer.concat(chunks),
                });
                if (stream.destroyed) return;
                stream.respond({ ":status": reply.status, ...reply.headers });
                stream.end(reply.body);
            });
        });
        await Promise.all(
            [this.http1, this.h2].map(
                (server) =>
                    new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve())),
            ),
        );
    }

    private readonly serveHttp1 = (req: IncomingMessage, res: ServerResponse): void => {
        const chunks: Buffer[] = [];
        req.on("data", (chunk: Buffer) => chunks.push(chunk));
        req.on("end", async () => {
            const reply = await this.reply("http1", {
                method: req.method ?? "",
                path: req.url ?? "",
                headers: flatHeaders(req.headers),
                body: Buffer.concat(chunks),
            });
            if (res.destroyed) return;
            res.writeHead(reply.status, reply.headers);
            res.end(reply.body);
        });
    };

    /** Serves HTTP/1.1 over TLS as well, as the host that `identity` names, and returns the port. */
    async startTls(identity: { key: string; cert: string }): Promise<number> {
        const server = createHttpsServer(identity, this.serveHttp1);
        this.https = server;
        await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
        return (server.address() as AddressInfo).port;
    }

    async stop(): Promise<void> {
        this.http1?.closeAllConnections();
        this.https?.closeAllConnections();
        await Promise.all(
            [this.http1, this.h2, this.https].map(
                (server) =>
                    new Promise<void>((resolve) =>
                        server ? server.close(() => resolve()) : resolve(),
                    ),
            ),
        );
    }

    callers(): Caller[] {
        return this.requests.flatMap((request) =>
            request.status === 200 && request.caller ? [request.caller] : [],
        );
    }

    private async reply(transport: "http1" | "h2", received: Received): Promise<Reply> {
        const { reply, capture } = this.handle(transport, received);
        await this.holds?.(capture);
        return reply;
    }

    private handle(
        transport: "http1" | "h2",
        received: Received,
    ): { reply: Reply; capture: CapturedBedrockRequest } {
        const route = ROUTE.exec(received.path.split("?", 1)[0] as string);
        const authorization = parseAuthorization(received.headers.authorization);
        const signatureValid =
            authorization !== undefined && verifySigned(received, authorization, this.credentials);
        let modelId: string | undefined;
        try {
            modelId = route ? decodeURIComponent(route[1] as string) : undefined;
        } catch {
            modelId = undefined;
        }
        const capture: CapturedBedrockRequest = {
            transport,
            method: received.method,
            path: received.path,
            modelId,
            caller: undefined,
            accessKeyId: authorization?.accessKeyId,
            signatureValid,
            sessionToken: received.headers["x-amz-security-token"],
            headerNames: Object.keys(received.headers).sort(),
            userAgent: received.headers["user-agent"] ?? "",
            status: 0,
            system: "",
            systemBlocks: [],
            toolNames: [],
            toolResults: [],
            lastUser: "",
            request: undefined,
            inputTokens: 0,
        };
        this.requests.push(capture);
        const reply = ((): Reply => {
            if (!route || modelId === undefined || received.method !== "POST") {
                return errorReply(404, "UnknownOperationException", "unknown operation");
            }
            if (!signatureValid) {
                return errorReply(403, "InvalidSignatureException", "signature mismatch");
            }
            if (modelId === UNKNOWN_MODEL) {
                return errorReply(
                    400,
                    "ValidationException",
                    "The provided model identifier is invalid.",
                );
            }
            let request: ConverseRequest;
            try {
                const body = JSON.parse(received.body.toString("utf8"));
                request = converseText(body);
                capture.systemBlocks = body?.system ?? [];
                capture.toolNames = (body?.toolConfig?.tools ?? []).flatMap(
                    (tool: { toolSpec?: { name: string } }) => tool.toolSpec?.name ?? [],
                );
                capture.toolResults = toolResultTexts(body);
            } catch {
                return errorReply(400, "ValidationException", "malformed body");
            }
            capture.caller = callerOf(request);
            capture.system = request.system;
            capture.lastUser = request.lastUser.slice(0, 4_000);
            capture.request = request;
            const text =
                this.says?.(capture.caller, request) ??
                answer(capture.caller, request, this.captures);
            const ofConversation = this.countsBytes
                ? Math.ceil(received.body.length / 4)
                : this.conversationInputTokens;
            const inputTokens = capture.caller === "conversation" ? ofConversation : 10;
            capture.inputTokens = inputTokens;
            return streamReply(text, {
                inputTokens,
                outputTokens: 10,
                totalTokens: inputTokens + 10,
            });
        })();
        capture.status = reply.status;
        return { reply, capture };
    }
}

interface Usage {
    inputTokens: number;
    outputTokens: number;
    totalTokens: number;
}

function streamReply(said: string | ToolCall, usage: Usage): Reply {
    const events =
        typeof said === "string" ? textEvents(said) : toolUseEvents(said.id, said.tool, said.input);
    return {
        status: 200,
        headers: { "content-type": "application/vnd.amazon.eventstream" },
        body: Buffer.concat([
            ...events.map(([type, member]) => encodeEvent(type, member)),
            encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
        ]),
    };
}
