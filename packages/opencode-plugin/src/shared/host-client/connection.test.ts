import { afterEach, describe, expect, jest, test } from "bun:test";
import {
    ConnectionGeneration,
    type ConnectionGenerationOptions,
    type RequestTerminal,
    type ResponseMode,
} from "./connection";
import { Deadline } from "./deadline";
import { HostCallError, SocketTimeoutError } from "./errors";
import {
    type BoundedFrameProducer,
    type ByteBudget,
    CopyCounter,
    type DirectFrameBody,
    type FrameChannelCloseReason,
    type FrameChannelHandlers,
    type FrameChannelStats,
    type FrameProducerCursor,
    type FrameSendHooks,
    type FrameSendTicket,
    type OutboundFrame,
    type ProducerFrameHeader,
    ReceiveLease,
    type SetupFrameChannel,
} from "./frame-channel";
import { type EnvelopeHeader, FrameType, HEADER_LEN, MAX_CORRELATION } from "./protocol";

const CHANNEL = 7;
const EPOCH = 1;

/** Fills one fixed-size buffer; overflow is a test bug, not a contract under test. */
class ArrayCursor implements FrameProducerCursor {
    private cursor = 0;

    constructor(private readonly target: Uint8Array) {}

    get written(): number {
        return this.cursor;
    }

    get remaining(): number {
        return this.target.byteLength - this.cursor;
    }

    view(): Uint8Array {
        return this.target.subarray(this.cursor);
    }

    advance(bytes: number): void {
        if (bytes > this.remaining) throw new RangeError("fake cursor overflow");
        this.cursor += bytes;
    }

    write(bytes: Uint8Array): void {
        if (bytes.byteLength > this.remaining) throw new RangeError("fake cursor overflow");
        this.target.set(bytes, this.cursor);
        this.cursor += bytes.byteLength;
    }
}

/**
 * FakeChannel reproduces the `ShmFrameChannel` failure surface that
 * `ConnectionGeneration` must tolerate: publication is synchronous, `produce`
 * refuses over-budget frames, `sendControl` throws `ring_full`, `close()`
 * throws after reporting a quarantine, and an `onFrame` exception closes the
 * channel as `protocol_violation`.
 */
class FakeChannel implements SetupFrameChannel {
    readonly produced: ProducerFrameHeader[] = [];
    readonly controls: EnvelopeHeader[] = [];
    readonly closes: { reason: FrameChannelCloseReason; error: unknown }[] = [];
    closeCalls = 0;
    closed = false;
    sendControlError: unknown = null;
    /** Runs as a control frame is published, ahead of its return. */
    controlHook: (() => void) | null = null;
    closeError: unknown = null;
    produceErrorAfterPublish: unknown = null;
    /** While set, `produce` queues the body like a full ring and `publishDeferred` runs its fill later. */
    deferFill = false;
    /** While set, a frame waits for room, and leaves the queue when its request ends. */
    full = false;
    readonly deferred: DirectFrameBody[] = [];
    startHook: ((deadline: Deadline) => Promise<void>) | null = null;
    private readonly copies = new CopyCounter();
    private readonly leases = new Set<ReceiveLease>();

    constructor(
        readonly budget: ByteBudget,
        readonly handlers: FrameChannelHandlers,
    ) {}

    async start(deadline: Deadline): Promise<void> {
        await this.startHook?.(deadline);
    }

    beginFrames(): void {}

    produce(
        header: ProducerFrameHeader,
        body: DirectFrameBody,
        hooks?: FrameSendHooks,
    ): FrameSendTicket {
        if (this.closed) throw new HostCallError("not_sent", "fake channel closed");
        const reserved = HEADER_LEN + body.byteLength;
        if (this.budget.wouldExceed(reserved)) {
            throw new HostCallError(
                "not_sent",
                "aggregate connection memory cap would be exceeded",
                "memory_cap",
            );
        }
        if (this.full) return { cancel: () => true };
        if (this.deferFill) {
            this.deferred.push(body);
            return { cancel: () => false };
        }
        body.fill(new ArrayCursor(new Uint8Array(body.byteLength)));
        this.produced.push(header);
        hooks?.onPublish?.();
        if (this.produceErrorAfterPublish !== null) throw this.produceErrorAfterPublish;
        hooks?.onComplete?.();
        return { cancel: () => false };
    }

    publishDeferred(): void {
        for (const body of this.deferred.splice(0)) {
            body.fill(new ArrayCursor(new Uint8Array(body.byteLength)));
        }
    }

    reserve(): BoundedFrameProducer {
        throw new Error("reserve is not used by these tests");
    }

    send(_frame: OutboundFrame): FrameSendTicket {
        throw new Error("send is not used by these tests");
    }

    takesControl(): boolean {
        return !this.closed;
    }

    sendControl(header: EnvelopeHeader, hooks?: FrameSendHooks): void {
        if (this.closed) return;
        if (this.sendControlError !== null) throw this.sendControlError;
        this.controls.push(header);
        this.controlHook?.();
        hooks?.onComplete?.();
    }

    async flush(): Promise<void> {}

    close(): void {
        if (this.closed) return;
        this.closed = true;
        this.closeCalls++;
        if (this.closeError !== null) {
            this.handlers.onClosed("quarantined", this.closeError);
            throw this.closeError;
        }
    }

    isClosed(): boolean {
        return this.closed;
    }

    hasRoom(): boolean {
        return !this.full;
    }

    stats(): FrameChannelStats {
        return {
            readerHeldBytes: 0,
            queueHeldBytes: 0,
            queuedDataFrames: 0,
            queuedControlFrames: 0,
            readPaused: false,
            activeTimers: 0,
            activeReceiveLeases: this.leases.size,
            quarantinedBytes: 0,
            ownedAdapterCopies: this.copies.copies,
            publishedFrames: this.produced.length + this.controls.length,
        };
    }

    lease(bytes: Uint8Array): ReceiveLease {
        const lease: ReceiveLease = new ReceiveLease(
            [Uint8Array.from(bytes)],
            () => {
                this.leases.delete(lease);
                this.handlers.onLeaseReleased?.();
            },
            this.copies,
        );
        this.leases.add(lease);
        return lease;
    }

    /** A lease whose alias detachment fails, so `release()` reports a quarantine and throws. */
    quarantinedLease(bytes: Uint8Array): ReceiveLease {
        const lease: ReceiveLease = new ReceiveLease(
            [Uint8Array.from(bytes)],
            () => {
                this.leases.delete(lease);
                this.handlers.onLeaseReleased?.();
            },
            this.copies,
            () => {
                throw new Error("receive lease alias detachment failed");
            },
        );
        this.leases.add(lease);
        return lease;
    }

    /** Delivers one inbound frame with `drainReady`'s exception contract. */
    deliver(header: EnvelopeHeader, body: ReceiveLease): void {
        try {
            this.handlers.onFrame({ header, body });
        } catch (error) {
            this.closes.push({ reason: "protocol_violation", error });
            this.handlers.onClosed("protocol_violation", error);
            try {
                this.close();
            } catch {}
        }
    }
}

function header(ty: FrameType, corr: bigint, len: number, flags = 0): EnvelopeHeader {
    return { len, ty, flags, channel: CHANNEL, epoch: EPOCH, corr };
}

type HarnessOptions = Pick<
    ConnectionGenerationOptions,
    | "memoryCapBytes"
    | "maxBodyLen"
    | "maxPendingRequests"
    | "firstCorrelation"
    | "maxRetainedBinaryBytes"
    | "maxRetainedBinaryResponses"
    | "cleanupTicketMs"
> &
    Partial<Pick<ConnectionGenerationOptions, "credentials">>;

interface Harness {
    generation: ConnectionGeneration;
    channel: FakeChannel;
    retirements: { reason: string }[];
}

/** Constructs a generation over a `FakeChannel` without starting it. */
function build(options: HarnessOptions = {}): Harness {
    let channel: FakeChannel | undefined;
    const retirements: { reason: string }[] = [];
    const generation = new ConnectionGeneration({
        ...options,
        credentials: options.credentials ?? {
            key: new Uint8Array(32),
            daemonId: new Uint8Array(16),
            daemonVer: "test",
        },
        channelFactory: ({ budget, handlers }) => {
            channel = new FakeChannel(budget, handlers);
            return channel;
        },
        onRetired: (info) => retirements.push({ reason: info.reason }),
    });
    if (!channel) throw new Error("channel factory was not invoked");
    return { generation, channel, retirements };
}

async function harness(options: HarnessOptions = {}): Promise<Harness> {
    const built = build(options);
    await built.generation.start(Deadline.start(2_000));
    return built;
}

function routedRequest(
    generation: ConnectionGeneration,
    extra: { mode?: "unary" | "stream"; responseMode?: ResponseMode } = {},
) {
    return generation.request({
        channel: CHANNEL,
        epoch: EPOCH,
        body: Buffer.from("{}"),
        deadline: Deadline.start(2_000),
        ...extra,
    });
}

describe("connection generation memory cap", () => {
    test("stream retention that would exceed the aggregate cap settles the request and keeps the cap intact", async () => {
        const cap = 1_024;
        const { generation, channel } = await harness({ memoryCapBytes: cap, maxBodyLen: 512 });
        try {
            const stream = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
                mode: "stream",
            });
            const item = new TextEncoder().encode(`{"p":"${"a".repeat(390)}"}`);
            expect(2 * item.byteLength).toBeLessThanOrEqual(cap);
            expect(3 * item.byteLength).toBeGreaterThan(cap);

            for (let index = 0; index < 3; index++) {
                channel.deliver(
                    header(FrameType.StreamData, stream.correlation, item.byteLength),
                    channel.lease(item),
                );
            }

            await expect(stream.result).rejects.toMatchObject({
                kind: "outcome_unknown",
                code: "memory_cap",
            });
            expect(channel.budget.used).toBeLessThanOrEqual(cap);
            expect(generation.stats().pendingHeldBytes).toBe(0);
            expect(generation.stats().pendingRequests).toBe(0);
            expect(channel.stats().activeReceiveLeases).toBe(0);
            expect(channel.controls.map((control) => control.ty)).toEqual([FrameType.Cancel]);

            const next = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            expect(next.correlation).toBe(stream.correlation + 1n);
            expect(generation.isRetired()).toBe(false);
        } finally {
            generation.retire("owner_close");
        }
    });
});

describe("connection generation stream refusals", () => {
    test("the item limit and a body-mode mismatch are outcome_unknown with a correlation-scoped Cancel", async () => {
        const { generation, channel } = await harness();
        try {
            const limited = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
                mode: "stream",
                maxStreamItems: 1,
            });
            for (let index = 0; index < 2; index++) {
                channel.deliver(
                    header(FrameType.StreamData, limited.correlation, 2),
                    channel.lease(new TextEncoder().encode("{}")),
                );
            }
            await expect(limited.result).rejects.toMatchObject({
                kind: "outcome_unknown",
                code: "stream_item_limit",
            });

            const binary = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from([1]),
                deadline: Deadline.start(2_000),
                mode: "stream",
                responseMode: "binary",
            });
            const lease = channel.lease(new TextEncoder().encode("{}"));
            channel.deliver(header(FrameType.StreamData, binary.correlation, 2, 0), lease);
            await expect(binary.result).rejects.toMatchObject({
                kind: "outcome_unknown",
                code: "expected_binary_response",
            });
            expect(lease.isReleased()).toBe(true);

            expect(channel.controls).toEqual([
                expect.objectContaining({
                    ty: FrameType.Cancel,
                    channel: CHANNEL,
                    epoch: EPOCH,
                    corr: limited.correlation,
                }),
                expect.objectContaining({
                    ty: FrameType.Cancel,
                    channel: CHANNEL,
                    epoch: EPOCH,
                    corr: binary.correlation,
                }),
            ]);
            expect(generation.stats().pendingRequests).toBe(0);
            expect(generation.isRetired()).toBe(false);
        } finally {
            generation.retire("owner_close");
        }
    });
});

describe("connection generation stream retention", () => {
    test("binary stream items are copied out so no ring lease is held until the terminal", async () => {
        const { generation, channel } = await harness();
        try {
            const stream = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from([1]),
                binary: true,
                responseMode: "binary",
                deadline: Deadline.start(2_000),
                mode: "stream",
            });
            const items = [Uint8Array.of(1, 2), Uint8Array.of(3, 4, 5), new Uint8Array()];
            for (const item of items) {
                const lease = channel.lease(item);
                channel.deliver(
                    header(FrameType.StreamData, stream.correlation, item.byteLength, 1),
                    lease,
                );
                expect(lease.isReleased()).toBe(true);
            }
            expect(channel.stats().activeReceiveLeases).toBe(0);
            expect(generation.stats().pendingHeldBytes).toBe(5);
            expect(channel.budget.used).toBe(5);

            channel.deliver(
                header(FrameType.StreamEnd, stream.correlation, 0),
                channel.lease(new Uint8Array()),
            );
            const terminal = await stream.result;
            expect(terminal.kind).toBe("stream_end");
            expect(terminal.stream).toHaveLength(3);
            expect(
                terminal.stream.map((body) =>
                    body instanceof ReceiveLease ? Array.from(body.segment(0)) : null,
                ),
            ).toEqual([[1, 2], [3, 4, 5], []]);
            for (const body of terminal.stream) {
                expect(body).toBeInstanceOf(ReceiveLease);
                expect((body as ReceiveLease).release()).toBe(true);
            }
            expect(generation.stats().pendingHeldBytes).toBe(0);
            expect(channel.budget.used).toBe(0);
        } finally {
            generation.retire("owner_close");
        }
    });

    test("stream items decode exactly only under the exact_json response mode", async () => {
        const { generation, channel } = await harness();
        try {
            const itemText = '{"n":9007199254740993}';
            const streams = [
                routedRequest(generation, { mode: "stream" }),
                routedRequest(generation, { mode: "stream", responseMode: "exact_json" }),
            ];
            for (const stream of streams) {
                const item = new TextEncoder().encode(itemText);
                channel.deliver(
                    header(FrameType.StreamData, stream.correlation, item.byteLength),
                    channel.lease(item),
                );
                channel.deliver(
                    header(FrameType.StreamEnd, stream.correlation, 0),
                    channel.lease(new Uint8Array()),
                );
            }
            const [plain, exact] = await Promise.all(streams.map((stream) => stream.result));
            const first = (terminal: RequestTerminal | undefined): unknown =>
                (terminal?.stream[0] as { value: { n: unknown } }).value.n;
            expect(first(plain)).toBe(9007199254740992);
            expect(first(exact)).toBe(9007199254740993n);
        } finally {
            generation.retire("owner_close");
        }
    });

    test("a Response after StreamData rejects the streamed request", async () => {
        const { generation, channel } = await harness();
        try {
            const stream = routedRequest(generation, { mode: "stream" });
            channel.deliver(
                header(FrameType.StreamData, stream.correlation, 2),
                channel.lease(new TextEncoder().encode("{}")),
            );
            channel.deliver(
                header(FrameType.Response, stream.correlation, 2),
                channel.lease(new TextEncoder().encode("{}")),
            );
            await expect(stream.result).rejects.toMatchObject({
                kind: "terminal",
                code: "unexpected_stream",
            });
            expect(generation.stats().pendingRequests).toBe(0);
            expect(generation.stats().pendingHeldBytes).toBe(0);
            expect(generation.isRetired()).toBe(false);

            const unary = routedRequest(generation, { mode: "stream" });
            channel.deliver(
                header(FrameType.Response, unary.correlation, 2),
                channel.lease(new TextEncoder().encode("{}")),
            );
            expect((await unary.result).kind).toBe("response");
        } finally {
            generation.retire("owner_close");
        }
    });
});

describe("connection generation inbound legality", () => {
    test("a malformed Error body retires the generation whether or not it matches", async () => {
        const matched = await harness();
        const inflight = routedRequest(matched.generation);
        matched.channel.deliver(
            header(FrameType.Error, inflight.correlation, 4),
            matched.channel.lease(new TextEncoder().encode("nope")),
        );
        await expect(inflight.result).rejects.toMatchObject({
            kind: "outcome_unknown",
            code: "protocol_violation",
        });
        expect(matched.retirements).toEqual([{ reason: "protocol_violation" }]);

        const unmatched = await harness();
        unmatched.channel.deliver(
            header(FrameType.Error, 99n, 2),
            unmatched.channel.lease(new TextEncoder().encode('{"message":"no code"}')),
        );
        expect(unmatched.retirements).toEqual([{ reason: "protocol_violation" }]);

        const canonical = await harness();
        try {
            const request = routedRequest(canonical.generation);
            const body = new TextEncoder().encode('{"code":"bad","message":"no"}');
            canonical.channel.deliver(
                header(FrameType.Error, request.correlation, body.byteLength),
                canonical.channel.lease(body),
            );
            const terminal = await request.result;
            expect(terminal.kind).toBe("error");
            expect("value" in terminal.body ? terminal.body.value : null).toEqual({
                code: "bad",
                message: "no",
            });
            expect(canonical.generation.isRetired()).toBe(false);
        } finally {
            canonical.generation.retire("owner_close");
        }
    });

    test("a reused or lower host Ping correlation retires the generation", async () => {
        const ping = (corr: bigint): EnvelopeHeader => ({
            len: 0,
            ty: FrameType.Ping,
            flags: 0,
            channel: 0,
            epoch: 0,
            corr,
        });
        const { generation, channel, retirements } = await harness();
        channel.deliver(ping(5n), channel.lease(new Uint8Array()));
        channel.deliver(ping(6n), channel.lease(new Uint8Array()));
        expect(channel.controls.map((control) => [control.ty, control.corr])).toEqual([
            [FrameType.Pong, 5n],
            [FrameType.Pong, 6n],
        ]);
        channel.deliver(ping(6n), channel.lease(new Uint8Array()));
        expect(retirements).toEqual([{ reason: "protocol_violation" }]);
        expect(generation.isRetired()).toBe(true);
        expect(channel.controls).toHaveLength(2);
    });

    test("a quarantined lease release retires the generation instead of reusing the storage", async () => {
        const { generation, channel, retirements } = await harness();
        const inflight = routedRequest(generation);
        channel.deliver(
            {
                len: 0,
                ty: FrameType.Ping,
                flags: 0,
                channel: 0,
                epoch: 0,
                corr: 1n,
            },
            channel.quarantinedLease(new Uint8Array()),
        );
        expect(retirements).toEqual([{ reason: "quarantined" }]);
        expect(channel.controls).toEqual([]);
        await expect(inflight.result).rejects.toMatchObject({ kind: "outcome_unknown" });
    });
});

describe("connection generation admission", () => {
    test("pending capacity refuses admission without spending a correlation", async () => {
        const { generation, channel } = await harness({ maxPendingRequests: 2 });
        try {
            const first = routedRequest(generation);
            routedRequest(generation);
            let caught: unknown;
            try {
                routedRequest(generation);
            } catch (error) {
                caught = error;
            }
            expect(caught).toMatchObject({ kind: "not_sent", code: "pending_capacity" });
            expect(channel.produced).toHaveLength(2);

            channel.deliver(
                header(FrameType.Response, first.correlation, 2),
                channel.lease(new TextEncoder().encode("{}")),
            );
            await first.result;
            expect(routedRequest(generation).correlation).toBe(3n);
        } finally {
            generation.retire("owner_close");
        }
        expect(() => build({ maxPendingRequests: 0 })).toThrow(RangeError);
        for (const memoryCapBytes of [Number.NaN, Number.POSITIVE_INFINITY, -1, 1.5]) {
            expect(() => build({ memoryCapBytes })).toThrow(RangeError);
        }
        for (const maxBodyLen of [Number.NaN, Number.POSITIVE_INFINITY, -1]) {
            expect(() => build({ maxBodyLen })).toThrow(RangeError);
        }
    });

    test("the final correlation is used once and the next request retires the generation", async () => {
        const { generation, channel, retirements } = await harness({
            firstCorrelation: MAX_CORRELATION,
        });
        const final = routedRequest(generation);
        expect(final.correlation).toBe(MAX_CORRELATION);

        let caught: unknown;
        try {
            routedRequest(generation);
        } catch (error) {
            caught = error;
        }
        expect(caught).toMatchObject({ kind: "not_sent", code: "correlations_exhausted" });
        expect(generation.isRetired()).toBe(true);
        expect(retirements).toEqual([{ reason: "correlations_exhausted" }]);
        expect(channel.produced).toHaveLength(1);
        await expect(final.result).rejects.toMatchObject({
            kind: "outcome_unknown",
            code: "generation_retired",
        });
    });

    test("request() re-entered from a fill callback is refused and the outer request settles", async () => {
        const { generation, channel } = await harness();
        try {
            let nested: unknown;
            const body: DirectFrameBody = {
                byteLength: 2,
                fill: (cursor) => {
                    try {
                        routedRequest(generation);
                    } catch (error) {
                        nested = error;
                    }
                    cursor.write(Buffer.from("{}"));
                },
            };
            const outer = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body,
                deadline: Deadline.start(2_000),
            });
            expect(nested).toMatchObject({ kind: "not_sent", code: "reentrant_request" });
            expect(channel.produced).toHaveLength(1);
            expect(generation.stats().pendingRequests).toBe(1);

            channel.deliver(
                header(FrameType.Response, outer.correlation, 2),
                channel.lease(new TextEncoder().encode("{}")),
            );
            expect((await outer.result).kind).toBe("response");
            expect(routedRequest(generation).correlation).toBe(outer.correlation + 1n);
        } finally {
            generation.retire("owner_close");
        }
    });

    test("request() re-entered from a fill that runs after the frame was queued is refused", async () => {
        const { generation, channel } = await harness();
        try {
            let nested: unknown;
            channel.deferFill = true;
            const outer = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: {
                    byteLength: 2,
                    fill: (cursor) => {
                        try {
                            routedRequest(generation);
                        } catch (error) {
                            nested = error;
                        }
                        cursor.write(Buffer.from("{}"));
                    },
                },
                deadline: Deadline.start(2_000),
            });
            channel.deferFill = false;
            expect(channel.deferred).toHaveLength(1);
            channel.publishDeferred();
            expect(nested).toMatchObject({ kind: "not_sent", code: "reentrant_request" });
            expect(channel.produced).toHaveLength(0);
            expect(generation.stats().pendingRequests).toBe(1);
            expect(routedRequest(generation).correlation).toBe(outer.correlation + 1n);
        } finally {
            generation.retire("owner_close");
        }
    });

    test("a produce failure after onPublish is outcome_unknown and retires the generation", async () => {
        const { generation, channel, retirements } = await harness();
        const inflight = routedRequest(generation);
        channel.produceErrorAfterPublish = new Error("publication wake failed; ring quarantined");

        let caught: unknown;
        try {
            routedRequest(generation);
        } catch (error) {
            caught = error;
        }
        expect(caught).toBeInstanceOf(HostCallError);
        expect(caught).toMatchObject({ kind: "outcome_unknown", code: "write_failed" });
        expect((caught as HostCallError).cause).toBe(channel.produceErrorAfterPublish);
        expect(generation.isRetired()).toBe(true);
        expect(retirements).toEqual([{ reason: "write_failed" }]);
        expect(generation.stats().pendingRequests).toBe(0);
        await expect(inflight.result).rejects.toMatchObject({
            kind: "outcome_unknown",
            code: "generation_retired",
        });
    });
});

describe("connection generation abort", () => {
    test("aborting a published routed request sends Cancel; a channel-0 abort does not", async () => {
        const { generation, channel } = await harness();
        try {
            const routed = routedRequest(generation);
            const cleanup = routed.abort().cleanup;
            await expect(routed.result).rejects.toMatchObject({
                kind: "outcome_unknown",
                code: "aborted",
            });
            expect(channel.controls).toEqual([
                expect.objectContaining({
                    ty: FrameType.Cancel,
                    channel: CHANNEL,
                    epoch: EPOCH,
                    corr: routed.correlation,
                }),
            ]);
            channel.deliver(
                header(FrameType.Response, routed.correlation, 2),
                channel.lease(new TextEncoder().encode("{}")),
            );
            await cleanup;

            const control = generation.request({
                channel: 0,
                epoch: 0,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            control.abort();
            await expect(control.result).rejects.toMatchObject({ kind: "outcome_unknown" });
            expect(channel.controls).toHaveLength(1);
        } finally {
            generation.retire("owner_close");
        }
    });

    test("an abort whose Cancel closes the channel at once settles its cleanup with the retirement", async () => {
        const { generation, channel, retirements } = await harness();
        channel.controlHook = () => {
            channel.closed = true;
            channel.handlers.onClosed("protocol_violation", new Error("the ring is gone"));
        };
        const routed = routedRequest(generation);
        const { cleanup } = routed.abort();
        await expect(routed.result).rejects.toMatchObject({ kind: "outcome_unknown" });
        expect(retirements).toEqual([{ reason: "protocol_violation" }]);
        const settled = await Promise.race([
            cleanup.then(() => "settled"),
            Bun.sleep(500).then(() => "still waiting"),
        ]);
        expect(settled).toBe("settled");
    });
});

describe("connection generation behind a full ring", () => {
    test("requests that end unwritten retire the generation when the ring takes nothing in the cleanup time", async () => {
        for (const ends of ["at their deadline", "by an abort"]) {
            const { generation, channel, retirements } = await harness({ cleanupTicketMs: 50 });
            channel.full = true;
            // Each ends within the time that the first one began, and none of them begins it anew.
            const began = Date.now();
            while (!generation.isRetired() && Date.now() - began < 2_000) {
                const expires = ends === "at their deadline";
                const request = generation.request({
                    channel: CHANNEL,
                    epoch: EPOCH,
                    body: Buffer.from("{}"),
                    deadline: Deadline.start(expires ? 5 : 2_000),
                });
                if (!expires) request.abort();
                await expect(request.result).rejects.toMatchObject({ kind: "not_sent" });
                await Bun.sleep(5);
            }
            expect(retirements).toEqual([{ reason: "cleanup_deadline" }]);
            expect(channel.produced).toEqual([]);
        }
    });

    /** A generation whose full ring a request met and left, unwritten. Its timers move by hand from there on. */
    async function watched(): Promise<Harness> {
        const built = await harness({ cleanupTicketMs: 100 });
        jest.useFakeTimers();
        built.channel.full = true;
        routedRequest(built.generation).abort();
        return built;
    }

    afterEach(() => {
        jest.useRealTimers();
    });

    test("room at the end of the cleanup time ends the watch and keeps the generation", async () => {
        const { generation, channel, retirements } = await watched();
        channel.full = false;
        jest.advanceTimersByTime(100);
        channel.full = true;
        jest.advanceTimersByTime(1_000);
        expect(retirements).toEqual([]);
        generation.retire("owner_close");
    });

    test("a frame that a full ring took from the reserve gives the host one more cleanup time, and no more", async () => {
        const { generation, retirements } = await watched();
        generation.enqueueRouteGoodbye(CHANNEL, EPOCH);
        jest.advanceTimersByTime(199);
        expect(retirements).toEqual([]);
        jest.advanceTimersByTime(1);
        expect(retirements).toEqual([{ reason: "cleanup_deadline" }]);
    });

    test("a request that ends unwritten behind a frame that the ring took begins the cleanup time anew", async () => {
        const { generation, retirements } = await watched();
        jest.advanceTimersByTime(60);
        generation.enqueueRouteGoodbye(CHANNEL, EPOCH);
        routedRequest(generation).abort();
        jest.advanceTimersByTime(99);
        expect(retirements).toEqual([]);
        jest.advanceTimersByTime(1);
        expect(retirements).toEqual([{ reason: "cleanup_deadline" }]);
    });
});

describe("connection generation setup", () => {
    test("a start() that settles after the deadline in the same turn retires as setup_deadline", async () => {
        let now = 0;
        const deadline = Deadline.start(10, () => now);
        const { generation, channel, retirements } = build();
        channel.startHook = async () => {
            now = 10;
        };

        await expect(generation.start(deadline)).rejects.toBeInstanceOf(SocketTimeoutError);
        expect(retirements).toEqual([{ reason: "setup_deadline" }]);
        expect(() => routedRequest(generation)).toThrow(HostCallError);
        expect(generation.stats().activeTimers).toBe(0);
    });

    test("authenticatedDaemonId is a snapshot of the credentials", async () => {
        const daemonId = Uint8Array.from({ length: 16 }, (_, index) => index);
        const { generation } = await harness({
            credentials: { key: new Uint8Array(32), daemonId, daemonVer: "test" },
        });
        try {
            daemonId[0] = 0xff;
            expect(generation.authenticatedDaemonId?.[0]).toBe(0);
            expect(generation.authenticatedDaemonId).not.toBe(daemonId);
        } finally {
            generation.retire("owner_close");
        }
    });
});

describe("connection generation retirement", () => {
    test("retirement settles and notifies the owner even when channel.close() throws", async () => {
        const { generation, channel, retirements } = await harness();
        channel.closeError = new Error(
            "receive lease alias state is uncertain; storage quarantined",
        );

        expect(() => generation.retire("owner_close")).not.toThrow();

        const info = await generation.retired;
        expect(info.reason).toBe("owner_close");
        expect(retirements).toEqual([{ reason: "owner_close" }]);
        expect(channel.closeCalls).toBe(1);
        expect(generation.isRetired()).toBe(true);
    });
});

describe("connection generation control frames", () => {
    test("a full outbound ring drops the Pong instead of retiring the generation", async () => {
        const { generation, channel } = await harness();
        try {
            const inflight = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            channel.sendControlError = new HostCallError(
                "not_sent",
                "shared-memory ring has no capacity for this frame",
                "ring_full",
            );
            const ping = channel.lease(new Uint8Array());
            channel.deliver(
                {
                    len: 0,
                    ty: FrameType.Ping,
                    flags: 0,
                    channel: 0,
                    epoch: 0,
                    corr: 99n,
                },
                ping,
            );

            expect(generation.isRetired()).toBe(false);
            expect(channel.closes).toEqual([]);
            expect(ping.isReleased()).toBe(true);
            expect(generation.stats().droppedFrames).toBe(1);

            channel.sendControlError = null;
            channel.deliver(
                header(FrameType.Response, inflight.correlation, 2),
                channel.lease(new TextEncoder().encode("{}")),
            );
            expect((await inflight.result).kind).toBe("response");
        } finally {
            generation.retire("owner_close");
        }
    });
});

describe("connection generation retained binary responses", () => {
    test("binary unary leases are charged to their own byte and count quotas until the caller releases them", async () => {
        const { generation, channel } = await harness({
            maxRetainedBinaryBytes: 6,
            maxRetainedBinaryResponses: 2,
        });
        try {
            const respond = async (payload: Uint8Array) => {
                const request = generation.request({
                    channel: CHANNEL,
                    epoch: EPOCH,
                    body: Buffer.from([1]),
                    binary: true,
                    responseMode: "binary",
                    deadline: Deadline.start(2_000),
                });
                const lease = channel.lease(payload);
                channel.deliver(
                    header(FrameType.Response, request.correlation, payload.byteLength, 1),
                    lease,
                );
                return { result: request.result, lease };
            };
            // Two responses fill the count quota within the byte quota.
            const first = await respond(Uint8Array.of(1, 2, 3));
            const second = await respond(Uint8Array.of(4, 5));
            const firstBody = (await first.result).body as ReceiveLease;
            const secondBody = (await second.result).body as ReceiveLease;
            expect(firstBody.segment(0)).toEqual(Uint8Array.of(1, 2, 3));
            expect(generation.stats().retainedBinaryResponses).toBe(2);
            expect(generation.stats().retainedBinaryBytes).toBe(5);
            // The aggregate budget is untouched: retention has its own ceiling.
            expect(channel.budget.used).toBe(0);

            // The count quota refuses independently of bytes; the lease is released unread.
            const third = await respond(Uint8Array.of(6));
            await expect(third.result).rejects.toMatchObject({
                kind: "terminal",
                code: "retained_response_limit",
            });
            expect(third.lease.isReleased()).toBe(true);
            expect(generation.stats().retainedBinaryResponses).toBe(2);

            // Releasing one lease refunds exactly its share; the byte quota then refuses a body
            // that fits the count.
            secondBody.release();
            expect(second.lease.isReleased()).toBe(true);
            expect(generation.stats().retainedBinaryResponses).toBe(1);
            expect(generation.stats().retainedBinaryBytes).toBe(3);
            const oversize = await respond(Uint8Array.of(7, 8, 9, 10));
            await expect(oversize.result).rejects.toMatchObject({
                kind: "terminal",
                code: "retained_response_limit",
            });
            expect(oversize.lease.isReleased()).toBe(true);
            const fitting = await respond(Uint8Array.of(7, 8, 9));
            const fittingBody = (await fitting.result).body as ReceiveLease;
            expect(generation.stats().retainedBinaryBytes).toBe(6);

            // A second release of the same lease refunds nothing.
            expect(secondBody.release()).toBe(false);
            expect(generation.stats().retainedBinaryResponses).toBe(2);

            // A lease that survives the connection stays charged until its caller releases it.
            generation.retire("owner_close");
            expect(generation.stats().retainedBinaryResponses).toBe(2);
            expect(generation.stats().retainedBinaryBytes).toBe(6);
            firstBody.release();
            fittingBody.release();
            expect(generation.stats().retainedBinaryResponses).toBe(0);
            expect(generation.stats().retainedBinaryBytes).toBe(0);
        } finally {
            generation.retire("owner_close");
        }
    });

    test("a retained binary lease whose transport block was released fails loudly instead of reading detached bytes", async () => {
        const { generation, channel } = await harness();
        try {
            const request = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from([1]),
                binary: true,
                responseMode: "binary",
                deadline: Deadline.start(2_000),
            });
            const inner = channel.lease(Uint8Array.of(1, 2, 3));
            channel.deliver(header(FrameType.Response, request.correlation, 3, 1), inner);
            const body = (await request.result).body as ReceiveLease;
            expect(body.segment(0)).toEqual(Uint8Array.of(1, 2, 3));
            inner.release();
            expect(() => body.segment(0)).toThrow(/released/);
            expect(() => body.takeOwned()).toThrow(/released/);
            expect(generation.stats().retainedBinaryBytes).toBe(3);
            expect(body.release()).toBe(true);
            expect(generation.stats().retainedBinaryBytes).toBe(0);
        } finally {
            generation.retire("owner_close");
        }
    });
});

describe("connection generation response bodies", () => {
    test("a JSON body for a binary request is rejected without reading body bytes", async () => {
        const { generation, channel } = await harness();
        try {
            const request = generation.request({
                channel: CHANNEL,
                epoch: EPOCH,
                body: Buffer.from([1]),
                binary: true,
                responseMode: "binary",
                deadline: Deadline.start(2_000),
            });
            const lease = channel.lease(new TextEncoder().encode('{"ok":true}'));
            let reads = 0;
            const original = lease.segment.bind(lease);
            Object.defineProperty(lease, "segment", {
                value: (index: number) => {
                    reads++;
                    return original(index);
                },
            });

            channel.deliver(
                header(FrameType.Response, request.correlation, lease.byteLength, 0),
                lease,
            );

            await expect(request.result).rejects.toMatchObject({
                kind: "terminal",
                code: "expected_binary_response",
            });
            expect(reads).toBe(0);
            expect(lease.isReleased()).toBe(true);
            expect(generation.isRetired()).toBe(false);
        } finally {
            generation.retire("owner_close");
        }
    });
});
