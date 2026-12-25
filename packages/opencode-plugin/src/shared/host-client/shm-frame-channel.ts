import {
    isRingFullError,
    NativeChannel,
    type NativeProducerReservation,
    type NativeReceiveLease,
    type NativeSetupOptions,
    type ProducerCursor,
} from "@eidnara/shm-native";
import { armExpiryTimer, type Deadline } from "./deadline";
import { HostCallError } from "./errors";
import {
    BoundedFrameProducer,
    type ByteBudget,
    CopyCounter,
    type DirectFrameBody,
    type FrameChannelCloseReason,
    type FrameChannelHandlers,
    type FrameChannelStats,
    type FrameProducerCursor,
    type FrameSendHooks,
    type FrameSendTicket,
    headerViolation,
    type OutboundFrame,
    type ProducerFrameHeader,
    ReceiveLease,
    type SetupFrameChannel,
} from "./frame-channel";
import { decodeHeader, type EnvelopeHeader, encodeHeader, FrameType, HEADER_LEN } from "./protocol";

class InboundFrameError extends Error {
    constructor(
        readonly reason: "protocol_violation" | "role_violation",
        message: string,
    ) {
        super(message);
    }
}

export interface ShmFrameChannelOptions {
    /** Injected only by unit tests; production attaches through `setup`. */
    nativeChannel?: NativeChannel;
    setup?: NativeSetupOptions;
    budget: ByteBudget;
    maxBodyLen: number;
    handlers: FrameChannelHandlers;
}

/** Frames delivered per readiness turn before the drain yields. */
const DRAIN_BATCH_FRAMES = 64;

/**
 * Microtasks run ahead of timers and I/O, so a peer that keeps the ring
 * non-empty would hold the event loop for as long as it publishes if every
 * batch re-armed as a microtask. The addon's readiness dispatch applies the
 * same budget.
 */
const DRAIN_MICROTASK_BUDGET = 16;

/** Data frames beyond this count are refused as `ring_full` so a stalled host cannot grow the queue. */
const PENDING_PUBLICATION_FRAMES = 64;

/**
 * Control frames wait in a separate bounded reserve so a data backlog cannot refuse them.
 * `Cancel` admits only up to `PENDING_CANCEL_FRAMES` so best-effort cleanup cannot exhaust
 * the reserve a `Goodbye` needs.
 */
const PENDING_CONTROL_FRAMES = 32;
const PENDING_CANCEL_FRAMES = PENDING_CONTROL_FRAMES / 2;

/**
 * Consecutive immediate retries after `armCapacity` reports capacity already visible. A
 * class other than the one that freed can stay exhausted, so the retry yields to the loop
 * after this many rounds instead of spinning.
 */
const PUMP_REARM_ROUNDS = 8;

/** Writes a deferred frame's body into private bytes so the caller may reuse its buffer. */
class SnapshotCursor implements FrameProducerCursor {
    written = 0;

    constructor(private readonly bytes: Uint8Array) {}

    get remaining(): number {
        return this.bytes.byteLength - this.written;
    }

    view(): Uint8Array {
        return this.bytes.subarray(this.written);
    }

    advance(count: number): void {
        if (!Number.isSafeInteger(count) || count < 0 || count > this.remaining) {
            throw new RangeError("producer overflow");
        }
        this.written += count;
    }

    write(source: Uint8Array): void {
        if (source.byteLength > this.remaining) throw new RangeError("producer overflow");
        this.bytes.set(source, this.written);
        this.written += source.byteLength;
    }
}

interface PendingPublication {
    header: ProducerFrameHeader;
    body: DirectFrameBody;
    hooks?: FrameSendHooks;
    deadline?: Deadline;
    reservedBytes: number;
    /** `true` for a frame admitted from the control reserve rather than the data queue. */
    control: boolean;
    /** `publishing` covers the native call, whose `fill` runs caller code that may cancel. */
    state: "queued" | "publishing" | "published" | "dropped";
}

/** A pure-header liveness reply; the only frame that publishes past queued data (§6.3). */
function isLivenessControl(header: ProducerFrameHeader, byteLength: number): boolean {
    return byteLength === 0 && header.ty === FrameType.Pong;
}

/** Only pure-header `Cancel`, `Ping`, and `Goodbye` use the control reserve (wire doc §11). */
function isReservedControl(header: ProducerFrameHeader, byteLength: number): boolean {
    return (
        byteLength === 0 &&
        (header.ty === FrameType.Cancel ||
            header.ty === FrameType.Ping ||
            header.ty === FrameType.Goodbye)
    );
}

/** A full ring is backpressure, so callers may retry rather than fail the route. */
function ringFullError(cause: unknown): HostCallError {
    return new HostCallError(
        "not_sent",
        "shared-memory ring has no capacity for this frame",
        "ring_full",
        cause,
    );
}

/** The body was filled but not committed, so the frame provably never reached the ring. */
function deadlineExpiredError(cause?: unknown): HostCallError {
    return new HostCallError(
        "not_sent",
        "request deadline expired before publication",
        "deadline_expired",
        cause,
    );
}

export class ShmFrameChannel implements SetupFrameChannel {
    private native: NativeChannel | null;
    /** In-flight attachment shared by concurrent `start` callers. */
    private starting: Promise<void> | null = null;
    private readonly copies = new CopyCounter();
    private readinessStarted = false;
    private drainScheduled = false;
    private consecutiveMicrotaskDrains = 0;
    private closed = false;
    private readonly receiveLeases = new Set<ReceiveLease>();
    /** Producers whose budget charge is still held. */
    private readonly producers = new Set<BoundedFrameProducer>();
    /**
     * Frames admitted in order but not yet published because their inventory was exhausted.
     * The head is retried on every readiness wake; capacity readiness is armed while the
     * queue is non-empty, so a host return alone resumes publication.
     */
    private readonly pendingPublications: PendingPublication[] = [];
    private queuedControlFrames = 0;
    private queuedCancelFrames = 0;
    private readonly flushWaiters = new Set<() => void>();
    private pumpScheduled = false;
    private quarantinedBytes = 0;
    private heldBytes = 0;
    private publishedFrames = 0;

    constructor(private readonly options: ShmFrameChannelOptions) {
        if (!options.nativeChannel && !options.setup) {
            throw new Error("shared-memory channel requires an attachment");
        }
        this.native = options.nativeChannel ?? null;
    }

    async start(deadline: Deadline): Promise<void> {
        if (this.closed) {
            throw new HostCallError("not_sent", "shared-memory channel closed");
        }
        if (this.native) return;
        // A second `start` while the first attachment is in flight joins it;
        // a separate `connectSetup` would leave one native channel unowned.
        // Each caller still waits no longer than its own deadline.
        this.starting ??= this.attach(deadline).finally(() => {
            this.starting = null;
        });
        await ShmFrameChannel.within(
            this.starting,
            deadline,
            "shared-memory setup deadline expired",
        );
    }

    /** Rejects once `deadline` passes; `work` keeps running for its other awaiters. */
    private static async within<T>(
        work: Promise<T>,
        deadline: Deadline,
        message: string,
    ): Promise<T> {
        let cancel = (): void => {};
        const expiry = new Promise<never>((_, reject) => {
            cancel = armExpiryTimer(deadline, () =>
                reject(new HostCallError("not_sent", message, "deadline_expired")),
            );
        });
        try {
            return await Promise.race([work, expiry]);
        } finally {
            cancel();
        }
    }

    private async attach(deadline: Deadline): Promise<void> {
        const setup = this.options.setup;
        if (!setup) throw new Error("shared-memory setup is missing");
        if (deadline.remainingMs() <= 0) {
            throw new HostCallError(
                "not_sent",
                "shared-memory setup deadline expired",
                "deadline_expired",
            );
        }
        const native = await NativeChannel.connectSetup({
            ...setup,
            timeoutMs: Math.max(1, Math.ceil(deadline.remainingMs())),
        });
        if (this.closed) {
            native.close();
            throw new HostCallError("not_sent", "shared-memory channel closed");
        }
        this.native = native;
    }

    beginFrames(): void {
        if (this.readinessStarted) return;
        this.attached().startReadiness(
            () => this.drainReady(),
            (error) => {
                // The addon unregisters a readiness handler that threw and
                // never wakes it again, so the channel must not stay open.
                if (this.closed) return;
                this.failClose("protocol_violation", error);
            },
        );
        // Set after registration so a failed `startReadiness` stays retryable.
        this.readinessStarted = true;
        // Frames queued before readiness existed had nothing to wake them.
        this.pumpPending();
    }

    produce(
        header: ProducerFrameHeader,
        body: DirectFrameBody,
        hooks?: FrameSendHooks,
        deadline?: Deadline,
    ): FrameSendTicket {
        if (this.closed) throw new HostCallError("not_sent", "shared-memory channel closed");
        this.assertBodyBounds(body.byteLength);
        // The native ring's fixed capacity is not the configured aggregate
        // cap: admission consults the shared budget so an over-cap body is
        // refused with `memory_cap`. The
        // charge covers the synchronous publication window and is returned
        // once the ring owns the bytes.
        const reservedBytes = HEADER_LEN + body.byteLength;
        this.admitPublication(reservedBytes, isLivenessControl(header, body.byteLength));
        // A liveness reply takes the control reserve and never waits behind data. Every other
        // frame keeps admission order: it publishes now only when nothing is queued ahead of
        // it, and otherwise waits its turn for capacity.
        if (!isLivenessControl(header, body.byteLength) && this.pendingPublications.length > 0) {
            return this.enqueuePublication(header, body, hooks, deadline, reservedBytes);
        }
        let published: FrameSendTicket;
        try {
            published = this.publishFrame(header, body, hooks, deadline);
        } catch (error) {
            if (
                error instanceof HostCallError &&
                error.code === "ring_full" &&
                !isLivenessControl(header, body.byteLength)
            ) {
                return this.enqueuePublication(header, body, hooks, deadline, reservedBytes);
            }
            this.releasePublication(reservedBytes);
            throw error;
        }
        this.releasePublication(reservedBytes);
        return published;
    }

    /** A queued frame retains `reservedBytes` until publication, cancellation, or expiry. */
    private enqueuePublication(
        header: ProducerFrameHeader,
        body: DirectFrameBody,
        hooks: FrameSendHooks | undefined,
        deadline: Deadline | undefined,
        reservedBytes: number,
    ): FrameSendTicket {
        const control = isReservedControl(header, body.byteLength);
        const cancel = control && header.ty === FrameType.Cancel;
        const refused = control
            ? this.queuedControlFrames >= PENDING_CONTROL_FRAMES ||
              (cancel && this.queuedCancelFrames >= PENDING_CANCEL_FRAMES)
            : this.pendingPublications.length - this.queuedControlFrames >=
              PENDING_PUBLICATION_FRAMES;
        if (refused) {
            this.releasePublication(reservedBytes);
            throw ringFullError(undefined);
        }
        // The queue position is taken before the fill runs, so a control the fill enqueues
        // waits behind this frame as the wire contract's admission order requires.
        let snapshot: Uint8Array;
        try {
            snapshot = new Uint8Array(body.byteLength);
        } catch (error) {
            this.releasePublication(reservedBytes);
            throw error;
        }
        const pending: PendingPublication = {
            header,
            body: {
                byteLength: body.byteLength,
                bytes: snapshot,
                fill: (cursor) => cursor.write(snapshot),
            },
            hooks,
            deadline,
            reservedBytes,
            control,
            state: "queued",
        };
        this.pendingPublications.push(pending);
        if (control) this.queuedControlFrames += 1;
        if (cancel) this.queuedCancelFrames += 1;
        // The fill runs now, as it would have on a direct publication, so bytes the caller
        // edits after `produce` returns do not reach the ring.
        try {
            const cursor = new SnapshotCursor(snapshot);
            body.fill(cursor);
            if (cursor.written !== body.byteLength) throw new RangeError("producer underfill");
        } catch (error) {
            this.dropPending(pending);
            throw error;
        }
        // A fill that closed the channel met the close sweep, which dropped this entry.
        if (pending.state !== "queued") {
            throw new HostCallError("not_sent", "shared-memory channel closed");
        }
        // Only the queue head arms for capacity; re-arming behind it can consume its host wake.
        if (this.pendingPublications[0] === pending) this.pumpPending();
        return {
            cancel: () => {
                if (pending.state === "queued") {
                    this.dropPending(pending);
                    return true;
                }
                return pending.state === "dropped";
            },
        };
    }

    private dropPending(pending: PendingPublication): void {
        if (pending.state !== "queued") return;
        pending.state = "dropped";
        const wasHead = this.pendingPublications[0] === pending;
        this.removePending(pending);
        this.releasePublication(pending.reservedBytes);
        // Removing the head rings no doorbell, so the successor is retried from the loop.
        if (wasHead && !this.closed && this.pendingPublications.length > 0) this.schedulePump();
    }

    private removePending(pending: PendingPublication): void {
        const index = this.pendingPublications.indexOf(pending);
        if (index < 0) return;
        this.pendingPublications.splice(index, 1);
        if (pending.control) this.queuedControlFrames -= 1;
        if (pending.control && pending.header.ty === FrameType.Cancel) this.queuedCancelFrames -= 1;
        if (this.pendingPublications.length === 0) {
            for (const settle of [...this.flushWaiters]) settle();
        }
    }

    /** A host return that lands before the park is recorded rings no doorbell, so an armed park is rechecked once. */
    private pumpPending(): void {
        if (this.closed || !this.readinessStarted) return;
        for (let round = 0; round <= PUMP_REARM_ROUNDS; round += 1) {
            if (!this.publishQueuedHeads()) return;
            if (!this.armForCapacity()) continue;
            this.publishQueuedHeads();
            return;
        }
        this.schedulePump();
    }

    /**
     * `true` when a head was refused for capacity and frames remain; `false` when the queue
     * is empty or the channel closed. An expired head is dropped unpublished; any other
     * refusal retires the channel, because admission order forbids publishing past the head.
     */
    private publishQueuedHeads(): boolean {
        while (this.pendingPublications.length > 0) {
            if (this.closed) return false;
            const head = this.pendingPublications[0] as PendingPublication;
            if (head.deadline?.isExpired()) {
                this.dropPending(head);
                continue;
            }
            head.state = "publishing";
            try {
                this.publishFrame(head.header, head.body, head.hooks, head.deadline);
            } catch (error) {
                head.state = "queued";
                if (error instanceof HostCallError && error.code === "ring_full") {
                    return true;
                }
                if (error instanceof HostCallError && error.code === "deadline_expired") {
                    this.dropPending(head);
                    continue;
                }
                this.dropPending(head);
                this.failClose("protocol_violation", error);
                return false;
            }
            head.state = "published";
            this.removePending(head);
            this.releasePublication(head.reservedBytes);
        }
        return false;
    }

    /** `true` when the capacity wait is armed; `false` when the head's reservation may now succeed. */
    private armForCapacity(): boolean {
        if (this.closed || !this.readinessStarted) return true;
        const head = this.pendingPublications[0];
        if (!head) return true;
        try {
            return this.attached().armCapacity(
                encodeHeader({ ...head.header, len: head.body.byteLength }),
                head.body.byteLength,
            );
        } catch (error) {
            this.failClose("protocol_violation", error);
            return true;
        }
    }

    private schedulePump(): void {
        if (this.pumpScheduled) return;
        this.pumpScheduled = true;
        setImmediate(() => {
            this.pumpScheduled = false;
            this.pumpPending();
        });
    }

    reserve(
        header: ProducerFrameHeader,
        capacity: number,
        hooks?: FrameSendHooks,
    ): BoundedFrameProducer {
        if (this.closed) throw new HostCallError("not_sent", "shared-memory channel closed");
        this.assertBodyBounds(capacity);
        // Reservations retain their capacity charge until publication or abort.
        // The capacity probe does not block the event loop; a full ring returns
        // retryable backpressure, and a direct serializer never runs into a block
        // that was not reserved. Queued frames publish ahead of a new reservation.
        const reservedBytes = HEADER_LEN + capacity;
        this.admitPublication(reservedBytes);
        let reservation: NativeProducerReservation;
        try {
            if (this.pendingPublications.length > 0) throw ringFullError(undefined);
            reservation = this.attached().reserve(capacity);
        } catch (error) {
            this.releasePublication(reservedBytes);
            if (isRingFullError(error)) throw ringFullError(error);
            throw error;
        }
        let held = true;
        let charged = true;
        let abortError: unknown;
        let producer: BoundedFrameProducer | undefined;
        const releaseCharge = (): void => {
            if (!charged) return;
            charged = false;
            if (producer) this.producers.delete(producer);
            this.releasePublication(reservedBytes);
        };
        producer = new BoundedFrameProducer(
            reservation.segments,
            capacity,
            (_segments, exactLength) => ({
                publish: () => {
                    if (!held) throw new HostCallError("not_sent", "reservation released");
                    let published = false;
                    reservation.commit(
                        encodeHeader({ ...header, len: exactLength }),
                        exactLength,
                        () => {
                            published = true;
                            this.publishedFrames += 1;
                            try {
                                hooks?.onPublish?.();
                            } catch {
                                // Send hooks cannot change publication.
                            }
                        },
                    );
                    held = false;
                    releaseCharge();
                    try {
                        hooks?.onComplete?.();
                    } catch {
                        // Send hooks cannot change completion.
                    }
                    return { cancel: () => !published };
                },
            }),
            (outcome) => {
                releaseCharge();
                if (outcome !== "quarantined") return;
                // The wrapper keeps an unconsumed token active, but this
                // producer is already inactive, so nothing can retry the
                // abort and the slot would stay reserved until close.
                const error =
                    abortError ??
                    new Error("producer alias revocation failed; storage quarantined");
                try {
                    this.retire(error);
                } catch {
                    // Reported through `onClosed("quarantined")`.
                }
                throw error;
            },
            () => {
                // The native abort detaches every producer view, so it is the alias revocation.
                if (!held) return "released";
                held = false;
                try {
                    reservation.abort();
                } catch (error) {
                    abortError = error;
                    throw error;
                }
                return "released";
            },
        );
        this.producers.add(producer);
        return producer;
    }

    send(frame: OutboundFrame, hooks?: FrameSendHooks): FrameSendTicket {
        if (frame.header.len !== frame.body.byteLength) {
            throw new HostCallError(
                "not_sent",
                "frame header length disagrees with its body; nothing published",
            );
        }
        return this.produce(
            frame.header,
            {
                byteLength: frame.body.byteLength,
                fill: (cursor) => {
                    this.copies.record();
                    cursor.write(frame.body);
                },
            },
            hooks,
        );
    }

    /** Whether a bare header has a place among the waiting control frames now, and room in the memory that waiting frames hold. */
    takesControl(): boolean {
        return (
            !this.closed &&
            this.queuedControlFrames < PENDING_CONTROL_FRAMES &&
            !this.options.budget.wouldExceed(HEADER_LEN)
        );
    }

    sendControl(header: EnvelopeHeader, hooks?: FrameSendHooks): void {
        if (this.closed) return;
        // A refused `Cancel` is reported to the caller without closing the channel; any other
        // control refused for capacity or budget exhausts the control reserve.
        try {
            this.produce(header, { byteLength: 0, fill: () => {} }, hooks);
        } catch (error) {
            if (
                error instanceof HostCallError &&
                (error.code === "ring_full" || error.code === "memory_cap") &&
                header.ty !== FrameType.Cancel
            ) {
                this.failClose("control_exhausted", error);
                return;
            }
            throw error;
        }
    }

    /**
     * Resolves once every queued frame has published or been dropped, or at `deadline`. A
     * close drops the queue, so a caller retiring the channel waits here first for a
     * `Goodbye` parked behind data.
     */
    flush(deadline: Deadline): Promise<void> {
        if (this.pendingPublications.length === 0) return Promise.resolve();
        return new Promise((resolve) => {
            const settle = (): void => {
                this.flushWaiters.delete(settle);
                cancel();
                resolve();
            };
            const cancel = armExpiryTimer(deadline, settle);
            this.flushWaiters.add(settle);
        });
    }

    close(): void {
        this.retire(undefined);
    }

    /** `quarantine` or a sweep failure skips the native close after reporting the error. */
    private retire(quarantine: unknown): void {
        if (this.closed) return;
        this.closed = true;
        this.releaseAll(quarantine);
    }

    private releaseAll(quarantine: unknown): void {
        let quarantineError = quarantine;
        // Queued frames never reached the ring; their charges return with the channel.
        for (const pending of [...this.pendingPublications]) this.dropPending(pending);
        // Each abort runs the reservation's release, which returns its budget
        // charge even when the native abort throws.
        for (const producer of [...this.producers]) {
            try {
                producer.abort();
            } catch (error) {
                quarantineError ??= error;
            }
        }
        for (const lease of [...this.receiveLeases]) {
            try {
                lease.release();
            } catch (error) {
                quarantineError ??= error;
            }
        }
        if (quarantineError !== undefined) {
            // Alias state is uncertain: unmapping under a live view would
            // trade a bounded leak for a use-after-free, so the native close
            // is withheld and the quarantine is reported.
            this.options.handlers.onClosed("quarantined", quarantineError);
            throw quarantineError;
        }
        if (!this.native) return;
        try {
            this.native.close();
        } catch (error) {
            this.options.handlers.onClosed("quarantined", error);
            throw error;
        }
    }

    isClosed(): boolean {
        return this.closed;
    }

    hasRoom(): boolean {
        if (this.closed || !this.readinessStarted) return true;
        const smallest = {
            ty: FrameType.Request,
            flags: 0,
            channel: 0,
            epoch: 0,
            corr: 1n,
            len: 0,
        };
        try {
            if (this.attached().armCapacity(encodeHeader(smallest), 0)) return false;
        } catch (error) {
            this.failClose("protocol_violation", error);
            return true;
        }
        // The question has taken the place of the queue head's own wait for room. The drain looks for a peer that has hung up
        // ahead of the queue.
        this.drainReady();
        return true;
    }

    stats(): FrameChannelStats {
        return {
            readerHeldBytes: 0,
            queueHeldBytes: this.heldBytes,
            queuedDataFrames: this.pendingPublications.length - this.queuedControlFrames,
            queuedControlFrames: this.queuedControlFrames,
            readPaused: false,
            activeTimers: 0,
            activeReceiveLeases: this.receiveLeases.size,
            quarantinedBytes: this.quarantinedBytes,
            ownedAdapterCopies: this.copies.copies,
            publishedFrames: this.publishedFrames,
        };
    }

    private attached(): NativeChannel {
        if (!this.native) {
            throw new HostCallError("not_sent", "shared-memory channel is not started");
        }
        return this.native;
    }

    /**
     * The configured frame limit and integer validity are enforced before
     * any budget charge or native call: a non-safe length (`NaN`, negative,
     * fractional) would poison `ByteBudget.used`, and the shared-memory
     * path must reject the same over-limit bodies TCP rejects. An over-limit
     * body is a `not_sent` refusal, the outcome the Rust client reports, with
     * the wire's `frame_body_too_large` code.
     */
    private assertBodyBounds(byteLength: number): void {
        if (!Number.isSafeInteger(byteLength) || byteLength < 0) {
            throw new RangeError("producer capacity is outside frame bounds");
        }
        if (byteLength > this.options.maxBodyLen) {
            throw new HostCallError(
                "not_sent",
                `frame body length ${byteLength} exceeds max ${this.options.maxBodyLen}`,
                "frame_body_too_large",
            );
        }
    }

    private publishFrame(
        header: ProducerFrameHeader,
        body: DirectFrameBody,
        hooks?: FrameSendHooks,
        deadline?: Deadline,
    ): FrameSendTicket {
        if (this.closed) throw new HostCallError("not_sent", "shared-memory channel closed");
        if (deadline?.isExpired()) throw deadlineExpiredError();
        let published = false;
        // `fill` runs caller code, so the deadline is re-checked after it, and again as the last thing ahead of the
        // commit, behind the addon's own work on the frame; a throw at either point aborts the reservation before
        // publication.
        // `expiredBeforePublish` preserves deadline classification when the addon rewraps the callback error.
        let expiredBeforePublish = false;
        const checkDeadline = (): void => {
            if (deadline?.isExpired()) {
                expiredBeforePublish = true;
                throw deadlineExpiredError();
            }
        };
        try {
            this.attached().produce(
                encodeHeader({ ...header, len: body.byteLength }),
                body.byteLength,
                (cursor: ProducerCursor) => {
                    body.fill(cursor);
                    checkDeadline();
                },
                () => {
                    checkDeadline();
                    published = true;
                    this.publishedFrames += 1;
                    try {
                        hooks?.onPublish?.();
                    } catch {
                        // Send hooks cannot change publication.
                    }
                },
                body.bytes,
            );
        } catch (error) {
            if (expiredBeforePublish) {
                throw error instanceof HostCallError ? error : deadlineExpiredError(error);
            }
            if (isRingFullError(error)) throw ringFullError(error);
            throw error;
        }
        try {
            hooks?.onComplete?.();
        } catch {
            // Send hooks cannot change completion.
        }
        return { cancel: () => !published };
    }

    /** A liveness reply is a bare header; queued data that fills the cap must not refuse it. */
    private admitPublication(bytes: number, liveness = false): void {
        if (!liveness && this.options.budget.wouldExceed(bytes)) {
            throw new HostCallError(
                "not_sent",
                "aggregate connection memory cap would be exceeded",
                "memory_cap",
            );
        }
        this.options.budget.charge(bytes);
        this.heldBytes += bytes;
    }

    private releasePublication(bytes: number): void {
        this.heldBytes -= bytes;
        this.options.budget.release(bytes);
    }

    private drainReady(): void {
        if (this.closed) return;
        // A wake may be capacity readiness for the outbound side, inbound data, or both; the
        // outbound queue is served first so a host return is not left waiting behind a drain.
        // Once the peer has hung up, queued frames stay queued: publishing them would turn a
        // provable `not_sent` into `outcome_unknown`, and the drain below still delivers an
        // inbound Goodbye before the channel retires. An empty queue has nothing to publish, so
        // the hang-up probe runs only when frames wait.
        if (this.pendingPublications.length > 0) {
            let peerClosed: boolean;
            try {
                peerClosed = this.attached().peerClosed();
            } catch (error) {
                this.failClose("protocol_violation", error);
                return;
            }
            if (!peerClosed) this.pumpPending();
            if (this.closed) return;
        }
        try {
            for (let frames = 0; frames < DRAIN_BATCH_FRAMES; frames += 1) {
                // `onFrame` can close the channel; return before polling its closed native handle.
                if (this.closed) return;
                if (
                    !this.attached().drainOne((nativeLease: NativeReceiveLease) => {
                        const header = decodeHeader(nativeLease.header);
                        const violation = headerViolation(header);
                        const structuralError =
                            header.len !== nativeLease.byteLength
                                ? "ring frame length mismatch"
                                : header.len > this.options.maxBodyLen
                                  ? "ring frame exceeds configured body limit"
                                  : null;
                        if (structuralError !== null || violation !== null) {
                            nativeLease.release();
                            throw new InboundFrameError(
                                violation?.reason ?? "protocol_violation",
                                structuralError ?? violation?.detail ?? "invalid ring frame",
                            );
                        }
                        const segments = Array.from(
                            { length: nativeLease.segmentCount },
                            (_, index) => nativeLease.segment(index),
                        );
                        let lease: ReceiveLease;
                        lease = new ReceiveLease(
                            segments,
                            (outcome) => {
                                this.receiveLeases.delete(lease);
                                if (outcome === "quarantined") this.quarantinedBytes += header.len;
                                this.options.handlers.onLeaseReleased?.();
                                // A retained lease can quarantine after `onFrame` returned, where
                                // no drain catch retires the channel.
                                if (outcome === "quarantined" && !this.closed) {
                                    try {
                                        this.retire(
                                            new Error(
                                                "receive lease alias detachment failed; storage quarantined",
                                            ),
                                        );
                                    } catch {
                                        // `release()` throws the quarantine to its own caller.
                                    }
                                }
                            },
                            this.copies,
                            () => {
                                nativeLease.release();
                                return "released";
                            },
                        );
                        this.receiveLeases.add(lease);
                        try {
                            this.options.handlers.onFrame({ header, body: lease });
                        } catch (error) {
                            lease.release();
                            throw error;
                        }
                    })
                ) {
                    this.consecutiveMicrotaskDrains = 0;
                    // Readiness includes setup-socket closure. Check only after an empty drain so graceful Goodbye reaches dispatcher first.
                    if (this.attached().peerClosed()) this.failClose("eof", undefined);
                    return;
                }
            }
            this.scheduleDrain();
        } catch (error) {
            this.failClose(
                error instanceof InboundFrameError ? error.reason : "protocol_violation",
                error,
            );
        }
    }

    private scheduleDrain(): void {
        if (this.drainScheduled) return;
        this.drainScheduled = true;
        const resume = (): void => {
            this.drainScheduled = false;
            if (!this.closed) this.drainReady();
        };
        if (this.consecutiveMicrotaskDrains < DRAIN_MICROTASK_BUDGET) {
            this.consecutiveMicrotaskDrains += 1;
            queueMicrotask(resume);
        } else {
            this.consecutiveMicrotaskDrains = 0;
            setImmediate(resume);
        }
    }

    /** `closed` is set before `onClosed` so a publish from the callback is refused. */
    private failClose(reason: FrameChannelCloseReason, error: unknown): void {
        if (this.closed) return;
        this.closed = true;
        try {
            this.options.handlers.onClosed(reason, error);
        } catch {
            // Readiness callbacks have no caller to observe the throw.
        }
        try {
            this.releaseAll(undefined);
        } catch {
            // Quarantine is already surfaced through `onClosed("quarantined")`.
        }
    }
}
