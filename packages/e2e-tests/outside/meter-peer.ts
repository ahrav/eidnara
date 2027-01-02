/**
 * The meter of the outside seat h701: a scripted Bedrock peer that writes down each request that reached it, whole or
 * cut, with the millisecond at which its client closed the connection, and that can answer a request with a fault of a
 * day: a refusal, an answer without a count, an answer kept back in its middle, or an answer cut in its middle.
 *
 * It is the repository's `BedrockPeer` with listeners of its own: the request is read, signed and answered by the
 * peer's own `handle`, and only the delivery of the answer is this file's.
 */

import { createServer as createHttp2Server, type ServerHttp2Stream } from "node:http2";
import type { Caller } from "../src/bedrock-peer/answers";
import { encodeEvent } from "../src/bedrock-peer/eventstream";
import { BedrockPeer, type CapturedBedrockRequest } from "../src/bedrock-peer/server";

export type Fault =
    | { kind: "ok" }
    /** The provider refuses: a status with Bedrock's error type. */
    | { kind: "status"; status: number; type: string; message: string }
    /** The whole answer, and no metadata event behind it: a provider that gives no count. */
    | { kind: "no_usage" }
    /** The answer begins (its first two events), then waits for `release`, then ends whole. */
    | { kind: "hold"; release: Promise<void> }
    /** The answer begins, and the peer ends the connection in its middle. */
    | { kind: "cut" }
    /** The answer begins and goes on with a few words every `everyMs`, until `release` or the client's end. */
    | { kind: "drip"; everyMs: number; release: Promise<void> };

export interface MeterLine {
    n: number;
    peer: string;
    /** Milliseconds since the meter's zero at which the request was read whole. */
    t_in: number;
    transport: "http1" | "h2";
    caller: Caller | undefined;
    model: string | undefined;
    status: number;
    fault: string;
    /** The mark of the case whose session the request's body names. */
    mark: string | undefined;
    request_bytes: number;
    /** The count that the peer's answer carried, or `null` where it carried none. */
    reported: { input: number; output: number } | null;
    /** `whole`: every byte of the answer was written. `cut_by_peer`. `closed_by_client`: the client ended first. */
    delivered: "pending" | "whole" | "cut_by_peer" | "closed_by_client";
    t_first_byte?: number;
    t_done?: number;
    /** When the client ended the stream or the connection, where it did so ahead of the answer's end. */
    t_client_close?: number;
    /** When a held answer was let go. */
    t_release?: number;
    /** How many pieces a trickling answer wrote behind its beginning. */
    drips?: number;
    user_agent: string;
    /** The whole user agent and the names of the request's headers: what a provider's own records could tell requests apart by. */
    user_agent_whole?: string;
    header_names?: string[];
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

/** The byte slices of the event stream's messages, by each prelude's total length. */
function messagesOf(body: Buffer): Buffer[] {
    const parts: Buffer[] = [];
    for (let at = 0; at + 4 <= body.length; ) {
        const total = body.readUInt32BE(at);
        if (total < 16 || at + total > body.length) break;
        parts.push(body.subarray(at, at + total));
        at += total;
    }
    return parts;
}

const flat = (headers: Record<string, unknown>): Record<string, string> => {
    const out: Record<string, string> = {};
    for (const [name, value] of Object.entries(headers)) {
        if (value === undefined) continue;
        out[name.toLowerCase()] = Array.isArray(value) ? value.join(",") : String(value);
    }
    return out;
};

/** What ends a delivery: bytes to write, and how the stream ends. */
interface Sink {
    head(status: number, headers: Record<string, string>): void;
    write(bytes: Buffer): void;
    end(): void;
    destroy(): void;
    /** Settles when the client ends the stream ahead of `end`. */
    closed: Promise<void>;
    isClosed(): boolean;
}

export class MeterPeer extends BedrockPeer {
    readonly lines: MeterLine[] = [];
    /** What a request is answered with. `undefined` is the whole scripted answer. */
    plan: ((line: MeterLine, capture: CapturedBedrockRequest) => Fault | undefined) | undefined;
    /** Hears each line as it changes. */
    onLine: ((line: MeterLine) => void) | undefined;
    label = "peer";
    /** A count of the day's own for a request, with the two cache counts: it stands in the place of the peer's. */
    usageFor:
        | ((line: MeterLine) => { input: number; output: number; cacheRead: number; cacheWrite: number } | undefined)
        | undefined;
    /** Reports the request's bytes by four as the input of a call that is not the conversation's, and 100 and the line's number as its output. */
    countsBySize = false;
    zero = Date.now();
    /** The usage that the peer reports for a caller other than the conversation, in the place of 10 and 10. */
    private servers: { close(cb: () => void): void }[] = [];

    private now(): number {
        return Date.now() - this.zero;
    }

    override async start(): Promise<void> {
        // Bun's `node:http` tells a server nothing of a client that closes in the middle of an answer; `Bun.serve` does.
        const served = Bun.serve({
            port: 0,
            hostname: "127.0.0.1",
            idleTimeout: 0,
            fetch: async (req) => {
                const body = Buffer.from(await req.arrayBuffer());
                const url = new URL(req.url);
                let isClosed = false;
                let markClosed: () => void = () => undefined;
                const closed = new Promise<void>((resolve) => {
                    markClosed = () => {
                        isClosed = true;
                        resolve();
                    };
                });
                req.signal.addEventListener("abort", () => markClosed());
                let controller: ReadableStreamDefaultController<Uint8Array> | undefined;
                const stream = new ReadableStream<Uint8Array>({
                    start(begun) {
                        controller = begun;
                    },
                    cancel() {
                        markClosed();
                    },
                });
                let head: (value: { status: number; headers: Record<string, string> }) => void = () => undefined;
                const headed = new Promise<{ status: number; headers: Record<string, string> }>((resolve) => {
                    head = resolve;
                });
                const headers: Record<string, string> = {};
                req.headers.forEach((value, name) => {
                    headers[name.toLowerCase()] = value;
                });
                void this.deliver(
                    "http1",
                    { method: req.method, path: `${url.pathname}${url.search}`, headers, body },
                    {
                        head: (status, replyHeaders) => head({ status, headers: replyHeaders }),
                        write: (bytes) => {
                            try {
                                controller?.enqueue(bytes);
                            } catch {
                                markClosed();
                            }
                        },
                        end: () => {
                            try {
                                controller?.close();
                            } catch {
                                markClosed();
                            }
                        },
                        destroy: () => {
                            try {
                                controller?.error(new Error("the peer cut the answer"));
                            } catch {
                                markClosed();
                            }
                        },
                        closed,
                        isClosed: () => isClosed,
                    },
                );
                const answer = await headed;
                return new Response(stream, { status: answer.status, headers: answer.headers });
            },
        });
        const http1 = {
            address: () => ({ port: served.port }),
            listen: (_port: number, _host: string, done: () => void) => done(),
            close: (done: () => void) => {
                void served.stop(true).then(done, done);
            },
            closeAllConnections: () => undefined,
        };
        const h2 = createHttp2Server();
        h2.on("stream", (stream: ServerHttp2Stream, headers) => {
            const chunks: Buffer[] = [];
            let isClosed = false;
            const closed = new Promise<void>((resolve) =>
                stream.on("close", () => {
                    isClosed = true;
                    resolve();
                }),
            );
            stream.on("error", () => undefined);
            stream.on("data", (chunk: Buffer) => chunks.push(chunk));
            stream.on("end", () => {
                const headersFlat = flat(headers as Record<string, unknown>);
                headersFlat.host = headersFlat[":authority"] ?? "";
                void this.deliver(
                    "h2",
                    {
                        method: headersFlat[":method"] ?? "",
                        path: headersFlat[":path"] ?? "",
                        headers: headersFlat,
                        body: Buffer.concat(chunks),
                    },
                    {
                        head: (status, replyHeaders) =>
                            stream.respond({ ":status": status, ...replyHeaders }),
                        write: (bytes) => void stream.write(bytes),
                        end: () => void stream.end(),
                        destroy: () => void stream.close(2),
                        closed,
                        isClosed: () => isClosed || stream.destroyed,
                    },
                );
            });
        });
        // The getters of the peer read these two.
        (this as unknown as { http1: unknown }).http1 = http1;
        (this as unknown as { h2: unknown }).h2 = h2;
        this.servers = [http1, h2];
        await Promise.all(
            [http1, h2].map(
                (server) =>
                    new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve())),
            ),
        );
    }

    private async deliver(transport: "http1" | "h2", received: Received, sink: Sink): Promise<void> {
        const { reply, capture } = (
            this as unknown as {
                handle(
                    transport: string,
                    received: Received,
                ): { reply: Reply; capture: CapturedBedrockRequest };
            }
        ).handle(transport, received);
        const text = received.body.toString("utf8");
        const line: MeterLine = {
            n: this.lines.length + 1,
            peer: this.label,
            t_in: this.now(),
            transport,
            caller: capture.caller,
            model: capture.modelId,
            status: reply.status,
            fault: "ok",
            mark: /h701case([A-Za-z0-9]+)x/.exec(text)?.[1],
            request_bytes: received.body.length,
            reported: null,
            delivered: "pending",
            user_agent: capture.userAgent.slice(0, 60),
            user_agent_whole: capture.userAgent,
            header_names: capture.headerNames,
        };
        this.lines.push(line);
        const tell = () => this.onLine?.(line);
        const fault: Fault =
            (reply.status === 200 ? this.plan?.(line, capture) : undefined) ?? { kind: "ok" };
        line.fault = reply.status === 200 ? fault.kind : `peer_${reply.status}`;
        const finish = (how: MeterLine["delivered"]) => {
            line.delivered = how;
            if (how === "whole") line.t_done = this.now();
            else if (how === "closed_by_client") line.t_client_close = this.now();
            else line.t_done = this.now();
            tell();
        };
        if (sink.isClosed()) return finish("closed_by_client");
        if (fault.kind === "status") {
            line.status = fault.status;
            capture.status = fault.status;
            sink.head(fault.status, {
                "content-type": "application/json",
                "x-amzn-errortype": fault.type,
            });
            sink.write(Buffer.from(JSON.stringify({ message: fault.message })));
            sink.end();
            return finish("whole");
        }
        if (reply.status !== 200) {
            sink.head(reply.status, reply.headers);
            sink.write(reply.body);
            sink.end();
            return finish("whole");
        }
        const parts = messagesOf(reply.body);
        const isOwn = capture.caller === "conversation";
        const usage = isOwn || !this.countsBySize
            ? { input: isOwn ? this.conversationInputTokens : 10, output: 10 }
            : { input: Math.ceil(received.body.length / 4), output: 100 + line.n };
        if (!isOwn && this.countsBySize)
            parts[parts.length - 1] = encodeEvent("metadata", {
                usage: { inputTokens: usage.input, outputTokens: usage.output, totalTokens: usage.input + usage.output },
                metrics: { latencyMs: 1 },
            });
        const own = this.usageFor?.(line);
        if (own) {
            usage.input = own.input;
            usage.output = own.output;
            parts[parts.length - 1] = encodeEvent("metadata", {
                usage: {
                    inputTokens: own.input,
                    outputTokens: own.output,
                    totalTokens: own.input + own.output + own.cacheRead + own.cacheWrite,
                    cacheReadInputTokens: own.cacheRead,
                    cacheWriteInputTokens: own.cacheWrite,
                },
                metrics: { latencyMs: 1 },
            });
        }
        sink.head(200, reply.headers);
        line.t_first_byte = this.now();
        if (fault.kind === "ok") {
            line.reported = usage;
            for (const part of parts) sink.write(part);
            sink.end();
            return finish("whole");
        }
        if (fault.kind === "no_usage") {
            for (const part of parts.slice(0, -1)) sink.write(part);
            sink.end();
            return finish("whole");
        }
        // The answer begins: the message's start and its text. Its stop and its count wait.
        for (const part of parts.slice(0, 2)) sink.write(part);
        tell();
        if (fault.kind === "cut") {
            await new Promise((resolve) => setTimeout(resolve, 50));
            sink.destroy();
            return finish("cut_by_peer");
        }
        let isReleased = false;
        const drip =
            fault.kind === "drip"
                ? setInterval(() => {
                      if (sink.isClosed()) return;
                      sink.write(encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: " and more" } }));
                      line.drips = (line.drips ?? 0) + 1;
                  }, fault.everyMs)
                : undefined;
        await Promise.race([
            fault.release.then(() => {
                isReleased = true;
            }),
            sink.closed,
        ]);
        if (drip) clearInterval(drip);
        if (!isReleased || sink.isClosed()) return finish("closed_by_client");
        line.t_release = this.now();
        line.reported = usage;
        for (const part of parts.slice(2)) sink.write(part);
        sink.end();
        // A client that went while the rest was written is told by the close.
        await Promise.race([sink.closed, new Promise((resolve) => setTimeout(resolve, 200))]);
        return finish("whole");
    }

    override async stop(): Promise<void> {
        for (const server of this.servers)
            (server as unknown as { closeAllConnections?(): void }).closeAllConnections?.();
        await Promise.all(
            this.servers.map(
                (server) =>
                    new Promise<void>((resolve) => {
                        const timer = setTimeout(resolve, 2_000);
                        server.close(() => {
                            clearTimeout(timer);
                            resolve();
                        });
                    }),
            ),
        );
    }
}
