import { describe, expect, mock, spyOn, test } from "bun:test";
import { readFileSync } from "node:fs";
import {
    NativeChannel,
    type NativeReceiveLease,
    ProducerCursor,
    probeCapabilities,
    RING_FULL_MESSAGE,
} from "@eidnara/shm-native";
import { ConnectionGeneration } from "./connection";
import { Deadline } from "./deadline";
import { HostCallError } from "./errors";
import {
    ByteBudget,
    type FrameChannelCloseReason,
    type InboundFrame,
    ProducerError,
    ReceiveLease,
} from "./frame-channel";
import {
    decodeHeader,
    type EnvelopeHeader,
    encodeHeader,
    FrameType,
    HEADER_LEN,
    MAX_FRAME_BODY_LEN,
} from "./protocol";
import { ShmFrameChannel } from "./shm-frame-channel";
import {
    type ContractPeerFrame,
    type FrameChannelContractFactory,
    frameChannelContractScenarios,
    runFrameChannelContractScenario,
    waitUntil,
} from "./test-support/frame-channel-contract";

/**
 * The addon is a release build of the Rust cdylib, absent from checkouts that
 * only typecheck and lint. A claimed native target must at least load it, so a
 * missing build fails there instead of skipping. Full availability is a
 * separate question the capability probe answers; these scenarios skip on a
 * runtime that fails one of its gated mechanisms.
 */
function nativeAvailable(): boolean {
    const capability = probeCapabilities();
    if (process.env.EIDNARA_SHM_NATIVE_CLAIMED_TARGET === "1") {
        expect(capability.reason).not.toBe("addon_unavailable");
    }
    return capability.available;
}

test("production shared-memory delivery has no timer polling", () => {
    const source = readFileSync(new URL("./shm-frame-channel.ts", import.meta.url), "utf8");
    expect(source).not.toContain("setInterval");
    expect(source).not.toContain(".poll(");
});

function responseHeader(ty: FrameType, corr: bigint, length: number, flags = 0): EnvelopeHeader {
    return {
        len: length,
        ty,
        flags,
        channel: 7,
        epoch: 1,
        corr,
    };
}

function publish(peer: NativeChannel, header: EnvelopeHeader, body: Uint8Array): void {
    peer.produce(encodeHeader(header), body.byteLength, (cursor) => cursor.write(body));
}

function take(peer: NativeChannel): NativeReceiveLease {
    let lease: NativeReceiveLease | undefined;
    expect(peer.drainOne((value) => (lease = value))).toBe(true);
    if (!lease) throw new Error("missing native lease");
    return lease;
}

async function generationHarness(): Promise<{
    generation: ConnectionGeneration;
    channel: ShmFrameChannel;
    peer: NativeChannel;
}> {
    const pair = NativeChannel.createTestPair();
    let channel: ShmFrameChannel | undefined;
    const generation = new ConnectionGeneration({
        credentials: { key: new Uint8Array(32), daemonId: new Uint8Array(16), daemonVer: "test" },
        channelFactory: ({ budget, handlers }) => {
            channel = new ShmFrameChannel({
                nativeChannel: pair.first,
                budget,
                maxBodyLen: 1 << 20,
                handlers,
            });
            return channel;
        },
    });
    await generation.start(Deadline.start(2_000));
    if (!channel) throw new Error("missing shared-memory channel");
    return { generation, channel, peer: pair.second };
}

/** Empty-body Response leases with correlations 1..count, for fakes that stand in for the ring. */
function emptyLeases(count: number): NativeReceiveLease[] {
    return Array.from({ length: count }, (_, index) => ({
        header: encodeHeader(responseHeader(FrameType.Response, BigInt(index + 1), 0)),
        byteLength: 0,
        segmentCount: 1,
        segment: () => new Uint8Array(),
        release: () => {},
    })) as unknown as NativeReceiveLease[];
}

/** A fake ring that hands out `leases` in order and reports empty afterwards. */
function drainFrom(
    leases: NativeReceiveLease[],
): (deliver: (lease: NativeReceiveLease) => void) => boolean {
    return (deliver) => {
        const lease = leases.shift();
        if (!lease) return false;
        deliver(lease);
        return true;
    };
}

const shmContractFactory: FrameChannelContractFactory = async (overrides = {}) => {
    const pair = NativeChannel.createTestPair();
    const budget = new ByteBudget(overrides.memoryCapBytes ?? 128 * 1024 * 1024);
    const frames: ContractPeerFrame[] = [];
    const received: { header: EnvelopeHeader; body: Uint8Array }[] = [];
    const closes: { reason: FrameChannelCloseReason; error: unknown }[] = [];
    const hook: { current: ((frame: InboundFrame) => boolean | undefined) | null } = {
        current: null,
    };
    let reading = true;
    let cleaning = false;
    let activeDeliveries = 0;
    const channel = new ShmFrameChannel({
        nativeChannel: pair.first,
        budget,
        maxBodyLen: overrides.maxBodyLen ?? MAX_FRAME_BODY_LEN,
        handlers: {
            onFrame: (frame) => {
                activeDeliveries += 1;
                try {
                    if (hook.current?.(frame)) return;
                    received.push({ header: frame.header, body: frame.body.takeOwned() });
                } finally {
                    activeDeliveries -= 1;
                }
            },
            onClosed: (reason, error) => closes.push({ reason, error }),
        },
    });
    channel.beginFrames();
    const drain = (): void => {
        if (!reading || cleaning) return;
        try {
            while (
                pair.second.drainOne((lease) => {
                    const header = decodeHeader(lease.header);
                    const body = new Uint8Array(lease.byteLength);
                    let offset = 0;
                    for (let index = 0; index < lease.segmentCount; index++) {
                        const segment = lease.segment(index);
                        body.set(segment, offset);
                        offset += segment.byteLength;
                    }
                    lease.release();
                    frames.push({ ...header, body });
                })
            ) {}
        } catch (error) {
            // The ring quarantines once its peer closes, and a scenario may close the channel
            // before cleanup clears this timer; that receive failure is the fake host's EOF.
            if (channel.isClosed() || pair.second.peerClosed()) {
                reading = false;
                return;
            }
            throw error;
        }
    };
    const drainTimer = setInterval(drain, 0);
    const peer = {
        get frames(): readonly ContractPeerFrame[] {
            return frames;
        },
        async send(fields: {
            ty: number;
            flags?: number;
            channel?: number;
            epoch?: number;
            corr?: bigint;
            body?: Uint8Array;
        }): Promise<void> {
            const body = fields.body ?? new Uint8Array();
            publish(
                pair.second,
                {
                    len: body.byteLength,
                    ty: fields.ty,
                    flags: fields.flags ?? 0,
                    channel: fields.channel ?? 0,
                    epoch: fields.epoch ?? 0,
                    corr: fields.corr ?? 0n,
                },
                body,
            );
        },
        async sendBurst(
            fields: readonly {
                ty: number;
                flags?: number;
                channel?: number;
                epoch?: number;
                corr?: bigint;
                body?: Uint8Array;
            }[],
        ): Promise<void> {
            for (const frame of fields) await this.send(frame);
        },
        waitFor: async (check: () => boolean, timeoutMs?: number) => waitUntil(check, timeoutMs),
        pauseReading: () => {
            reading = false;
        },
        resumeReading: () => {
            reading = true;
            drain();
        },
        end: () => pair.second.close(),
        destroy: () => pair.second.forceClose(),
    };
    return {
        channel,
        budget,
        peer,
        reusesReceiveStorage: true,
        received,
        closes,
        get frameHook() {
            return hook.current;
        },
        set frameHook(value) {
            hook.current = value;
        },
        deliveryDepth: () => activeDeliveries,
        async cleanup() {
            cleaning = true;
            clearInterval(drainTimer);
            if (!channel.isClosed()) channel.close();
            pair.second.close();
        },
    };
};

describe("frame channel semantic contract (shared-memory factory)", () => {
    for (const scenario of frameChannelContractScenarios) {
        test(scenario.name, async () => {
            if (!nativeAvailable()) return;
            await runFrameChannelContractScenario(scenario, shmContractFactory);
        }, 30_000);
    }
});

describe("mandatory shared-memory channel", () => {
    test("propagates JSON and binary leases without owned-adapter copies", async () => {
        if (!nativeAvailable()) return;
        const { generation, channel, peer } = await generationHarness();
        try {
            const response = generation.request({
                channel: 7,
                epoch: 1,
                body: { byteLength: 2, fill: (cursor) => cursor.write(Buffer.from("{}")) },
                deadline: Deadline.start(2_000),
            });
            take(peer).release();
            const responseBytes = Buffer.from('{"ok":true}');
            publish(
                peer,
                responseHeader(FrameType.Response, response.correlation, responseBytes.length),
                responseBytes,
            );
            const responseTerminal = await response.result;
            expect("value" in responseTerminal.body ? responseTerminal.body.value : null).toEqual({
                ok: true,
            });
            expect(channel.stats().activeReceiveLeases).toBe(0);

            const error = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            take(peer).release();
            const errorBytes = Buffer.from('{"code":"bad","message":"no"}');
            publish(
                peer,
                responseHeader(FrameType.Error, error.correlation, errorBytes.length),
                errorBytes,
            );
            expect((await error.result).kind).toBe("error");
            expect(channel.stats().activeReceiveLeases).toBe(0);

            const stream = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
                mode: "stream",
            });
            take(peer).release();
            const item = Buffer.from('{"item":1}');
            publish(
                peer,
                responseHeader(FrameType.StreamData, stream.correlation, item.length),
                item,
            );
            publish(
                peer,
                responseHeader(FrameType.StreamEnd, stream.correlation, 0),
                new Uint8Array(),
            );
            const streamTerminal = await stream.result;
            expect(
                streamTerminal.stream.map((body) => ("value" in body ? body.value : null)),
            ).toEqual([{ item: 1 }]);
            expect(channel.stats().activeReceiveLeases).toBe(0);

            const binary = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from([1]),
                binary: true,
                responseMode: "binary",
                deadline: Deadline.start(2_000),
            });
            take(peer).release();
            publish(
                peer,
                responseHeader(FrameType.Response, binary.correlation, 4, 1),
                Buffer.from([1, 2, 3, 4]),
            );
            const binaryBody = (await binary.result).body;
            expect(binaryBody).toBeInstanceOf(ReceiveLease);
            const lease = binaryBody as ReceiveLease;
            const alias = lease.segment(0);
            // Transfer prevention is reported, not gated; without it the attempt would detach
            // the alias here, so it is made only where the runtime must refuse it.
            if (probeCapabilities().transferPrevention) {
                expect(() => structuredClone(alias.buffer, { transfer: [alias.buffer] })).toThrow();
            }
            expect(channel.stats().activeReceiveLeases).toBe(1);
            expect(lease.release()).toBe(true);
            expect(lease.release()).toBe(false);
            expect(() => lease.segment(0)).toThrow(/released/);
            expect(alias.byteLength).toBe(0);
            expect(channel.stats().activeReceiveLeases).toBe(0);
            expect(channel.stats().ownedAdapterCopies).toBe(0);
        } finally {
            generation.retire("owner_close");
            peer.close();
        }
    });

    test("callback failure, underfill, and overflow publish nothing", async () => {
        if (!nativeAvailable()) return;
        const { generation, peer } = await generationHarness();
        try {
            let alias: Uint8Array | undefined;
            const failures = [
                [
                    (cursor: { view(): Uint8Array; write(bytes: Uint8Array): void }) => {
                        alias = cursor.view();
                        cursor.write(Buffer.from([1, 2]));
                    },
                    /producer underfill/,
                ],
                [
                    (cursor: { view(): Uint8Array; write(bytes: Uint8Array): void }) => {
                        alias = cursor.view();
                        cursor.write(Buffer.alloc(5));
                    },
                    /producer overflow/,
                ],
                [
                    (cursor: { view(): Uint8Array; write(bytes: Uint8Array): void }) => {
                        alias = cursor.view();
                        cursor.write(Buffer.alloc(4));
                        throw new Error("fill failed");
                    },
                    /fill failed/,
                ],
            ] as const;
            for (const [fill, expected] of failures) {
                alias = undefined;
                expect(() =>
                    generation.request({
                        channel: 7,
                        epoch: 1,
                        body: { byteLength: 4, fill },
                        deadline: Deadline.start(50),
                    }),
                ).toThrow(expected);
                expect(alias?.byteLength).toBe(0);
                expect(peer.drainOne(() => {})).toBe(false);

                generation.request({
                    channel: 7,
                    epoch: 1,
                    body: Buffer.from([9]),
                    deadline: Deadline.start(50),
                });
                const valid = take(peer);
                expect(valid.segment(0)[0]).toBe(9);
                valid.release();
            }
        } finally {
            generation.retire("owner_close");
            peer.close();
        }
    });

    test("native reservation publishes directly and cannot cancel after publication", () => {
        if (!nativeAvailable()) return;
        const pair = NativeChannel.createTestPair();
        const channel = new ShmFrameChannel({
            nativeChannel: pair.first,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        const { len: _len, ...header } = responseHeader(FrameType.Request, 8n, 4);
        const producer = channel.reserve(header, 4);
        const alias = producer.view();
        producer.write(Buffer.from([1, 2, 3, 4]));
        const ticket = producer.commit(4);
        expect(ticket.cancel()).toBe(false);
        expect(alias.byteLength).toBe(0);
        const lease = take(pair.second);
        expect(Array.from(lease.segment(0))).toEqual([1, 2, 3, 4]);
        lease.release();
        expect(channel.stats().ownedAdapterCopies).toBe(0);
        channel.close();
        pair.second.close();
    });

    test("owned receive adapter records exactly one copy", async () => {
        if (!nativeAvailable()) return;
        const pair = NativeChannel.createTestPair();
        let owned: Uint8Array | undefined;
        const channel = new ShmFrameChannel({
            nativeChannel: pair.first,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    owned = frame.body.takeOwned();
                },
                onClosed: () => {},
            },
        });
        channel.beginFrames();
        publish(pair.second, responseHeader(FrameType.Response, 1n, 4), Buffer.from("once"));
        await waitUntil(() => owned !== undefined);
        expect(Buffer.from(owned ?? []).toString()).toBe("once");
        expect(channel.stats().ownedAdapterCopies).toBe(1);
        channel.close();
        pair.second.close();
    });

    test("close reports quarantine and rejects alias cleanup failure", async () => {
        const closes: { reason: FrameChannelCloseReason; error: unknown }[] = [];
        let delivered = false;
        let nativeCloseCalls = 0;
        const nativeLease = {
            header: encodeHeader(responseHeader(FrameType.Response, 1n, 5)),
            byteLength: 5,
            segmentCount: 1,
            segment: () => new Uint8Array(Buffer.from("maybe")),
            release: () => {
                throw new Error("detach failed");
            },
        } as unknown as NativeReceiveLease;
        const native = {
            startReadiness: (handler: () => void) => handler(),
            drainOne: (deliver: (lease: NativeReceiveLease) => void) => {
                if (delivered) return false;
                delivered = true;
                deliver(nativeLease);
                return true;
            },
            close: () => {
                nativeCloseCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: (reason, error) => closes.push({ reason, error }),
            },
        });
        channel.beginFrames();
        await waitUntil(() => channel.stats().activeReceiveLeases === 1);
        expect(() => channel.close()).toThrow(
            "receive lease alias state is uncertain; storage quarantined",
        );
        expect(channel.stats().activeReceiveLeases).toBe(0);
        expect(channel.stats().quarantinedBytes).toBe(5);
        expect(closes.map((entry) => entry.reason)).toEqual(["quarantined"]);
        expect(nativeCloseCalls).toBe(0);
    });

    test("produce and reserve enforce the configured frame limit before any charge", () => {
        const budget = new ByteBudget(1 << 30);
        let produceCalls = 0;
        const native = {
            produce: () => {
                produceCalls++;
            },
            reserve: () => {
                throw new Error("reserve must not be reached");
            },
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 64,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        const header = {
            ty: FrameType.Request,
            flags: 0,
            channel: 7,
            epoch: 1,
            corr: 1n,
        };
        const oversize = { byteLength: 65, fill: () => {} };
        const tooLarge = { kind: "not_sent", code: "frame_body_too_large" };
        expect(() => channel.produce(header, oversize)).toThrow(expect.objectContaining(tooLarge));
        const poisoned = { byteLength: Number.NaN, fill: () => {} };
        expect(() => channel.produce(header, poisoned)).toThrow(RangeError);
        expect(() => channel.reserve(header, 65)).toThrow(expect.objectContaining(tooLarge));
        // Nothing was charged and the native ring was never touched.
        expect(budget.used).toBe(0);
        expect(produceCalls).toBe(0);
    });

    test("an expired deadline refuses publication before any charge or native call", () => {
        const budget = new ByteBudget(1024);
        let produceCalls = 0;
        const native = {
            produce: () => {
                produceCalls++;
            },
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        const { len: _len, ...header } = responseHeader(FrameType.Request, 1n, 4);
        const body = {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        };
        let now = 0;
        const deadline = Deadline.start(10, () => now);
        now = 10;

        let caught: unknown;
        try {
            channel.produce(header, body, undefined, deadline);
        } catch (error) {
            caught = error;
        }
        expect(caught).toBeInstanceOf(HostCallError);
        expect((caught as HostCallError).kind).toBe("not_sent");
        expect((caught as HostCallError).code).toBe("deadline_expired");
        expect(produceCalls).toBe(0);
        expect(budget.used).toBe(0);
        expect(channel.isClosed()).toBe(false);

        // A live deadline publishes; a body with no deadline is unaffected.
        now = 0;
        channel.produce(header, body, undefined, deadline);
        channel.produce(header, body);
        expect(produceCalls).toBe(2);
    });

    test("close aborts outstanding reservations and returns their budget charge", () => {
        // The cap admits exactly one reservation, so a leaked charge would
        // refuse every later publication on the shared budget.
        const budget = new ByteBudget(HEADER_LEN + 4);
        let abortCalls = 0;
        let produceCalls = 0;
        const native = {
            reserve: () => ({
                segments: [new Uint8Array(new ArrayBuffer(4))],
                commit: () => {
                    throw new Error("commit must not be reached");
                },
                abort: () => {
                    abortCalls++;
                },
            }),
            produce: () => {
                produceCalls++;
            },
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const handlers = { onFrame: () => {}, onClosed: () => {} };
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 1 << 20,
            handlers,
        });
        const { len: _len, ...header } = responseHeader(FrameType.Request, 1n, 4);
        const producer = channel.reserve(header, 4);
        producer.write(Buffer.from([1, 2]));
        expect(budget.used).toBe(HEADER_LEN + 4);
        expect(channel.stats().queueHeldBytes).toBe(HEADER_LEN + 4);

        channel.close();
        expect(abortCalls).toBe(1);
        expect(budget.used).toBe(0);
        expect(channel.stats().queueHeldBytes).toBe(0);
        // The abandoned producer is retired, not left aliasing freed storage.
        let caught: unknown;
        try {
            producer.write(Buffer.from([3]));
        } catch (error) {
            caught = error;
        }
        expect(caught).toBeInstanceOf(ProducerError);
        expect((caught as ProducerError).code).toBe("producer_aborted");
        // Another channel on the same budget is admitted again.
        const sibling = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 1 << 20,
            handlers,
        });
        sibling.produce(header, { byteLength: 4, fill: () => {} });
        expect(produceCalls).toBe(1);
        expect(budget.used).toBe(0);
    });

    test("close frees a reserved ring slot without publishing it", () => {
        if (!nativeAvailable()) return;
        const pair = NativeChannel.createTestPair();
        const budget = new ByteBudget(1024);
        const channel = new ShmFrameChannel({
            nativeChannel: pair.first,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        const { len: _len, ...header } = responseHeader(FrameType.Request, 2n, 4);
        const producer = channel.reserve(header, 4);
        producer.write(Buffer.from([1, 2]));
        expect(budget.used).toBe(HEADER_LEN + 4);

        channel.close();
        expect(budget.used).toBe(0);
        expect(pair.second.drainOne(() => {})).toBe(false);
        pair.second.close();
    });

    test("concurrent start calls share one attachment", async () => {
        let connects = 0;
        let nativeCloseCalls = 0;
        const native = {
            close: () => {
                nativeCloseCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const connect = spyOn(NativeChannel, "connectSetup").mockImplementation(async () => {
            connects++;
            await new Promise((resolve) => setTimeout(resolve, 1));
            return native;
        });
        const setup = {
            setupSocket: "unused",
            key: new Uint8Array(),
            daemonId: new Uint8Array(),
            daemonVer: "0",
            timeoutMs: 1,
        };
        const options = {
            setup,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        };
        try {
            const channel = new ShmFrameChannel(options);
            const deadline = Deadline.start(1_000);
            await Promise.all([channel.start(deadline), channel.start(deadline)]);
            expect(connects).toBe(1);
            await channel.start(deadline);
            expect(connects).toBe(1);
            channel.close();
            expect(nativeCloseCalls).toBe(1);

            // Closing before `start` resolves closes the attached native channel.
            const closedEarly = new ShmFrameChannel(options);
            const pending = closedEarly.start(deadline);
            closedEarly.close();
            await expect(pending).rejects.toBeInstanceOf(HostCallError);
            expect(nativeCloseCalls).toBe(2);
        } finally {
            connect.mockRestore();
        }
    });

    test("a start caller that joins an attachment waits no longer than its own deadline", async () => {
        let connects = 0;
        let release: (() => void) | undefined;
        const native = { close: () => {}, peerClosed: () => false } as unknown as NativeChannel;
        const connect = spyOn(NativeChannel, "connectSetup").mockImplementation(async () => {
            connects++;
            await new Promise<void>((resolve) => {
                release = resolve;
            });
            return native;
        });
        try {
            const channel = new ShmFrameChannel({
                setup: {
                    setupSocket: "unused",
                    key: new Uint8Array(),
                    daemonId: new Uint8Array(),
                    daemonVer: "0",
                    timeoutMs: 1,
                },
                budget: new ByteBudget(1024),
                maxBodyLen: 1 << 20,
                handlers: { onFrame: () => {}, onClosed: () => {} },
            });
            const first = channel.start(Deadline.start(10_000));
            const joiner = channel.start(Deadline.start(1));
            let caught: unknown;
            try {
                await joiner;
            } catch (error) {
                caught = error;
            }
            expect(caught).toBeInstanceOf(HostCallError);
            expect((caught as HostCallError).code).toBe("deadline_expired");
            // The joiner's deadline does not cancel the first caller's attachment.
            expect(connects).toBe(1);
            expect(channel.isClosed()).toBe(false);
            release?.();
            await first;
            channel.close();
        } finally {
            connect.mockRestore();
        }
    });

    test("beginFrames retries after a failed readiness registration", () => {
        let attempts = 0;
        let registered = 0;
        const native = {
            startReadiness: () => {
                attempts++;
                if (attempts === 1) throw new Error("watch failed");
                registered++;
            },
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        expect(() => channel.beginFrames()).toThrow("watch failed");
        expect(channel.isClosed()).toBe(false);
        channel.beginFrames();
        expect(registered).toBe(1);
        channel.beginFrames();
        expect(attempts).toBe(2);
    });

    test("a failed native close reports quarantine and keeps the channel closed", () => {
        let nativeCloseCalls = 0;
        let produceCalls = 0;
        const closes: FrameChannelCloseReason[] = [];
        const native = {
            close: () => {
                nativeCloseCalls++;
                throw new Error("receive alias state is unknown; storage quarantined");
            },
            produce: () => {
                produceCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: (reason) => closes.push(reason) },
        });
        expect(() => channel.close()).toThrow("storage quarantined");
        expect(closes).toEqual(["quarantined"]);
        expect(channel.isClosed()).toBe(true);
        // No traffic reaches the quarantined storage and a repeated close is a no-op.
        const { len: _len, ...header } = responseHeader(FrameType.Request, 1n, 0);
        expect(() => channel.produce(header, { byteLength: 0, fill: () => {} })).toThrow(
            HostCallError,
        );
        expect(() => channel.close()).not.toThrow();
        expect(nativeCloseCalls).toBe(1);
        expect(produceCalls).toBe(0);
    });

    test("a retained lease that quarantines on release retires the channel", () => {
        const closes: FrameChannelCloseReason[] = [];
        let nativeCloseCalls = 0;
        let delivered = false;
        const nativeLease = {
            header: encodeHeader(responseHeader(FrameType.Response, 1n, 5)),
            byteLength: 5,
            segmentCount: 1,
            segment: () => new Uint8Array(Buffer.from("later")),
            release: () => {
                throw new Error("detach failed");
            },
        } as unknown as NativeReceiveLease;
        const native = {
            startReadiness: (handler: () => void) => handler(),
            drainOne: (deliver: (lease: NativeReceiveLease) => void) => {
                if (delivered) return false;
                delivered = true;
                deliver(nativeLease);
                return true;
            },
            close: () => {
                nativeCloseCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        let retained: InboundFrame | undefined;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    retained = frame;
                },
                onClosed: (reason) => closes.push(reason),
            },
        });
        channel.beginFrames();
        expect(retained).toBeDefined();
        expect(channel.isClosed()).toBe(false);

        expect(() => retained?.body.release()).toThrow("storage quarantined");
        expect(channel.isClosed()).toBe(true);
        expect(closes).toEqual(["quarantined"]);
        expect(channel.stats().quarantinedBytes).toBe(5);
        expect(channel.stats().activeReceiveLeases).toBe(0);
        expect(nativeCloseCalls).toBe(0);
    });

    test("sendControl after close is a silent no-op", () => {
        let produceCalls = 0;
        const native = {
            produce: () => {
                produceCalls++;
            },
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: () => {},
            },
        });
        channel.close();
        expect(() => channel.sendControl(responseHeader(FrameType.Pong, 1n, 0))).not.toThrow();
        expect(produceCalls).toBe(0);
    });

    test("a deadline that expires during fill, or behind it, aborts the reservation before publication", () => {
        for (const late of ["during fill", "behind it"]) {
            const budget = new ByteBudget(1 << 20);
            let publishHooks = 0;
            let fills = 0;
            let now = 0;
            const native = {
                // Mirrors the addon's order: fill, its own work on the frame, the pre-publish hook, then commit.
                produce: (
                    _header: Uint8Array,
                    capacity: number,
                    fill: (cursor: ProducerCursor) => void,
                    beforePublish: () => void,
                ) => {
                    fills++;
                    fill(new ProducerCursor([new Uint8Array(capacity)], capacity));
                    if (late === "behind it") now = 10;
                    beforePublish();
                    publishHooks++;
                },
                close: () => {},
                peerClosed: () => false,
            } as unknown as NativeChannel;
            const channel = new ShmFrameChannel({
                nativeChannel: native,
                budget,
                maxBodyLen: 1 << 20,
                handlers: { onFrame: () => {}, onClosed: () => {} },
            });
            const header = responseHeader(FrameType.Request, 1n, 4);
            const expiring = Deadline.start(10, () => now);
            const body = {
                byteLength: 4,
                fill: (cursor: ProducerCursor) => {
                    if (late === "during fill") now = 10;
                    cursor.write(new Uint8Array(4));
                },
            };

            let caught: unknown;
            const onPublish = mock(() => {});
            try {
                channel.produce(header, body, { onPublish }, expiring);
            } catch (error) {
                caught = error;
            }
            expect(caught).toBeInstanceOf(HostCallError);
            expect(caught).toMatchObject({ kind: "not_sent", code: "deadline_expired" });
            expect(fills).toBe(1);
            expect(publishHooks).toBe(0);
            expect(onPublish).not.toHaveBeenCalled();
            expect(channel.stats().publishedFrames).toBe(0);
            expect(budget.used).toBe(0);

            const open = Deadline.start(1_000, () => now);
            channel.produce(header, body, {}, open);
            expect(publishHooks).toBe(1);
            expect(channel.stats().publishedFrames).toBe(1);
        }
    });

    test("a full ring has no room, and the question for it leaves no queued frame without its wake", () => {
        let full = true;
        let armsRefused = false;
        const asked: unknown[] = [];
        const native = {
            produce: (
                _header: Uint8Array,
                capacity: number,
                fill: (cursor: ProducerCursor) => void,
                beforePublish: () => void,
            ) => {
                if (full) throw new Error(RING_FULL_MESSAGE);
                fill(new ProducerCursor([new Uint8Array(capacity)], capacity));
                beforePublish();
            },
            armCapacity: () => full && !armsRefused,
            hasCapacity: (header: Uint8Array, capacity: number) => {
                asked.push([decodeHeader(header).ty, capacity]);
                return !full;
            },
            startReadiness: () => {},
            drainOne: () => false,
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1 << 20),
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        const body = {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        };
        channel.produce(responseHeader(FrameType.Request, 1n, 4), body);
        expect(channel.hasRoom()).toBe(false);
        expect(asked.at(-1)).toEqual([FrameType.Request, 0]);
        // A wait that a signal ended asks for a retry; it is no room.
        armsRefused = true;
        expect(channel.hasRoom()).toBe(false);
        expect(channel.stats()).toMatchObject({ queuedDataFrames: 1, publishedFrames: 0 });
        full = false;
        expect(channel.hasRoom()).toBe(true);
        expect(channel.stats()).toMatchObject({ queuedDataFrames: 0, publishedFrames: 1 });
    });

    test("the question for room writes no queued frame where the peer is seen to have hung up", () => {
        let full = true;
        const produced = mock(() => {
            if (full) throw new Error(RING_FULL_MESSAGE);
        });
        const native = {
            produce: produced,
            armCapacity: () => full,
            hasCapacity: () => !full,
            startReadiness: () => {},
            drainOne: () => false,
            close: () => {},
            peerClosed: () => !full,
        } as unknown as NativeChannel;
        const closes: FrameChannelCloseReason[] = [];
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1 << 20),
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: (reason) => closes.push(reason) },
        });
        channel.beginFrames();
        const ticket = channel.produce(responseHeader(FrameType.Request, 1n, 0), {
            byteLength: 0,
            fill: () => {},
        });
        const met = produced.mock.calls.length;
        // The peer made room and went, and no readiness callback has said so yet.
        full = false;
        channel.hasRoom();
        expect(produced).toHaveBeenCalledTimes(met);
        expect(ticket.cancel()).toBe(true);
        expect(closes).toEqual(["eof"]);
    });

    test("a real ring has no room for a request behind unread control frames, and has some once the peer takes one", () => {
        if (!nativeAvailable()) return;
        // Control frames alone hold every block of their own class as well. One less of them leaves room for a control frame alone.
        for (const requests of [0, 1]) {
            const pair = NativeChannel.createTestPair();
            const channel = new ShmFrameChannel({
                nativeChannel: pair.first,
                budget: new ByteBudget(1 << 20),
                maxBodyLen: 1 << 20,
                handlers: { onFrame: () => {}, onClosed: () => {} },
            });
            channel.beginFrames();
            for (let index = requests; index < pair.descriptorDepth; index++) {
                channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
            }
            if (requests > 0) {
                const body = { byteLength: 0, fill: () => {} };
                channel.produce(responseHeader(FrameType.Request, 1n, 0), body);
            }
            expect(channel.stats().publishedFrames).toBe(pair.descriptorDepth);
            expect(channel.hasRoom()).toBe(false);
            take(pair.second).release();
            expect(channel.hasRoom()).toBe(true);
            channel.close();
            pair.second.close();
        }
    });

    test("a full ring queues the frame in order, holds its charge, and publishes on capacity readiness", () => {
        const budget = new ByteBudget(1 << 20);
        let full = true;
        let arms = 0;
        let readiness: (() => void) | undefined;
        const published: bigint[] = [];
        const native = {
            produce: (
                header: Uint8Array,
                _capacity: number,
                fill: (cursor: ProducerCursor) => void,
                beforePublish: () => void,
            ) => {
                if (full) throw new Error(RING_FULL_MESSAGE);
                fill({ write: () => {} } as unknown as ProducerCursor);
                beforePublish();
                published.push(decodeHeader(header).corr);
            },
            reserve: () => {
                throw new Error(RING_FULL_MESSAGE);
            },
            armCapacity: () => {
                arms += 1;
                return true;
            },
            startReadiness: (handler: () => void) => {
                readiness = handler;
            },
            drainOne: () => false,
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        const body = {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        };
        let publishHooks = 0;
        const first = channel.produce(responseHeader(FrameType.Request, 1n, 4), body, {
            onPublish: () => {
                publishHooks += 1;
            },
        });
        // Nothing reached the ring; the charge is held and the outbound side is parked.
        expect(publishHooks).toBe(0);
        expect(budget.used).toBe(HEADER_LEN + 4);
        expect(channel.stats().queuedDataFrames).toBe(1);
        expect(arms).toBe(1);
        // A re-arm drains the doorbell and could consume the wake the host sent for the head,
        // so a frame queued behind a parked head leaves the existing park alone.
        full = false;
        const second = channel.produce(responseHeader(FrameType.Request, 2n, 4), body);
        expect(published).toEqual([]);
        expect(channel.stats().queuedDataFrames).toBe(2);
        expect(arms).toBe(1);
        let refused: unknown;
        try {
            channel.reserve(responseHeader(FrameType.Request, 3n, 4), 4);
        } catch (error) {
            refused = error;
        }
        expect(refused).toBeInstanceOf(HostCallError);
        expect((refused as HostCallError).code).toBe("ring_full");
        expect(budget.used).toBe(2 * (HEADER_LEN + 4));
        // The readiness wake publishes the queue in order and returns every charge.
        readiness?.();
        expect(published).toEqual([1n, 2n]);
        expect(publishHooks).toBe(1);
        expect(budget.used).toBe(0);
        expect(channel.stats().queuedDataFrames).toBe(0);
        expect(first.cancel()).toBe(false);
        expect(second.cancel()).toBe(false);
        // A cancelled queued frame leaves the queue with its charge returned.
        full = true;
        const cancelled = channel.produce(responseHeader(FrameType.Request, 4n, 4), body);
        expect(cancelled.cancel()).toBe(true);
        expect(budget.used).toBe(0);
        expect(channel.stats().queuedDataFrames).toBe(0);
    });

    test("the pending publication queue is bounded and a liveness reply bypasses it", () => {
        const budget = new ByteBudget(1 << 24);
        let controlPublished = 0;
        const native = {
            produce: (header: Uint8Array) => {
                if (decodeHeader(header).ty === FrameType.Pong) {
                    controlPublished += 1;
                    return;
                }
                throw new Error(RING_FULL_MESSAGE);
            },
            armCapacity: () => true,
            startReadiness: () => {},
            drainOne: () => false,
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        const body = {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        };
        for (let index = 0; index < 64; index += 1) {
            channel.produce(responseHeader(FrameType.Request, BigInt(index + 1), 4), body);
        }
        expect(channel.stats().queuedDataFrames).toBe(64);
        let refused: unknown;
        try {
            channel.produce(responseHeader(FrameType.Request, 65n, 4), body);
        } catch (error) {
            refused = error;
        }
        expect(refused).toBeInstanceOf(HostCallError);
        expect((refused as HostCallError).code).toBe("ring_full");
        expect(budget.used).toBe(64 * (HEADER_LEN + 4));
        // A Pong publishes from the control reserve while every data frame waits.
        channel.sendControl({ ...responseHeader(FrameType.Pong, 0n, 0), len: 0 });
        expect(controlPublished).toBe(1);
        expect(channel.isClosed()).toBe(false);
        channel.close();
        expect(budget.used).toBe(0);
    });

    function parkingNative(state: { full: boolean; arm: () => boolean; peerClosed?: boolean }): {
        native: NativeChannel;
        published: bigint[];
        written: Uint8Array[];
        arms: () => number;
        readiness: () => (() => void) | undefined;
    } {
        const published: bigint[] = [];
        const written: Uint8Array[] = [];
        let arms = 0;
        let readiness: (() => void) | undefined;
        const native = {
            produce: (
                header: Uint8Array,
                _capacity: number,
                fill: (cursor: ProducerCursor) => void,
                beforePublish: () => void,
            ) => {
                if (state.full) throw new Error(RING_FULL_MESSAGE);
                fill({
                    write: (bytes: Uint8Array) => written.push(Uint8Array.from(bytes)),
                } as unknown as ProducerCursor);
                beforePublish();
                published.push(decodeHeader(header).corr);
            },
            armCapacity: () => {
                arms += 1;
                return state.arm();
            },
            startReadiness: (handler: () => void) => {
                readiness = handler;
            },
            drainOne: () => false,
            close: () => {},
            peerClosed: () => state.peerClosed === true,
        } as unknown as NativeChannel;
        return { native, published, written, arms: () => arms, readiness: () => readiness };
    }

    test("an arm that finds capacity already visible retries the queued head at once", () => {
        const budget = new ByteBudget(1 << 20);
        const state = {
            full: true,
            arm: () => {
                state.full = false;
                return false;
            },
        };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        let publishHooks = 0;
        const ticket = channel.produce(
            responseHeader(FrameType.Request, 1n, 4),
            { byteLength: 4, fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)) },
            {
                onPublish: () => {
                    publishHooks += 1;
                },
            },
        );
        expect(mock.arms()).toBe(1);
        expect(mock.published).toEqual([1n]);
        expect(publishHooks).toBe(1);
        expect(channel.stats().queuedDataFrames).toBe(0);
        expect(budget.used).toBe(0);
        expect(ticket.cancel()).toBe(false);
        expect(mock.readiness()).toBeDefined();
    });

    test("a park is rechecked after arming so a return before the arm is not lost", () => {
        const budget = new ByteBudget(1 << 20);
        const state = {
            full: true,
            arm: () => {
                state.full = false;
                return true;
            },
        };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        const ticket = channel.produce(responseHeader(FrameType.Request, 1n, 4), {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        });
        expect(mock.arms()).toBe(1);
        expect(mock.published).toEqual([1n]);
        expect(channel.stats().queuedDataFrames).toBe(0);
        expect(budget.used).toBe(0);
        expect(ticket.cancel()).toBe(false);
    });

    test("a queued frame publishes the bytes its caller supplied, not later edits to the caller's buffer", () => {
        const budget = new ByteBudget(1 << 20);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        const bytes = Uint8Array.of(1, 2, 3, 4);
        let fills = 0;
        channel.produce(responseHeader(FrameType.Request, 1n, 4), {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => {
                fills += 1;
                cursor.write(bytes);
            },
        });
        expect(channel.stats().queuedDataFrames).toBe(1);
        // The caller reuses its buffer once `produce` has returned.
        bytes.fill(9);
        state.full = false;
        mock.readiness()?.();
        expect(mock.published).toEqual([1n]);
        expect(mock.written).toEqual([Uint8Array.of(1, 2, 3, 4)]);
        expect(fills).toBe(1);
        expect(budget.used).toBe(0);
        // A fill that writes short of its declared length is refused at admission with nothing charged.
        state.full = true;
        expect(() =>
            channel.produce(responseHeader(FrameType.Request, 2n, 4), {
                byteLength: 4,
                fill: (cursor: ProducerCursor) => cursor.write(Uint8Array.of(1)),
            }),
        ).toThrow(RangeError);
        // A fractional advance cannot fake a complete fill, as on the native cursor.
        expect(() =>
            channel.produce(responseHeader(FrameType.Request, 3n, 1), {
                byteLength: 1,
                fill: (cursor: ProducerCursor) => {
                    cursor.advance(0.5);
                    cursor.advance(0.5);
                },
            }),
        ).toThrow(RangeError);
        expect(channel.stats().queuedDataFrames).toBe(0);
        expect(budget.used).toBe(0);
    });

    test("a fill that closes the channel while its frame is being queued leaves nothing queued or charged", () => {
        const budget = new ByteBudget(1 << 20);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        let refused: unknown;
        try {
            channel.produce(responseHeader(FrameType.Request, 1n, 4), {
                byteLength: 4,
                fill: (cursor: ProducerCursor) => {
                    cursor.write(new Uint8Array(4));
                    channel.close();
                },
            });
        } catch (error) {
            refused = error;
        }
        expect(refused).toBeInstanceOf(HostCallError);
        expect((refused as HostCallError).kind).toBe("not_sent");
        expect(channel.isClosed()).toBe(true);
        expect(channel.stats().queuedDataFrames).toBe(0);
        expect(budget.used).toBe(0);
    });

    test("a control enqueued from inside a queued frame's fill publishes after that frame", () => {
        const budget = new ByteBudget(1 << 20);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        channel.produce(responseHeader(FrameType.Request, 1n, 4), {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => {
                cursor.write(new Uint8Array(4));
                channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
            },
        });
        expect(channel.stats().queuedDataFrames).toBe(1);
        expect(channel.stats().queuedControlFrames).toBe(1);
        // The head still arms although the fill queued a second frame behind it.
        expect(mock.arms()).toBe(1);
        state.full = false;
        mock.readiness()?.();
        expect(mock.published).toEqual([1n, 0n]);
        expect(budget.used).toBe(0);
    });

    test("a wake that finds the peer closed retires the channel without publishing queued frames", () => {
        const budget = new ByteBudget(1 << 20);
        const closes: FrameChannelCloseReason[] = [];
        const state = { full: true, arm: () => true, peerClosed: false };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: (reason) => closes.push(reason) },
        });
        channel.beginFrames();
        const ticket = channel.produce(responseHeader(FrameType.Request, 1n, 4), {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        });
        expect(channel.stats().queuedDataFrames).toBe(1);
        // Capacity and the peer's hangup arrive in the same readiness turn.
        state.full = false;
        state.peerClosed = true;
        mock.readiness()?.();
        expect(mock.published).toEqual([]);
        expect(closes).toEqual(["eof"]);
        expect(ticket.cancel()).toBe(true);
        expect(budget.used).toBe(0);
    });

    test("a failing fill that queued a frame behind itself leaves that frame pumped", async () => {
        const budget = new ByteBudget(1 << 20);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        expect(() =>
            channel.produce(responseHeader(FrameType.Request, 1n, 4), {
                byteLength: 4,
                fill: (cursor: ProducerCursor) => {
                    channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
                    cursor.write(new Uint8Array(1));
                },
            }),
        ).toThrow(RangeError);
        expect(channel.stats().queuedDataFrames).toBe(0);
        expect(channel.stats().queuedControlFrames).toBe(1);
        await new Promise<void>((resolve) => setImmediate(resolve));
        // The exposed head has parked on capacity, so a host return can publish it.
        expect(mock.arms()).toBe(1);
        state.full = false;
        mock.readiness()?.();
        expect(mock.published).toEqual([0n]);
        expect(budget.used).toBe(0);
    });

    test("queued data that fills the byte budget cannot refuse a Pong", () => {
        const budget = new ByteBudget(HEADER_LEN + 4);
        const closes: FrameChannelCloseReason[] = [];
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: (reason) => closes.push(reason) },
        });
        channel.beginFrames();
        channel.produce(responseHeader(FrameType.Request, 1n, 4), {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        });
        expect(budget.used).toBe(budget.cap);
        state.full = false;
        channel.sendControl(responseHeader(FrameType.Pong, 7n, 0));
        expect(closes).toEqual([]);
        expect(mock.published).toEqual([7n]);
        expect(channel.stats().queuedDataFrames).toBe(1);
        expect(budget.used).toBe(budget.cap);
    });

    test("cancelling the queue head publishes its successor without a readiness wake", async () => {
        const budget = new ByteBudget(1 << 20);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        const body = {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        };
        const head = channel.produce(responseHeader(FrameType.Request, 1n, 4), body);
        state.full = false;
        channel.produce(responseHeader(FrameType.Request, 2n, 4), body);
        expect(channel.stats().queuedDataFrames).toBe(2);
        expect(head.cancel()).toBe(true);
        await new Promise<void>((resolve) => setImmediate(resolve));
        expect(mock.published).toEqual([2n]);
        expect(channel.stats().queuedDataFrames).toBe(0);
        expect(budget.used).toBe(0);
    });

    test("queued data cannot refuse a Cancel or Goodbye, and control admission has its own bound", () => {
        const budget = new ByteBudget(1 << 24);
        const closes: FrameChannelCloseReason[] = [];
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: (reason) => closes.push(reason) },
        });
        channel.beginFrames();
        const body = {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        };
        for (let index = 0; index < 63; index += 1) {
            channel.produce(responseHeader(FrameType.Request, BigInt(index + 1), 4), body);
        }
        channel.produce(responseHeader(FrameType.Request, 64n, 0), {
            byteLength: 0,
            fill: () => {},
        });
        expect(channel.stats().queuedDataFrames).toBe(64);
        expect(channel.stats().queuedControlFrames).toBe(0);
        expect(() => channel.produce(responseHeader(FrameType.Request, 65n, 4), body)).toThrow(
            HostCallError,
        );

        for (let index = 0; index < 16; index += 1) {
            channel.sendControl(responseHeader(FrameType.Cancel, BigInt(index + 1), 0));
        }
        expect(channel.isClosed()).toBe(false);
        expect(channel.stats().queuedControlFrames).toBe(16);
        let refusedCancel: unknown;
        try {
            channel.sendControl(responseHeader(FrameType.Cancel, 17n, 0));
        } catch (error) {
            refusedCancel = error;
        }
        expect((refusedCancel as HostCallError).code).toBe("ring_full");
        expect(channel.isClosed()).toBe(false);
        for (let index = 0; index < 16; index += 1) {
            channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
        }
        expect(channel.stats().queuedControlFrames).toBe(32);
        expect(channel.isClosed()).toBe(false);
        expect(budget.used).toBe(63 * (HEADER_LEN + 4) + 33 * HEADER_LEN);
        expect(channel.takesControl()).toBe(false);

        state.full = false;
        mock.readiness()?.();
        expect(mock.published.length).toBe(96);
        expect(mock.published.slice(0, 64)).toEqual(
            Array.from({ length: 64 }, (_, index) => BigInt(index + 1)),
        );
        expect(mock.published.slice(64, 80)).toEqual(
            Array.from({ length: 16 }, (_, index) => BigInt(index + 1)),
        );
        expect(channel.stats().queuedControlFrames).toBe(0);
        expect(channel.takesControl()).toBe(true);
        expect(budget.used).toBe(0);

        state.full = true;
        for (let index = 0; index < 32; index += 1) {
            channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
        }
        expect(channel.isClosed()).toBe(false);
        channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
        expect(closes).toEqual(["control_exhausted"]);
        expect(budget.used).toBe(0);
    });

    test("a channel whose waiting data holds the memory takes no control frame, and says so without closing", () => {
        const budget = new ByteBudget(2 * HEADER_LEN + 3);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        expect(channel.takesControl()).toBe(true);
        channel.produce(responseHeader(FrameType.Request, 1n, 4), {
            byteLength: 4,
            fill: (cursor) => cursor.write(new Uint8Array(4)),
        });
        expect(channel.takesControl()).toBe(false);
        expect(channel.isClosed()).toBe(false);
        state.full = false;
        mock.readiness()?.();
        expect(channel.takesControl()).toBe(true);
        channel.close();
        expect(channel.takesControl()).toBe(false);
    });

    test("flush waits for queued frames to publish or for its deadline, so a close does not drop a waiting Goodbye", async () => {
        const budget = new ByteBudget(1 << 20);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        channel.produce(responseHeader(FrameType.Request, 1n, 4), {
            byteLength: 4,
            fill: (cursor: ProducerCursor) => cursor.write(new Uint8Array(4)),
        });
        channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
        expect(channel.stats().queuedControlFrames).toBe(1);

        let settled = false;
        const flushed = channel.flush(Deadline.start(5_000)).then(() => {
            settled = true;
        });
        await new Promise<void>((resolve) => setTimeout(resolve, 5));
        // The Goodbye waits behind data, so flush remains pending.
        expect(settled).toBe(false);
        state.full = false;
        mock.readiness()?.();
        await flushed;
        expect(mock.published).toEqual([1n, 0n]);
        channel.close();

        // Flush resolves at its deadline while capacity stays unavailable.
        const stalled = new ShmFrameChannel({
            nativeChannel: parkingNative({ full: true, arm: () => true }).native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        stalled.beginFrames();
        stalled.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
        stalled.produce(responseHeader(FrameType.Request, 1n, 0), {
            byteLength: 0,
            fill: () => {},
        });
        await stalled.flush(Deadline.start(1));
        expect(stalled.stats().queuedDataFrames).toBe(1);
        stalled.close();
        expect(budget.used).toBe(0);
    });

    test("queued Goodbyes do not consume the Cancel allowance", () => {
        const budget = new ByteBudget(1 << 20);
        const state = { full: true, arm: () => true };
        const mock = parkingNative(state);
        const channel = new ShmFrameChannel({
            nativeChannel: mock.native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        for (let index = 0; index < 16; index += 1) {
            channel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0));
        }
        expect(channel.stats().queuedControlFrames).toBe(16);
        for (let index = 0; index < 16; index += 1) {
            channel.sendControl(responseHeader(FrameType.Cancel, BigInt(index + 1), 0));
        }
        expect(channel.stats().queuedControlFrames).toBe(32);
        expect(() => channel.sendControl(responseHeader(FrameType.Cancel, 17n, 0))).toThrow(
            HostCallError,
        );
        expect(channel.isClosed()).toBe(false);
        state.full = false;
        mock.readiness()?.();
        expect(mock.published.length).toBe(32);
        expect(channel.stats().queuedControlFrames).toBe(0);
        expect(budget.used).toBe(0);
        channel.close();
    });

    test("a control frame that cannot publish retires the channel", () => {
        let produceCalls = 0;
        let nativeCloseCalls = 0;
        const closes: { reason: FrameChannelCloseReason; error: unknown }[] = [];
        const native = {
            produce: () => {
                produceCalls++;
                throw new Error(RING_FULL_MESSAGE);
            },
            close: () => {
                nativeCloseCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: (reason, error) => closes.push({ reason, error }),
            },
        });
        expect(() => channel.sendControl(responseHeader(FrameType.Pong, 1n, 0))).not.toThrow();
        expect(produceCalls).toBe(1);
        expect(channel.isClosed()).toBe(true);
        expect(nativeCloseCalls).toBe(1);
        expect(closes.map((entry) => entry.reason)).toEqual(["control_exhausted"]);
        expect((closes[0] as { error: HostCallError }).error.code).toBe("ring_full");
    });

    test("control frames are charged to the shared budget and refusal retires the channel", () => {
        const closes: { reason: FrameChannelCloseReason; error: unknown }[] = [];
        let charged = -1;
        const budget = new ByteBudget(HEADER_LEN);
        const native = {
            produce: () => {
                charged = budget.used;
            },
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: (reason, error) => closes.push({ reason, error }),
            },
        });
        channel.sendControl(responseHeader(FrameType.Pong, 1n, 0));
        expect(charged).toBe(HEADER_LEN);
        expect(budget.used).toBe(0);
        expect(channel.isClosed()).toBe(false);

        // An outstanding reservation that holds the whole cap leaves no room for a
        // Goodbye header; that control refusal is control exhaustion. A Pong is exempt.
        const starved = new ByteBudget(HEADER_LEN);
        starved.charge(HEADER_LEN);
        const starvedChannel = new ShmFrameChannel({
            nativeChannel: native,
            budget: starved,
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: (reason, error) => closes.push({ reason, error }),
            },
        });
        starvedChannel.sendControl(responseHeader(FrameType.Pong, 2n, 0));
        expect(starvedChannel.isClosed()).toBe(false);
        expect(starved.used).toBe(HEADER_LEN);
        expect(() =>
            starvedChannel.sendControl(responseHeader(FrameType.Goodbye, 0n, 0)),
        ).not.toThrow();
        expect(starvedChannel.isClosed()).toBe(true);
        expect(closes.map((entry) => entry.reason)).toEqual(["control_exhausted"]);
        expect((closes[0] as { error: HostCallError }).error.code).toBe("memory_cap");
    });

    test("the channel is closed before onClosed runs so a callback publish is refused", () => {
        let produceCalls = 0;
        let insideHandler: unknown;
        let closedInsideHandler = false;
        const native = {
            drainOne: () => {
                throw new Error("shared-memory receive failed");
            },
            startReadiness: (handler: () => void) => handler(),
            produce: () => {
                produceCalls++;
            },
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const { len: _len, ...header } = responseHeader(FrameType.Request, 1n, 0);
        const channel: ShmFrameChannel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: () => {
                    closedInsideHandler = channel.isClosed();
                    try {
                        channel.produce(header, { byteLength: 0, fill: () => {} });
                    } catch (error) {
                        insideHandler = error;
                    }
                    channel.sendControl(responseHeader(FrameType.Pong, 1n, 0));
                },
            },
        });
        channel.beginFrames();
        expect(closedInsideHandler).toBe(true);
        expect(insideHandler).toBeInstanceOf(HostCallError);
        expect(produceCalls).toBe(0);
    });

    test("a failed native abort retires the channel instead of leaving the slot reserved", () => {
        const closes: FrameChannelCloseReason[] = [];
        const budget = new ByteBudget(1024);
        let nativeCloseCalls = 0;
        const native = {
            reserve: () => ({
                segments: [new Uint8Array(new ArrayBuffer(4))],
                commit: () => {},
                abort: () => {
                    throw new Error("native channel is busy");
                },
            }),
            close: () => {
                nativeCloseCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget,
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: (reason) => closes.push(reason) },
        });
        const { len: _len, ...header } = responseHeader(FrameType.Request, 1n, 4);
        const producer = channel.reserve(header, 4);
        expect(() => producer.abort()).toThrow("native channel is busy");
        expect(channel.isClosed()).toBe(true);
        expect(closes).toEqual(["quarantined"]);
        expect(budget.used).toBe(0);
        expect(channel.stats().queueHeldBytes).toBe(0);
        expect(nativeCloseCalls).toBe(0);
    });

    test("a queued send copies once at admission and not again at publication", () => {
        let full = true;
        let readiness: (() => void) | undefined;
        const native = {
            produce: (
                _header: Uint8Array,
                _capacity: number,
                fill: (cursor: ProducerCursor) => void,
            ) => {
                if (full) throw new Error(RING_FULL_MESSAGE);
                fill({ write: () => {} } as unknown as ProducerCursor);
            },
            armCapacity: () => true,
            startReadiness: (handler: () => void) => {
                readiness = handler;
            },
            drainOne: () => false,
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: { onFrame: () => {}, onClosed: () => {} },
        });
        channel.beginFrames();
        const frame = { header: responseHeader(FrameType.Request, 1n, 2), body: new Uint8Array(2) };
        // A queued send copies once, at admission, into the bytes it later publishes.
        channel.send(frame);
        channel.send(frame);
        expect(channel.stats().ownedAdapterCopies).toBe(2);
        expect(channel.stats().queuedDataFrames).toBe(2);
        full = false;
        readiness?.();
        expect(channel.stats().ownedAdapterCopies).toBe(2);
        expect(channel.stats().queuedDataFrames).toBe(0);
    });

    test("a saturated outbound ring cannot block inbound readiness", async () => {
        if (!nativeAvailable()) return;
        const pair = NativeChannel.createTestPair();
        const received: bigint[] = [];
        const channel = new ShmFrameChannel({
            nativeChannel: pair.first,
            budget: new ByteBudget(1 << 20),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    received.push(frame.header.corr);
                    frame.body.release();
                },
                onClosed: () => {},
            },
        });
        channel.beginFrames();
        const body = { byteLength: 0, fill: () => {} };
        for (let index = 0; index < pair.descriptorDepth; index++) {
            channel.produce(responseHeader(FrameType.Request, BigInt(index + 1), 0), body);
        }
        publish(pair.second, responseHeader(FrameType.Response, 99n, 0), new Uint8Array());

        // The frame past ordinary headroom waits in the queue with its charge held; inbound
        // readiness still drains while it waits.
        let publishHooks = 0;
        const ticket = channel.produce(responseHeader(FrameType.Request, 100n, 0), body, {
            onPublish: () => {
                publishHooks += 1;
            },
        });
        expect(channel.stats().queuedControlFrames + channel.stats().queuedDataFrames).toBe(1);
        expect(publishHooks).toBe(0);
        await waitUntil(() => received.length === 1);
        expect(received).toEqual([99n]);
        expect(publishHooks).toBe(0);

        // A peer consumption alone is capacity readiness: the reactor wakes the channel and the
        // queued frame publishes with no inbound data and no timer.
        let drained = false;
        pair.second.drainOne((lease) => {
            drained = true;
            lease.release();
        });
        expect(drained).toBe(true);
        await waitUntil(() => publishHooks === 1);
        expect(channel.stats().queuedDataFrames + channel.stats().queuedControlFrames).toBe(0);
        expect(ticket.cancel()).toBe(false);

        channel.close();
        pair.second.close();
    });

    test("a dropped setup socket retires the channel as eof after draining", async () => {
        const closes: { reason: FrameChannelCloseReason; error: unknown }[] = [];
        const frames: EnvelopeHeader[] = [];
        let peerAlive = true;
        let pending = true;
        let ready: (() => void) | undefined;
        const nativeLease = {
            header: encodeHeader(responseHeader(FrameType.Response, 7n, 4)),
            byteLength: 4,
            segmentCount: 1,
            segment: () => new Uint8Array(Buffer.from("last")),
            release: () => {},
        } as unknown as NativeReceiveLease;
        const native = {
            drainOne: (deliver: (lease: NativeReceiveLease) => void) => {
                if (!pending) return false;
                pending = false;
                deliver(nativeLease);
                return true;
            },
            startReadiness: (callback: () => void) => {
                ready = callback;
                callback();
            },
            close: () => {},
            peerClosed: () => !peerAlive,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    frames.push(frame.header);
                    frame.body.release();
                },
                onClosed: (reason, error) => closes.push({ reason, error }),
            },
        });
        channel.beginFrames();
        await waitUntil(() => frames.length === 1);
        expect(closes).toEqual([]);

        peerAlive = false;
        ready?.();
        await waitUntil(() => closes.length === 1);
        // The frame that was already in the ring is delivered before the
        // connection retires, so a graceful Goodbye is never lost.
        expect(frames).toHaveLength(1);
        expect(closes[0]?.reason).toBe("eof");
        expect(channel.isClosed()).toBe(true);
    });

    test("setup EOF waits for every frame beyond one drain budget", async () => {
        const closes: FrameChannelCloseReason[] = [];
        const received: bigint[] = [];
        const native = {
            drainOne: drainFrom(emptyLeases(65)),
            startReadiness: (callback: () => void) => callback(),
            close: () => {},
            peerClosed: () => true,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    received.push(frame.header.corr);
                    frame.body.release();
                },
                onClosed: (reason) => closes.push(reason),
            },
        });

        channel.beginFrames();
        expect(received).toHaveLength(64);
        expect(closes).toEqual([]);
        await waitUntil(() => closes.length === 1);
        expect(received).toHaveLength(65);
        expect(closes).toEqual(["eof"]);
    });

    test("sustained inbound traffic yields to the macrotask queue between drain batches", async () => {
        // total exceeds the synchronous and microtask drain capacity.
        const total = 64 * 18;
        const received: bigint[] = [];
        const native = {
            drainOne: drainFrom(emptyLeases(total)),
            startReadiness: (callback: () => void) => callback(),
            close: () => {},
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    received.push(frame.header.corr);
                    frame.body.release();
                },
                onClosed: () => {},
            },
        });
        let drainedAtMacrotask = -1;
        setImmediate(() => {
            drainedAtMacrotask = received.length;
        });

        channel.beginFrames();
        await waitUntil(() => received.length === total);
        expect(drainedAtMacrotask).toBeGreaterThan(0);
        expect(drainedAtMacrotask).toBeLessThan(total);
        channel.close();
    });

    test("an owner close inside onFrame retires the channel without a detected close", () => {
        const closes: FrameChannelCloseReason[] = [];
        const received: bigint[] = [];
        const leases = emptyLeases(2);
        let nativeClosed = false;
        let drainsAfterClose = 0;
        const native = {
            drainOne: (deliver: (lease: NativeReceiveLease) => void) => {
                // Reject drain attempts after `close` to detect post-close draining.
                if (nativeClosed) {
                    drainsAfterClose++;
                    throw new Error("native channel is closed");
                }
                return drainFrom(leases)(deliver);
            },
            startReadiness: (callback: () => void) => callback(),
            close: () => {
                nativeClosed = true;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    received.push(frame.header.corr);
                    frame.body.release();
                    channel.close();
                },
                onClosed: (reason) => closes.push(reason),
            },
        });

        channel.beginFrames();
        expect(received).toEqual([1n]);
        expect(channel.isClosed()).toBe(true);
        expect(drainsAfterClose).toBe(0);
        // Owner closes are not channel-detected closes.
        expect(closes).toEqual([]);
    });

    test("a throwing onClosed handler still retires the channel and its native handle", () => {
        let nativeCloseCalls = 0;
        const native = {
            drainOne: () => {
                throw new Error("shared-memory receive failed");
            },
            // Mirrors the addon's dispatch: a handler that throws is
            // unregistered and its owner is told through onDropped.
            startReadiness: (handler: () => void, onDropped?: (error: unknown) => void) => {
                try {
                    handler();
                } catch (error) {
                    onDropped?.(error);
                }
            },
            close: () => {
                nativeCloseCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: () => {
                    throw new Error("handler bug");
                },
            },
        });

        expect(() => channel.beginFrames()).not.toThrow();
        expect(channel.isClosed()).toBe(true);
        expect(nativeCloseCalls).toBe(1);
    });

    test("a dropped readiness registration fail-closes the channel", () => {
        const closes: FrameChannelCloseReason[] = [];
        let nativeCloseCalls = 0;
        const native = {
            startReadiness: (_handler: () => void, onDropped?: (error: unknown) => void) => {
                onDropped?.(new Error("readiness handler threw"));
            },
            close: () => {
                nativeCloseCalls++;
            },
            peerClosed: () => false,
        } as unknown as NativeChannel;
        const channel = new ShmFrameChannel({
            nativeChannel: native,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: (reason) => closes.push(reason),
            },
        });

        channel.beginFrames();
        expect(channel.isClosed()).toBe(true);
        expect(nativeCloseCalls).toBe(1);
        expect(closes).toEqual(["protocol_violation"]);
    });

    test("handler throw releases JSON lease before fail-close", async () => {
        if (!nativeAvailable()) return;
        const pair = NativeChannel.createTestPair();
        let alias: Uint8Array | undefined;
        const channel = new ShmFrameChannel({
            nativeChannel: pair.first,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: (frame) => {
                    alias = frame.body.segment(0);
                    throw new Error("decode failed");
                },
                onClosed: () => {},
            },
        });
        channel.beginFrames();
        publish(pair.second, responseHeader(FrameType.Response, 1n, 2), Buffer.from("{}"));
        await new Promise((resolve) => setTimeout(resolve, 10));
        expect(channel.isClosed()).toBe(true);
        expect(alias?.byteLength).toBe(0);
        pair.second.close();
    });

    test("a mismatched header length is rejected before publication and role-invalid input closes", async () => {
        if (!nativeAvailable()) return;
        const pair = NativeChannel.createTestPair();
        const encoded = encodeHeader(responseHeader(FrameType.Response, 1n, 0));
        encoded[0] = 1;
        expect(() => pair.second.produce(encoded, 0, () => {})).toThrow();
        expect(pair.first.drainOne(() => {})).toBe(false);
        pair.first.close();
        pair.second.close();

        const rolePair = NativeChannel.createTestPair();
        const closes: FrameChannelCloseReason[] = [];
        const channel = new ShmFrameChannel({
            nativeChannel: rolePair.first,
            budget: new ByteBudget(1024),
            maxBodyLen: 1 << 20,
            handlers: {
                onFrame: () => {},
                onClosed: (reason) => closes.push(reason),
            },
        });
        channel.beginFrames();
        publish(rolePair.second, responseHeader(FrameType.Request, 1n, 0), new Uint8Array());
        await waitUntil(() => closes.length === 1);
        expect(closes).toEqual(["role_violation"]);
        expect(channel.isClosed()).toBe(true);
        rolePair.second.close();
    });

    test("correlations settle out of order without crossing requests", async () => {
        if (!nativeAvailable()) return;
        const { generation, peer } = await generationHarness();
        try {
            const first = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            const firstSent = take(peer);
            firstSent.release();
            const second = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            const secondSent = take(peer);
            secondSent.release();
            expect(second.correlation).toBe(first.correlation + 1n);

            publish(
                peer,
                responseHeader(FrameType.Response, second.correlation, 12),
                Buffer.from('{"id":"two"}'),
            );
            publish(
                peer,
                responseHeader(FrameType.Response, first.correlation, 12),
                Buffer.from('{"id":"one"}'),
            );
            expect((await first.result).body).toMatchObject({ value: { id: "one" } });
            expect((await second.result).body).toMatchObject({ value: { id: "two" } });
        } finally {
            generation.retire("owner_close");
            peer.close();
        }
    });

    test("deadline after ring publication is outcome_unknown and late terminal is dropped", async () => {
        if (!nativeAvailable()) return;
        const { generation, peer } = await generationHarness();
        try {
            const request = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from("{}"),
                deadline: Deadline.start(20),
            });
            take(peer).release();
            await expect(request.result).rejects.toMatchObject({
                kind: "outcome_unknown",
                code: "deadline_expired",
            });

            publish(
                peer,
                responseHeader(FrameType.Response, request.correlation, 2),
                Buffer.from("{}"),
            );
            await waitUntil(() => generation.stats().droppedFrames === 1);
            expect(generation.isRetired()).toBe(false);
        } finally {
            generation.retire("owner_close");
            peer.close();
        }
    });

    test("abort after ring publication is outcome_unknown and cleanup waits for terminal", async () => {
        if (!nativeAvailable()) return;
        const { generation, peer } = await generationHarness();
        try {
            const request = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            take(peer).release();
            const cleanup = request.abort().cleanup;
            await expect(request.result).rejects.toMatchObject({ kind: "outcome_unknown" });
            publish(
                peer,
                responseHeader(FrameType.Response, request.correlation, 2),
                Buffer.from("{}"),
            );
            await cleanup;
            expect(generation.stats().pendingRequests).toBe(0);
        } finally {
            generation.retire("owner_close");
            peer.close();
        }
    });

    test("connection Goodbye makes possible sends unknown and later sends not_sent", async () => {
        if (!nativeAvailable()) return;
        const { generation, peer } = await generationHarness();
        try {
            const request = generation.request({
                channel: 7,
                epoch: 1,
                body: Buffer.from("{}"),
                deadline: Deadline.start(2_000),
            });
            take(peer).release();
            publish(
                peer,
                {
                    len: 0,
                    ty: FrameType.Goodbye,
                    flags: 0,
                    channel: 0,
                    epoch: 0,
                    corr: 0n,
                },
                new Uint8Array(),
            );
            await expect(request.result).rejects.toMatchObject({ kind: "outcome_unknown" });
            const info = await generation.retired;
            expect(info.reason).toBe("connection_goodbye");
            expect(() =>
                generation.request({
                    channel: 7,
                    epoch: 1,
                    body: Buffer.from("{}"),
                    deadline: Deadline.start(2_000),
                }),
            ).toThrow(HostCallError);
            try {
                generation.request({
                    channel: 7,
                    epoch: 1,
                    body: Buffer.from("{}"),
                    deadline: Deadline.start(2_000),
                });
            } catch (error) {
                expect(error).toMatchObject({ kind: "not_sent", code: "connection_retired" });
            }
        } finally {
            peer.close();
        }
    });
});
