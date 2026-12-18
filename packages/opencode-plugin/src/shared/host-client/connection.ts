/**
 *
 * One `ConnectionGeneration` owns correlation allocation, pending entries,
 * terminal settlement, stream collection, route notifications, aggregate
 * memory policy, and one idempotent retirement path. Transport mechanics —
 * setup-socket auth, descriptor transfer, ring framing, and the
 * single bounded FIFO writer — live below the complete-frame channel
 * boundary in `ShmFrameChannel`; the generation owns no setup socket. It
 * owns no route cache and no reconnect policy; the facade layer above
 * reacts to retirement but is never imported here.
 *
 * Send-outcome boundary: a queued request is classified `not_sent` until
 * the channel begins publishing its bytes. After publication starts,
 * only a matching terminal frame is authoritative; losing the terminal
 * (retirement, timeout, abort, EOF, error, close) classifies the request
 * `outcome_unknown`. Local write completion proves local handling only,
 * never peer receipt.
 */

import { armExpiryTimer, type Deadline } from "./deadline";
import { HostCallError, SocketClosedError, SocketTimeoutError } from "./errors";
import { parseExactJson } from "./exact-json";
import {
    ByteBudget,
    bytesFrameBody,
    CopyCounter,
    type DirectFrameBody,
    type FrameChannelCloseReason,
    type FrameChannelHandlers,
    type FrameMeta,
    type FrameSendHooks,
    type FrameSendTicket,
    ReceiveLease,
    type SetupFrameChannel,
} from "./frame-channel";
import {
    buildFlags,
    type EnvelopeHeader,
    FrameType,
    flagsBinary,
    MAX_CORRELATION,
    MAX_FRAME_BODY_LEN,
} from "./protocol";
import { ShmFrameChannel } from "./shm-frame-channel";
import { AdmissionClass, Priority } from "./types";

const DEFAULT_CLEANUP_TICKET_MS = 5_000;
const MAX_CLOSING_ROUTES = 1_024;
/**
 * How long setup lets a retired channel's `start()` settle before the
 * retirement cause wins the race: long enough for a rejection triggered by
 * the same event-loop turn as the retirement, short enough that a channel
 * promise that never settles cannot meaningfully extend teardown.
 */
const RETIREMENT_SETTLE_GRACE_MS = 50;
/**
 * The aggregate cap admits fixed header and control overhead above one maximum body.
 * The aggregate cap accepts one 64 MiB frame plus headers.
 * The aggregate cap reserves space for control frames and small control-plane bodies.
 */
const DEFAULT_MEMORY_OVERHEAD_BYTES = 1_048_576;
/**
 * A stream-mode request retains at most 100,000 items because the byte budget excludes decoded-item overhead.
 * The pending byte budget does not count decoded object, text, or parsed-value overhead.
 */
const DEFAULT_MAX_STREAM_ITEMS = 100_000;
const DEFAULT_MAX_PENDING_REQUESTS = 1_024;
/**
 * Binary unary responses handed to callers as live leases hold transport blocks until the
 * caller releases them, so they have their own per-connection ceilings beside the aggregate
 * byte budget: one maximum body plus the overhead allowance in bytes, and this many leases.
 */
const DEFAULT_MAX_RETAINED_BINARY_RESPONSES = 64;
const EMPTY_JSON_BODY: JsonReceiveBody = Object.freeze({
    kind: "json",
    byteLength: 0,
    text: "",
    value: undefined,
    valid: false,
});

export type RetirementReason =
    | "setup_failed"
    | "setup_deadline"
    | "eof"
    | "protocol_violation"
    | "role_violation"
    | "connection_goodbye"
    | "cleanup_deadline"
    | "quarantined"
    | "control_exhausted"
    | "ambiguous_route_open"
    | "write_failed"
    | "correlations_exhausted"
    | "owner_close";

export interface RetirementInfo {
    readonly reason: RetirementReason;
    readonly error?: unknown;
}

/** PendingMode defines how pending entries treat host StreamData and StreamEnd frames. */
export type PendingMode = "unary" | "stream";

/**
 * Diagnostics metadata includes only header identity and byte counts.
 * Diagnostics metadata excludes body bytes, key material, and mutable engine state.
 * The hook is read-only; swallowed exceptions cannot affect protocol work.
 * protocol work.
 */
export interface ConnectionDiagnosticEvent {
    readonly type: "enqueue" | "write_start" | "write_complete" | "header" | "dispatch";
    readonly frameType: number;
    readonly channel: number;
    readonly epoch: number;
    readonly corr: bigint;
    readonly len: number;
}

export interface JsonReceiveBody {
    readonly kind: "json";
    readonly byteLength: number;
    readonly text: string | null;
    readonly value: unknown;
    readonly valid: boolean;
}

export type RequestReceiveBody = JsonReceiveBody | ReceiveLease;

/** `terminal` stores one observed matching terminal; `stream` stores stream-mode `StreamData` bodies. */
export interface RequestTerminal {
    kind: "response" | "error" | "stream_end";
    body: RequestReceiveBody;
    flags: number;
    stream: RequestReceiveBody[];
    /**
     * `sawStream` is true when a `StreamData` frame arrives before this terminal.
     * Unary mode drains stream bodies privately and leaves `stream` empty.
     * Callers use `sawStream` to detect response data before a terminal in unary mode.
     * Callers read `sawStream` to prove no response data preceded a terminal.
     */
    sawStream: boolean;
}

export interface RequestParams {
    channel: number;
    epoch: number;
    body: Uint8Array | DirectFrameBody;
    /** deadline is an absolute operation deadline covering queueing, writing, and terminal wait. */
    deadline: Deadline;
    mode?: PendingMode;
    /**
     * `maxStreamItems` limits retained stream items independently of the byte budget.
     * The pending byte budget counts wire bytes only; tiny items can otherwise retain unbounded decode overhead.
     * `maxStreamItems` must be a non-negative safe integer; `0` retains no items and refuses the first item.
     * first item.
     */
    maxStreamItems?: number;
    responseMode?: ResponseMode;
    binary?: boolean;
    priority?: Priority;
    admissionClass?: AdmissionClass;
}

/**
 * How a request's JSON or binary bodies are materialized. `json` decodes with `JSON.parse`;
 * `exact_json` decodes with `parseExactJson`, so integer lexemes past the safe range arrive as
 * `bigint` or refuse the body; `binary` keeps the body in its lease.
 */
export type ResponseMode = "json" | "exact_json" | "binary";

/** Caller results and cleanup tickets settle independently. */
export interface AbortHandle {
    /**
     * `cleanup` resolves on the original terminal, generation retirement, or cleanup-deadline expiry.
     * Cleanup-deadline expiry forces generation retirement.
     * Pre-write aborts resolve `cleanup` immediately.
     */
    cleanup: Promise<void>;
}

export interface PendingRequest {
    correlation: bigint;
    result: Promise<RequestTerminal>;
    abort(): AbortHandle;
}

interface AuthCredentials {
    key: Uint8Array;
    daemonId: Uint8Array;
    daemonVer: string;
}

export interface ConnectionGenerationOptions {
    setupSocket?: string;
    /**
     * `credentials.daemonVer` is the connection file's `daemon_ver` value.
     * The handshake requires the peer to report `credentials.daemonVer`.
     */
    credentials: AuthCredentials;
    /** `frameDeadlineMs` measures the frame deadline from the first header byte (wire doc 6.3). */
    frameDeadlineMs?: number;
    /** `maxBodyLen` defaults to exactly 64 MiB and permits scaled tests to lower the cap. */
    maxBodyLen?: number;
    /** `memoryCapBytes` caps reader, decoded, queued, and pending bytes in aggregate. */
    memoryCapBytes?: number;
    /**
     * Ceilings for binary unary responses the caller holds as live leases. Each such lease
     * pins one transport block until `release`, so they are charged to these separate
     * quotas from delivery until release rather than to `memoryCapBytes`. A response past
     * either ceiling is released unread and the request fails with
     * `retained_response_limit`. Defaults: `maxBodyLen` plus 1 MiB, and 64 leases.
     */
    maxRetainedBinaryBytes?: number;
    maxRetainedBinaryResponses?: number;
    /** Bounded cleanup-ticket deadline for post-write aborts. */
    cleanupTicketMs?: number;
    /** `firstCorrelation` defaults to 1n and lets tests reach correlation exhaustion. */
    firstCorrelation?: bigint;
    /**
     * `maxPendingRequests` caps unsettled correlations; admission past it is
     * refused with `not_sent` / `pending_capacity`. Defaults to 1,024.
     */
    maxPendingRequests?: number;
    /** @internal Test-only complete-frame channel seam. */
    channelFactory?: (args: {
        budget: ByteBudget;
        maxBodyLen: number;
        handlers: FrameChannelHandlers;
    }) => SetupFrameChannel;
    /** @internal Identity inherited by a test-only pre-attached channel. */
    inheritedIdentity?: { daemonVer: string; daemonId: Uint8Array | null };
    onRetired?: (info: RetirementInfo) => void;
    /** `onRouteGoodbye` routes Goodbye events because the generation owns no route cache. */
    onRouteGoodbye?: (channel: number, epoch: number) => void;
    /**
     * onPendingZero signals an owner that outstanding work has drained.
     * Retirement does not invoke onPendingZero.
     */
    onPendingZero?: () => void;
    /**
     * `onLeaseReleased` fires only after every `ReceiveLease` minted by this generation's channel is released.
     * A caller-held unary binary lease keeps the generation draining until the lease is released.
     * Stream items are owned copies and hold no channel storage.
     * A caller-held `ReceiveLease` keeps generation storage aliased after the pending set empties.
     * An owner deferring retirement on `activeReceiveLeases` re-checks after the pending set empties.
     */
    onLeaseReleased?: () => void;
    /** `onDiagnostic` receives bounded, read-only diagnostics; see `ConnectionDiagnosticEvent`. */
    onDiagnostic?: (event: ConnectionDiagnosticEvent) => void;
}

export interface ConnectionStats {
    memoryUsed: number;
    memoryPeak: number;
    memoryCap: number;
    readerHeldBytes: number;
    queueHeldBytes: number;
    pendingHeldBytes: number;
    queuedDataFrames: number;
    queuedControlFrames: number;
    pendingRequests: number;
    /** `activeReceiveLeases` counts `ReceiveLease` instances minted by the channel that remain unreleased. */
    activeReceiveLeases: number;
    /** Binary unary leases the caller still holds, and the bytes they pin. */
    retainedBinaryResponses: number;
    retainedBinaryBytes: number;
    droppedFrames: number;
    activeTimers: number;
    readPaused: boolean;
    retired: boolean;
}

interface CleanupTicket {
    promise: Promise<void>;
    resolve: () => void;
    settled: boolean;
    timer: ReturnType<typeof setTimeout> | null;
}

interface RouteClose {
    sent: Promise<void>;
    settled: Promise<boolean>;
}

interface PendingEntry {
    key: string;
    channel: number;
    epoch: number;
    corr: bigint;
    mode: PendingMode;
    maxStreamItems: number;
    responseMode: ResponseMode;
    deadline: Deadline;
    cancelCloseTimer: (() => void) | null;
    writeInvoked: boolean;
    callerSettled: boolean;
    sawStream: boolean;
    streamItems: RequestReceiveBody[];
    heldBytes: number;
    resolve: (terminal: RequestTerminal) => void;
    reject: (error: unknown) => void;
    /** The cancellation function cancels the deadline timer chain and remains valid across re-arms. */
    cancelDeadlineTimer: (() => void) | null;
    sendTicket: FrameSendTicket | null;
    ticket: CleanupTicket | null;
}

function pendingKey(channel: number, epoch: number, corr: bigint): string {
    return `${channel}:${epoch}:${corr}`;
}

/** Returns an error when `header.flags` and `entry.responseMode` disagree; otherwise returns `null`. No body bytes are read. */
function bodyModeMismatch(
    entry: PendingEntry,
    header: EnvelopeHeader,
): { code: string; message: string } | null {
    if (flagsBinary(header.flags)) {
        return entry.responseMode === "binary"
            ? null
            : {
                  code: "unexpected_binary_response",
                  message: "request received an unexpected binary body",
              };
    }
    return entry.responseMode === "binary"
        ? { code: "expected_binary_response", message: "binary request received a JSON body" }
        : null;
}

/** The canonical `ErrorBody` is a JSON object whose `code` is a string; other members are optional. */
function isCanonicalErrorBody(body: JsonReceiveBody): boolean {
    return (
        body.valid &&
        typeof body.value === "object" &&
        body.value !== null &&
        !Array.isArray(body.value) &&
        typeof (body.value as { code?: unknown }).code === "string"
    );
}

const OWNED_STREAM_COPIES = new CopyCounter();

/**
 * The sole pending-entry, correlation, and terminal owner for one
 * connection generation; its `ShmFrameChannel` owns the transport.
 * Construct, then `start()` exactly once; every setup failure routes
 * through the same idempotent retirement.
 */
export class ConnectionGeneration {
    readonly retired: Promise<RetirementInfo>;
    /** `daemonVer` stores the server-reported version after a successful handshake. */
    daemonVer: string | null = null;
    /** `authenticatedDaemonId` stores the handshake daemon ID when the channel supplies one. */
    authenticatedDaemonId: Uint8Array | null = null;

    private readonly channel: SetupFrameChannel;
    private readonly identity: { daemonVer: string; daemonId: Uint8Array | null };
    /**
     * `authChannel` is `channel` when this generation dials and authenticates itself.
     * `authChannel` is the only source of a proven identity when this generation authenticates itself.
     * `authChannel` is null for a `channelFactory` channel, which runs no handshake.
     */
    private readonly budget: ByteBudget;
    private readonly cleanupTicketMs: number;
    private readonly maxPendingRequests: number;
    private readonly onRetired?: (info: RetirementInfo) => void;
    private readonly onRouteGoodbyeHook?: (channel: number, epoch: number) => void;
    private readonly onPendingZeroHook?: () => void;
    private readonly onLeaseReleasedHook?: () => void;
    private readonly onDiagnostic?: (event: ConnectionDiagnosticEvent) => void;

    private retiredInfo: RetirementInfo | null = null;
    private resolveRetired!: (info: RetirementInfo) => void;
    private startState: "idle" | "started" = "idle";
    private phase: "setup" | "frames" = "setup";
    private readonly timers = new Set<ReturnType<typeof setTimeout>>();

    // `nextCorr` allocates only consumer correlations; host Ping correlations are never stored.
    private nextCorr: bigint;
    private corrExhausted = false;
    /**
     * `producing` blocks nested requests while a `DirectFrameBody.fill` runs, whether the
     * channel publishes it now or later from its queue.
     */
    private producing = false;
    private hostPingWatermark = 0n;

    private readonly pending = new Map<string, PendingEntry>();
    private readonly closingRoutes = new Map<
        string,
        RouteClose & { resolve(ack: boolean): void; fail(): void }
    >();
    private droppedFrameCount = 0;

    // `pendingHeld` tracks the pending-retention share of the aggregate budget.
    private pendingHeld = 0;
    private readonly retainedBinary: ByteBudget;
    private readonly maxRetainedBinaryResponses: number;
    private retainedBinaryResponses = 0;

    constructor(options: ConnectionGenerationOptions) {
        // Cloned so later mutation of `credentials.daemonId` cannot change the identity.
        const daemonId = options.credentials.daemonId.slice();
        this.identity = options.inheritedIdentity
            ? {
                  daemonVer: options.inheritedIdentity.daemonVer,
                  daemonId: options.inheritedIdentity.daemonId?.slice() ?? null,
              }
            : { daemonVer: options.credentials.daemonVer, daemonId };
        const maxBodyLen = options.maxBodyLen ?? MAX_FRAME_BODY_LEN;
        const memoryCapBytes = options.memoryCapBytes ?? maxBodyLen + DEFAULT_MEMORY_OVERHEAD_BYTES;
        // `ByteBudget.wouldExceed` is a plain comparison, so a non-finite cap would never refuse.
        if (!Number.isSafeInteger(maxBodyLen) || maxBodyLen < 0) {
            throw new RangeError(
                `maxBodyLen must be a non-negative safe integer, got ${maxBodyLen}`,
            );
        }
        if (!Number.isSafeInteger(memoryCapBytes) || memoryCapBytes < 0) {
            throw new RangeError(
                `memoryCapBytes must be a non-negative safe integer, got ${memoryCapBytes}`,
            );
        }
        this.budget = new ByteBudget(memoryCapBytes);
        const maxRetainedBinaryBytes =
            options.maxRetainedBinaryBytes ?? maxBodyLen + DEFAULT_MEMORY_OVERHEAD_BYTES;
        if (!Number.isSafeInteger(maxRetainedBinaryBytes) || maxRetainedBinaryBytes < 0) {
            throw new RangeError(
                `maxRetainedBinaryBytes must be a non-negative safe integer, got ${maxRetainedBinaryBytes}`,
            );
        }
        this.retainedBinary = new ByteBudget(maxRetainedBinaryBytes);
        this.maxRetainedBinaryResponses =
            options.maxRetainedBinaryResponses ?? DEFAULT_MAX_RETAINED_BINARY_RESPONSES;
        if (
            !Number.isSafeInteger(this.maxRetainedBinaryResponses) ||
            this.maxRetainedBinaryResponses < 0
        ) {
            throw new RangeError(
                `maxRetainedBinaryResponses must be a non-negative safe integer, got ${this.maxRetainedBinaryResponses}`,
            );
        }
        this.cleanupTicketMs = options.cleanupTicketMs ?? DEFAULT_CLEANUP_TICKET_MS;
        this.maxPendingRequests = options.maxPendingRequests ?? DEFAULT_MAX_PENDING_REQUESTS;
        if (!Number.isSafeInteger(this.maxPendingRequests) || this.maxPendingRequests < 1) {
            throw new RangeError(
                `maxPendingRequests must be a positive safe integer, got ${this.maxPendingRequests}`,
            );
        }
        this.onRetired = options.onRetired;
        this.onRouteGoodbyeHook = options.onRouteGoodbye;
        this.onPendingZeroHook = options.onPendingZero;
        this.onLeaseReleasedHook = options.onLeaseReleased;
        this.onDiagnostic = options.onDiagnostic;
        this.nextCorr = options.firstCorrelation ?? 1n;
        if (this.nextCorr < 1n || this.nextCorr > MAX_CORRELATION) {
            throw new RangeError(`firstCorrelation must be a nonzero u64, got ${this.nextCorr}`);
        }
        this.retired = new Promise((resolve) => {
            this.resolveRetired = resolve;
        });
        const handlers: FrameChannelHandlers = {
            onFrame: (frame) => this.dispatch(frame.header, frame.body),
            onClosed: (reason: FrameChannelCloseReason, error) => this.retire(reason, error),
            onDiagnostic: (type, meta) => this.emitDiagnostic(type, meta),
            onLeaseReleased: () => {
                try {
                    this.onLeaseReleasedHook?.();
                } catch {
                    // Observer exceptions must not affect lease accounting.
                }
            },
        };
        if (options.channelFactory) {
            this.channel = options.channelFactory({ budget: this.budget, maxBodyLen, handlers });
        } else {
            if (!options.setupSocket) throw new Error("shared-memory setup socket is required");
            this.channel = new ShmFrameChannel({
                setup: {
                    setupSocket: options.setupSocket,
                    key: options.credentials.key,
                    daemonId,
                    daemonVer: options.credentials.daemonVer,
                    timeoutMs: options.frameDeadlineMs ?? 2_000,
                },
                budget: this.budget,
                maxBodyLen,
                handlers,
            });
        }
    }

    /**
     * Dial and authentication run single-flight under `deadline`.
     * Dial errors, authentication failures, and deadline expiry retire the generation exactly once and reject setup.
     * A failed setup leaves no socket or timer alive.
     */
    async start(deadline: Deadline): Promise<void> {
        if (this.startState !== "idle") {
            throw new Error("ConnectionGeneration.start() is single-flight per generation");
        }
        this.startState = "started";
        try {
            await this.setup(deadline);
        } catch (error) {
            if (!this.retiredInfo) {
                this.retire("setup_failed", error);
            }
            throw error;
        }
    }

    isRetired(): boolean {
        return this.retiredInfo !== null;
    }

    stats(): ConnectionStats {
        const channel = this.channel.stats();
        return {
            memoryUsed: this.budget.used,
            memoryPeak: this.budget.peak,
            memoryCap: this.budget.cap,
            readerHeldBytes: channel.readerHeldBytes,
            queueHeldBytes: channel.queueHeldBytes,
            pendingHeldBytes: this.pendingHeld,
            queuedDataFrames: channel.queuedDataFrames,
            queuedControlFrames: channel.queuedControlFrames,
            pendingRequests: this.pending.size,
            activeReceiveLeases: channel.activeReceiveLeases,
            retainedBinaryResponses: this.retainedBinaryResponses,
            retainedBinaryBytes: this.retainedBinary.used,
            droppedFrames: this.droppedFrameCount,
            activeTimers: this.timers.size + channel.activeTimers,
            readPaused: channel.readPaused,
            retired: this.retiredInfo !== null,
        };
    }

    /**
     * `request` synchronously admits one `Request` to the channel writer FIFO and allocates its correlation with admission.
     * The client allocates each correlation with writer admission so writer-enqueue order equals correlation order.
     * `request` throws `HostCallError("not_sent")` when admission is refused.
     * `request` creates no correlation or queue entry when admission is refused.
     * A `produce` failure after `onPublish` throws `outcome_unknown` and retires the generation.
     */
    request(params: RequestParams): PendingRequest {
        if (this.retiredInfo) {
            throw new HostCallError(
                "not_sent",
                `connection generation is retired (${this.retiredInfo.reason})`,
                "connection_retired",
            );
        }
        if (this.phase !== "frames") {
            throw new HostCallError(
                "not_sent",
                "connection generation has not completed setup",
                "connection_not_ready",
            );
        }
        if (this.producing) {
            throw new HostCallError(
                "not_sent",
                "request() re-entered from a DirectFrameBody.fill callback",
                "reentrant_request",
            );
        }
        if (this.corrExhausted) {
            const error = new HostCallError(
                "not_sent",
                "correlation space exhausted after u64::MAX; the generation is retired",
                "correlations_exhausted",
            );
            this.retire("correlations_exhausted", error);
            throw error;
        }
        if (this.pending.size >= this.maxPendingRequests) {
            throw new HostCallError(
                "not_sent",
                `pending request capacity (${this.maxPendingRequests}) exhausted`,
                "pending_capacity",
            );
        }
        if (params.deadline.isExpired()) {
            throw new HostCallError(
                "not_sent",
                "request deadline expired before queue admission",
                "deadline_expired",
            );
        }
        // Empty `StreamData` frames retain one item without charging pending bytes, so `maxStreamItems` is their only bound.
        // `NaN` and `Infinity` make `streamItems.length >= maxStreamItems` false; a fractional ceiling permits `Math.ceil(maxStreamItems)` retained items.
        // A `NaN` or `Infinity` ceiling leaves retention unbounded; reject it before a pending entry exists or any byte reaches the peer.
        const maxStreamItems = params.maxStreamItems ?? DEFAULT_MAX_STREAM_ITEMS;
        if (!Number.isSafeInteger(maxStreamItems) || maxStreamItems < 0) {
            throw new HostCallError(
                "not_sent",
                `maxStreamItems must be a non-negative safe integer (got ${maxStreamItems})`,
                "invalid_max_stream_items",
            );
        }
        const flags = buildFlags(
            params.binary ?? false,
            params.priority ?? Priority.Interactive,
            false,
            params.admissionClass ?? AdmissionClass.Normal,
        );
        const body = params.body instanceof Uint8Array ? bytesFrameBody(params.body) : params.body;
        const corr = this.nextCorr;
        const header: EnvelopeHeader = {
            len: body.byteLength,
            ty: FrameType.Request,
            flags,
            channel: params.channel,
            epoch: params.epoch,
            corr,
        };
        const key = pendingKey(params.channel, params.epoch, corr);
        let resolveResult!: (terminal: RequestTerminal) => void;
        let rejectResult!: (error: unknown) => void;
        const result = new Promise<RequestTerminal>((resolve, reject) => {
            resolveResult = resolve;
            rejectResult = reject;
        });
        // The request path attaches a rejection handler because callers may abort or not await `result`.
        result.catch(() => {});
        const entry: PendingEntry = {
            key,
            channel: params.channel,
            epoch: params.epoch,
            corr,
            mode: params.mode ?? "unary",
            maxStreamItems,
            responseMode: params.responseMode ?? "json",
            deadline: params.deadline,
            cancelCloseTimer: null,
            writeInvoked: false,
            callerSettled: false,
            sawStream: false,
            streamItems: [],
            heldBytes: 0,
            resolve: resolveResult,
            reject: rejectResult,
            cancelDeadlineTimer: null,
            sendTicket: null,
            ticket: null,
        };
        // `request` registers the entry before admission so retirement settles it if channel publication fails synchronously.
        this.pending.set(key, entry);
        let ticket: FrameSendTicket;
        const guardedBody: DirectFrameBody = {
            byteLength: body.byteLength,
            ...(body.bytes === undefined ? {} : { bytes: body.bytes }),
            fill: (cursor) => {
                this.producing = true;
                try {
                    body.fill(cursor);
                } finally {
                    this.producing = false;
                }
            },
        };
        try {
            // `request` commits `corr` only after successful channel admission.
            ticket = this.channel.produce(
                {
                    ty: header.ty,
                    flags: header.flags,
                    channel: header.channel,
                    epoch: header.epoch,
                    corr: header.corr,
                },
                guardedBody,
                {
                    onPublish: () => {
                        entry.writeInvoked = true;
                    },
                },
                params.deadline,
            );
        } catch (error) {
            if (!entry.writeInvoked) {
                this.pending.delete(key);
                throw error;
            }
            // `onPublish` may have placed the frame in the ring; its outcome is unknown, so `retire` settles every pending entry.
            this.retire("write_failed", error);
            throw new HostCallError(
                "outcome_unknown",
                "channel failed after it began publishing the request",
                "write_failed",
                error,
            );
        }
        entry.sendTicket = ticket;
        if (corr === MAX_CORRELATION) {
            this.corrExhausted = true;
        } else {
            this.nextCorr = corr + 1n;
        }
        const meta: FrameMeta = {
            ty: FrameType.Request,
            channel: params.channel,
            epoch: params.epoch,
            corr,
            len: body.byteLength,
        };
        if (!this.retiredInfo) {
            entry.cancelDeadlineTimer = this.armDeadlineTimer(params.deadline, () =>
                this.onRequestDeadline(entry),
            );
            this.emitDiagnostic("enqueue", meta);
        }
        return {
            correlation: corr,
            result,
            abort: () => this.abortEntry(entry),
        };
    }

    /** The client routes a best-effort correlation-scoped `Cancel` through reserved capacity. */
    enqueueCancel(channel: number, epoch: number, corr: bigint): void {
        this.enqueueControlHeader({
            len: 0,
            ty: FrameType.Cancel,
            flags: buildFlags(false, Priority.Passive, false, AdmissionClass.Normal),
            channel,
            epoch,
            corr,
        });
    }

    /* */
    enqueueRouteGoodbye(channel: number, epoch: number, hooks?: FrameSendHooks): boolean {
        return this.enqueueControlHeader(
            {
                len: 0,
                ty: FrameType.Goodbye,
                flags: buildFlags(false, Priority.Passive, false, AdmissionClass.Normal),
                channel,
                epoch,
                corr: 0n,
            },
            hooks,
        );
    }

    closeRoutedRequests(channel: number, epoch: number, deadline: Deadline): RouteClose {
        const unavailable = () => ({
            sent: Promise.reject(new SocketClosedError("route Goodbye was not sent")),
            settled: Promise.resolve(false),
        });
        if (this.retiredInfo) return unavailable();
        const key = pendingKey(channel, epoch, 0n);
        const inFlight = this.closingRoutes.get(key);
        if (inFlight) return inFlight;
        if (this.closingRoutes.size >= MAX_CLOSING_ROUTES) {
            this.retire("control_exhausted");
            return unavailable();
        }
        const closed = Promise.withResolvers<boolean>();
        const publication = Promise.withResolvers<void>();
        let published = false;
        const cancel = this.armDeadlineTimer(deadline, () => {
            if (!published)
                this.retire(
                    "write_failed",
                    new SocketTimeoutError("route Goodbye publication deadline"),
                );
        });
        const close = {
            sent: publication.promise,
            settled: closed.promise,
            resolve: closed.resolve,
            fail: () => {
                cancel();
                if (!published)
                    publication.reject(new SocketClosedError("route Goodbye was not sent"));
                closed.resolve(false);
            },
        };
        this.closingRoutes.set(key, close);
        if (
            !this.enqueueRouteGoodbye(channel, epoch, {
                onComplete: () => {
                    published = true;
                    cancel();
                    publication.resolve();
                },
            })
        ) {
            this.retire("write_failed", new SocketClosedError("route Goodbye could not be queued"));
            return close;
        }
        for (const entry of this.pending.values()) {
            if (entry.channel !== channel || entry.epoch !== epoch) continue;
            if (entry.ticket?.timer != null) {
                this.disarmTimer(entry.ticket.timer);
                entry.ticket.timer = null;
            }
            entry.cancelCloseTimer = this.armDeadlineTimer(
                entry.deadline.stage(this.cleanupTicketMs),
                () => this.onCloseDeadline(entry),
            );
        }
        return close;
    }

    private onCloseDeadline(entry: PendingEntry): void {
        if (this.pending.get(entry.key) !== entry) return;
        const unsent = !entry.writeInvoked && this.cancelQueuedFrame(entry);
        this.settleCallerReject(
            entry,
            new HostCallError(
                unsent ? "not_sent" : "outcome_unknown",
                "route close reached its settlement deadline",
                "route_gone",
            ),
        );
        this.finishEntry(entry);
    }

    /* */
    enqueueConnectionGoodbye(): void {
        this.enqueueControlHeader({
            len: 0,
            ty: FrameType.Goodbye,
            flags: buildFlags(false, Priority.Passive, false, AdmissionClass.Normal),
            channel: 0,
            epoch: 0,
            corr: 0n,
        });
    }

    /**
     * `retire` invokes `onRetired` once and clears active timers.
     */
    retire(reason: RetirementReason, error?: unknown): void {
        if (this.retiredInfo) return;
        const info: RetirementInfo = Object.freeze({ reason, error });
        this.retiredInfo = info;
        for (const timer of this.timers) clearTimeout(timer);
        this.timers.clear();
        this.budget.freeze();
        for (const entry of [...this.pending.values()]) {
            if (!entry.callerSettled) {
                entry.callerSettled = true;
                if (entry.writeInvoked) {
                    entry.reject(
                        new HostCallError(
                            "outcome_unknown",
                            `connection generation retired (${reason}) after a possible send`,
                            "generation_retired",
                            error,
                        ),
                    );
                } else {
                    entry.reject(
                        new HostCallError(
                            "not_sent",
                            `connection generation retired (${reason}) before any byte was written`,
                            "generation_retired",
                            error,
                        ),
                    );
                }
            }
            this.releaseBodies(entry.streamItems);
            entry.streamItems = [];
            this.resolveTicket(entry);
        }
        this.pending.clear();
        this.pendingHeld = 0;
        for (const closed of this.closingRoutes.values()) closed.fail();
        this.closingRoutes.clear();
        try {
            this.channel.close(
                error instanceof Error
                    ? error
                    : new SocketClosedError(`connection generation retired (${reason})`),
            );
        } catch {
            // Retirement resolves even if `channel.close()` throws.
        }
        this.resolveRetired(info);
        try {
            this.onRetired?.(info);
        } catch {
            // Observer exceptions must not affect retirement.
        }
    }

    // ------------------------------------------------------------------
    // Setup dials and authenticates the channel before frame delivery.
    // ------------------------------------------------------------------

    private async setup(deadline: Deadline): Promise<void> {
        const cancelSetupTimer = this.armDeadlineTimer(deadline, () =>
            this.retire(
                "setup_deadline",
                new SocketTimeoutError("connection setup deadline expired"),
            ),
        );
        try {
            // Raced against retirement: a channel whose start()
            // never settles — or ignores the close() that retirement issues
            // — must not strand setup after the timer above has already
            // retired this generation. Retirement waits one grace beat
            // before winning: a start() rejection caused by the same
            // failure (the auth reader observing the socket close) settles
            // within the window and keeps its richer classification, and
            // both branches attach handlers, so no promise is left
            // unhandled.
            await new Promise<void>((resolve, reject) => {
                let settled = false;
                let retirementTimer: ReturnType<typeof setTimeout> | null = null;
                const settle = (complete: () => void): void => {
                    if (settled) return;
                    settled = true;
                    if (retirementTimer !== null) clearTimeout(retirementTimer);
                    complete();
                };
                void this.retired.then((info) => {
                    if (settled) return;
                    retirementTimer = setTimeout(
                        () =>
                            settle(() =>
                                reject(
                                    info.error instanceof Error
                                        ? info.error
                                        : new SocketClosedError(
                                              `connection retired during setup: ${info.reason}`,
                                          ),
                                ),
                            ),
                        RETIREMENT_SETTLE_GRACE_MS,
                    );
                });
                this.channel.start(deadline).then(
                    () => settle(() => resolve()),
                    (error: unknown) =>
                        settle(() =>
                            reject(error instanceof Error ? error : new Error(String(error))),
                        ),
                );
            });
            if (this.retiredInfo) {
                // A `start()` success after retirement must surface the stored retirement cause rather than a generic close error.
                const cause = this.retiredInfo.error;
                throw cause instanceof Error
                    ? cause
                    : new SocketClosedError(
                          `connection retired during setup: ${this.retiredInfo.reason}`,
                      );
            }
            // A `start()` that settles in the same loop turn the deadline passes runs before the expiry timer fires.
            if (deadline.isExpired()) {
                const error = new SocketTimeoutError("connection setup deadline expired");
                this.retire("setup_deadline", error);
                throw error;
            }
            // Identity comes from the ring channel's authenticated setup or
            // from the test-only pre-attached channel seam.
            this.daemonVer = this.identity.daemonVer;
            this.authenticatedDaemonId = this.identity.daemonId;
            this.phase = "frames";
        } finally {
            cancelSetupTimer();
        }
        this.channel.beginFrames();
    }

    // ------------------------------------------------------------------
    // ------------------------------------------------------------------

    private dispatch(header: EnvelopeHeader, body: ReceiveLease): void {
        this.emitDiagnostic("dispatch", {
            ty: header.ty,
            channel: header.channel,
            epoch: header.epoch,
            corr: header.corr,
            len: body.byteLength,
        });
        switch (header.ty) {
            case FrameType.Ping:
                this.releaseLease(body);
                // The host's Ping correlations are a no-reuse namespace of their own (wire doc 8.3).
                if (header.corr <= this.hostPingWatermark) {
                    this.retire(
                        "protocol_violation",
                        new Error(`host reused Ping correlation ${header.corr}`),
                    );
                    return;
                }
                this.hostPingWatermark = header.corr;
                this.enqueueControlHeader({ ...header, ty: FrameType.Pong });
                return;
            case FrameType.Goodbye:
                this.releaseLease(body);
                if (header.channel === 0) {
                    this.retire(
                        "connection_goodbye",
                        new SocketClosedError("host sent connection Goodbye"),
                    );
                } else {
                    this.handleRouteGoodbye(header.channel, header.epoch);
                }
                return;
            case FrameType.Push:
                this.releaseLease(body);
                this.droppedFrameCount++;
                return;
            case FrameType.Error:
                this.dispatchError(header, body);
                return;
            case FrameType.Response:
            case FrameType.StreamData:
            case FrameType.StreamEnd:
                this.dispatchToPending(header, body);
                return;
            default:
                this.releaseLease(body);
        }
    }

    /**
     * An `Error` body is structurally required to be the canonical JSON
     * `ErrorBody`, so a malformed one closes the generation whether or not a
     * correlation matches; a matching entry settles first under its own code
     * rather than the generic retirement code.
     */
    private dispatchError(header: EnvelopeHeader, lease: ReceiveLease): void {
        const body = this.consumeJson(lease, false);
        if (!isCanonicalErrorBody(body)) {
            const entry = this.pending.get(pendingKey(header.channel, header.epoch, header.corr));
            const violation = new Error("host sent a malformed Error body");
            if (entry && !entry.callerSettled) {
                this.settleCallerReject(
                    entry,
                    new HostCallError(
                        "outcome_unknown",
                        violation.message,
                        "protocol_violation",
                        violation,
                    ),
                );
            }
            this.retire("protocol_violation", violation);
            return;
        }
        const entry = this.pending.get(pendingKey(header.channel, header.epoch, header.corr));
        if (!entry) {
            this.droppedFrameCount++;
            return;
        }
        if (!entry.callerSettled) {
            this.settleCallerResolve(entry, {
                kind: "error",
                body,
                flags: header.flags,
                stream: entry.mode === "stream" ? entry.streamItems : [],
                sawStream: entry.sawStream,
            });
        }
        this.finishEntry(entry);
    }

    private dispatchToPending(header: EnvelopeHeader, lease: ReceiveLease): void {
        const entry = this.pending.get(pendingKey(header.channel, header.epoch, header.corr));
        if (!entry) {
            this.releaseLease(lease);
            this.droppedFrameCount++;
            return;
        }
        if (header.ty === FrameType.StreamData) {
            if (entry.callerSettled) {
                this.releaseLease(lease);
                return;
            }
            entry.sawStream = true;
            if (entry.mode === "unary") {
                this.releaseLease(lease);
                return;
            }
            // Every refusal below is local: no terminal was observed and the
            // host may keep working, so the caller's outcome stays unknown.
            const mismatch = bodyModeMismatch(entry, header);
            if (mismatch) {
                this.rejectStream(
                    entry,
                    lease,
                    new HostCallError("outcome_unknown", mismatch.message, mismatch.code),
                );
                return;
            }
            if (entry.streamItems.length >= entry.maxStreamItems) {
                this.rejectStream(
                    entry,
                    lease,
                    new HostCallError(
                        "outcome_unknown",
                        `stream exceeded ${entry.maxStreamItems} retained items`,
                        "stream_item_limit",
                    ),
                );
                return;
            }
            // Retained items are owned copies charged to the aggregate budget;
            // admission runs before the copy so an over-cap body is never materialized.
            if (this.budget.wouldExceed(lease.byteLength)) {
                this.rejectStream(
                    entry,
                    lease,
                    new HostCallError(
                        "outcome_unknown",
                        "stream retention would exceed the aggregate connection memory cap",
                        "memory_cap",
                    ),
                );
                return;
            }
            const body = flagsBinary(header.flags)
                ? this.ownedStreamCopy(lease)
                : this.consumeJson(lease, entry.responseMode === "exact_json");
            if (body === null) return;
            entry.streamItems.push(body);
            entry.heldBytes += body.byteLength;
            this.chargePending(body.byteLength);
            return;
        }
        if (entry.callerSettled) {
            this.releaseLease(lease);
            this.finishEntry(entry);
            return;
        }
        if (header.ty === FrameType.StreamEnd) {
            this.releaseLease(lease);
            if (entry.mode === "stream") {
                this.settleCallerResolve(entry, {
                    kind: "stream_end",
                    body: EMPTY_JSON_BODY,
                    flags: header.flags,
                    stream: entry.streamItems,
                    sawStream: entry.sawStream,
                });
            } else {
                this.settleCallerReject(
                    entry,
                    new HostCallError(
                        "terminal",
                        "unary request received a stream; the sequence was drained privately",
                        "unexpected_stream",
                    ),
                );
            }
        } else {
            const mismatch = bodyModeMismatch(entry, header);
            if (mismatch) {
                this.releaseLease(lease);
                this.settleCallerReject(
                    entry,
                    new HostCallError("terminal", mismatch.message, mismatch.code),
                );
                this.finishEntry(entry);
                return;
            }
            const body = this.consumeBody(entry, header, lease);
            if (body === null) {
                this.settleCallerReject(
                    entry,
                    new HostCallError(
                        "terminal",
                        "binary response exceeds the retained-response quota; it was released unread",
                        "retained_response_limit",
                    ),
                );
                this.finishEntry(entry);
                return;
            }
            // A streamed sequence ends only with `StreamEnd` or `Error` (wire doc 9.1).
            if (entry.sawStream) {
                if (body instanceof ReceiveLease) this.releaseLease(body);
                this.settleCallerReject(
                    entry,
                    new HostCallError(
                        "terminal",
                        "Response after StreamData; a streamed sequence ends with StreamEnd or Error",
                        "unexpected_stream",
                    ),
                );
            } else {
                this.settleCallerResolve(entry, {
                    kind: "response",
                    body,
                    flags: header.flags,
                    stream: [],
                    sawStream: false,
                });
            }
        }
        this.finishEntry(entry);
    }

    /** Rejects a non-terminal stream item, drops its correlation, and best-effort cancels host work. */
    private rejectStream(entry: PendingEntry, lease: ReceiveLease, error: HostCallError): void {
        this.releaseLease(lease);
        this.settleCallerReject(entry, error);
        this.finishEntry(entry);
        if (entry.channel !== 0) {
            this.enqueueCancel(entry.channel, entry.epoch, entry.corr);
        }
    }

    // ------------------------------------------------------------------
    // Body consumption and lease release.
    // ------------------------------------------------------------------

    /**
     * A binary body stays in its lease and is charged to the retained-response quotas until
     * the caller releases it; a JSON body is decoded and the lease released. `null` means the
     * quota refused the body, which was released unread.
     */
    private consumeBody(
        entry: PendingEntry,
        header: EnvelopeHeader,
        lease: ReceiveLease,
    ): RequestReceiveBody | null {
        return flagsBinary(header.flags)
            ? this.retainBinary(lease)
            : this.consumeJson(lease, entry.responseMode === "exact_json");
    }

    /**
     * Wraps a caller-bound binary lease so its quota charge returns exactly once, when the
     * caller releases it, including after the connection has closed. The transport block
     * itself returns through the inner lease, so the caller's retention never pins anything
     * beyond its own block. A channel close releases that block; the wrapper then refuses
     * reads and only its charge outlives the connection.
     */
    private retainBinary(lease: ReceiveLease): ReceiveLease | null {
        const byteLength = lease.byteLength;
        if (
            this.retainedBinaryResponses >= this.maxRetainedBinaryResponses ||
            this.retainedBinary.wouldExceed(byteLength)
        ) {
            this.releaseLease(lease);
            return null;
        }
        this.retainedBinaryResponses += 1;
        this.retainedBinary.charge(byteLength);
        const segments = Array.from({ length: lease.segmentCount }, (_, index) =>
            lease.segment(index),
        );
        let refunded = false;
        const refund = (): void => {
            if (refunded) return;
            refunded = true;
            this.retainedBinaryResponses -= 1;
            this.retainedBinary.release(byteLength);
        };
        return new ReceiveLease(segments, refund, OWNED_STREAM_COPIES, () => {
            try {
                lease.release();
            } catch {
                return "quarantined";
            }
            return "released";
        });
    }

    /** `exact` selects `parseExactJson`; an `Error` body is always decoded plainly, since the canonical `ErrorBody` carries no integer a double cannot hold. */
    private consumeJson(lease: ReceiveLease, exact: boolean): JsonReceiveBody {
        const byteLength = lease.byteLength;
        let text: string | null = null;
        let value: unknown;
        let valid = false;
        try {
            const decoder = new TextDecoder("utf-8", { fatal: true });
            text = "";
            for (let index = 0; index < lease.segmentCount; index++) {
                text += decoder.decode(lease.segment(index), { stream: true });
            }
            text += decoder.decode();
            try {
                value = exact ? parseExactJson(text) : JSON.parse(text);
                valid = true;
            } catch {
                value = undefined;
            }
            return { kind: "json", byteLength, text, value, valid };
        } catch {
            return { kind: "json", byteLength, text: null, value: undefined, valid: false };
        } finally {
            this.releaseLease(lease);
        }
    }

    /** Retained stream items must not hold ring descriptors: exhausting the fixed-depth ring prevents publishing the terminal that releases them. */
    private ownedStreamCopy(lease: ReceiveLease): ReceiveLease | null {
        let owned: Uint8Array;
        try {
            owned = lease.takeOwned();
        } catch (error) {
            // `takeOwned` releases the lease; a quarantine surfaces there.
            this.retire("quarantined", error);
            return null;
        }
        return new ReceiveLease([owned], () => {}, OWNED_STREAM_COPIES);
    }

    /**
     * Releases a lease without letting the throw unwind dispatch or teardown.
     * A quarantined outcome means the ring storage behind the lease is
     * uncertain, so the generation retires rather than reuse it.
     */
    private releaseLease(lease: ReceiveLease): void {
        if (lease.isReleased()) return;
        try {
            lease.release();
        } catch (error) {
            this.retire("quarantined", error);
        }
    }

    private releaseBodies(bodies: readonly RequestReceiveBody[]): void {
        for (const body of bodies) {
            if (body instanceof ReceiveLease) this.releaseLease(body);
        }
    }

    private handleRouteGoodbye(channel: number, epoch: number): void {
        for (const entry of [...this.pending.values()]) {
            if (entry.channel !== channel || entry.epoch !== epoch) continue;
            if (!entry.writeInvoked && this.cancelQueuedFrame(entry)) {
                this.settleCallerReject(
                    entry,
                    new HostCallError(
                        "not_sent",
                        "route closed by host before any request byte was written",
                        "route_gone",
                    ),
                );
            } else {
                this.settleCallerReject(
                    entry,
                    new HostCallError(
                        "outcome_unknown",
                        "route closed by host (route Goodbye) before a matching terminal",
                        "route_gone",
                    ),
                );
            }
            this.finishEntry(entry);
        }
        const key = pendingKey(channel, epoch, 0n);
        const close = this.closingRoutes.get(key);
        if (close) {
            this.closingRoutes.delete(key);
            close.resolve(true);
            return;
        }
        try {
            this.onRouteGoodbyeHook?.(channel, epoch);
        } catch {}
    }

    /* */
    private settleCallerResolve(entry: PendingEntry, terminal: RequestTerminal): void {
        if (entry.callerSettled) return;
        entry.callerSettled = true;
        this.clearEntryDeadline(entry);
        if (entry.heldBytes > 0) {
            this.releasePending(entry.heldBytes);
            entry.heldBytes = 0;
        }
        entry.streamItems = [];
        entry.resolve(terminal);
    }

    private settleCallerReject(entry: PendingEntry, error: unknown): void {
        if (entry.callerSettled) return;
        entry.callerSettled = true;
        this.clearEntryDeadline(entry);
        entry.reject(error);
    }

    /* */
    private finishEntry(entry: PendingEntry): void {
        entry.cancelCloseTimer?.();
        entry.cancelCloseTimer = null;
        if (this.pending.get(entry.key) === entry) {
            this.pending.delete(entry.key);
        }
        this.clearEntryDeadline(entry);
        if (entry.heldBytes > 0) {
            this.releasePending(entry.heldBytes);
            entry.heldBytes = 0;
        }
        this.releaseBodies(entry.streamItems);
        entry.streamItems = [];
        this.resolveTicket(entry);
        if (this.pending.size === 0 && this.retiredInfo === null) {
            try {
                this.onPendingZeroHook?.();
            } catch {}
        }
    }

    private clearEntryDeadline(entry: PendingEntry): void {
        if (entry.cancelDeadlineTimer !== null) {
            entry.cancelDeadlineTimer();
            entry.cancelDeadlineTimer = null;
        }
    }

    private resolveTicket(entry: PendingEntry): void {
        const ticket = entry.ticket;
        if (!ticket || ticket.settled) return;
        ticket.settled = true;
        if (ticket.timer !== null) {
            this.disarmTimer(ticket.timer);
            ticket.timer = null;
        }
        ticket.resolve();
    }

    /**
     */
    private cancelQueuedFrame(entry: PendingEntry): boolean {
        const ticket = entry.sendTicket;
        if (!ticket) return false;
        entry.sendTicket = null;
        return ticket.cancel();
    }

    private onRequestDeadline(entry: PendingEntry): void {
        if (this.pending.get(entry.key) !== entry || entry.callerSettled) return;
        if (entry.cancelCloseTimer) {
            this.onCloseDeadline(entry);
            return;
        }
        if (!entry.writeInvoked && this.cancelQueuedFrame(entry)) {
            this.settleCallerReject(
                entry,
                new HostCallError(
                    "not_sent",
                    "request deadline expired before any byte was written",
                    "deadline_expired",
                ),
            );
        } else {
            this.settleCallerReject(
                entry,
                new HostCallError(
                    "outcome_unknown",
                    "request deadline expired after a possible send without a terminal",
                    "deadline_expired",
                ),
            );
        }
        this.finishEntry(entry);
    }

    /**
     */
    private abortEntry(entry: PendingEntry): AbortHandle {
        if (this.pending.get(entry.key) !== entry || entry.callerSettled) {
            return { cleanup: entry.ticket ? entry.ticket.promise : Promise.resolve() };
        }
        if (!entry.writeInvoked && this.cancelQueuedFrame(entry)) {
            this.settleCallerReject(
                entry,
                new HostCallError(
                    "not_sent",
                    "request aborted before any byte was written",
                    "aborted",
                ),
            );
            this.finishEntry(entry);
            return { cleanup: Promise.resolve() };
        }
        this.settleCallerReject(
            entry,
            new HostCallError(
                "outcome_unknown",
                "request aborted after a possible send without a terminal",
                "aborted",
            ),
        );
        if (entry.heldBytes > 0) {
            this.releasePending(entry.heldBytes);
            entry.heldBytes = 0;
        }
        this.releaseBodies(entry.streamItems);
        entry.streamItems = [];
        // `Cancel` is legal only for a routed correlation.
        if (entry.channel !== 0) {
            this.enqueueCancel(entry.channel, entry.epoch, entry.corr);
        }
        let resolveTicket!: () => void;
        const promise = new Promise<void>((resolve) => {
            resolveTicket = resolve;
        });
        const ticket: CleanupTicket = {
            promise,
            resolve: resolveTicket,
            settled: false,
            timer: null,
        };
        if (!this.closingRoutes.has(pendingKey(entry.channel, entry.epoch, 0n))) {
            ticket.timer = this.armTimer(this.cleanupTicketMs, () =>
                this.retire(
                    "cleanup_deadline",
                    new SocketTimeoutError("cleanup ticket deadline expired without a terminal"),
                ),
            );
        }
        entry.ticket = ticket;
        return { cleanup: promise };
    }

    // ------------------------------------------------------------------
    // ------------------------------------------------------------------

    /**
     * The channel owns control admission: a full ring closes it as
     * `control_exhausted`, which retires this generation through `onClosed`.
     * Any other refused publication is counted as a dropped frame; refused
     * publications do not unwind the inbound dispatch that requested them.
     */
    private enqueueControlHeader(header: EnvelopeHeader, hooks?: FrameSendHooks): boolean {
        if (this.retiredInfo) return false;
        try {
            this.channel.sendControl(header, hooks);
        } catch {
            this.droppedFrameCount++;
            return false;
        }
        if (this.retiredInfo) return false;
        this.emitDiagnostic("enqueue", {
            ty: header.ty,
            channel: header.channel,
            epoch: header.epoch,
            corr: header.corr,
            len: 0,
        });
        return true;
    }

    /**
     */
    flushWrites(deadline: Deadline): Promise<void> {
        return this.channel.flush(deadline);
    }

    private emitDiagnostic(type: ConnectionDiagnosticEvent["type"], meta: FrameMeta): void {
        const hook = this.onDiagnostic;
        if (!hook) return;
        try {
            hook({
                type,
                frameType: meta.ty,
                channel: meta.channel,
                epoch: meta.epoch,
                corr: meta.corr,
                len: meta.len,
            });
        } catch {}
    }

    // ------------------------------------------------------------------
    // ------------------------------------------------------------------

    private chargePending(bytes: number): void {
        this.pendingHeld += bytes;
        this.budget.charge(bytes);
    }

    private releasePending(bytes: number): void {
        if (this.retiredInfo) return;
        this.pendingHeld -= bytes;
        this.budget.release(bytes);
    }

    // ------------------------------------------------------------------
    // Timers.
    // ------------------------------------------------------------------

    private armTimer(ms: number, fn: () => void): ReturnType<typeof setTimeout> {
        const timer = setTimeout(
            () => {
                this.timers.delete(timer);
                if (!this.retiredInfo) fn();
            },
            Math.max(0, ms),
        );
        this.timers.add(timer);
        return timer;
    }

    /**
     */
    private armDeadlineTimer(deadline: Deadline, fn: () => void): () => void {
        return armExpiryTimer(deadline, fn, {
            schedule: (fire, ms) => this.armTimer(ms, fire),
            cancel: (handle) => this.disarmTimer(handle as ReturnType<typeof setTimeout>),
        });
    }

    private disarmTimer(timer: ReturnType<typeof setTimeout>): void {
        clearTimeout(timer);
        this.timers.delete(timer);
    }
}
