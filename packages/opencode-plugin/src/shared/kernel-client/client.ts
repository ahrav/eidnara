/**
 * Thin client over the daemon's `kernel.*` routes. Every method resolves to a
 * `MemoryState` plus the route's typed payload and never throws into the tool;
 * the caller owns the abort signal and the deadline.
 */

import { createHash } from "node:crypto";
import type { MemoryOffSource } from "../../config/project-security";
import { clip } from "../error-message";
import { caughtField } from "../guarded-read";
import { Deadline, isConnectTransient, isHostCallError, type MonotonicClock } from "../host-client";
import { startRefusalOf } from "../host-lifecycle/unconfirmed-daemon";
import { sessionLog } from "../logger";
import type { NamedPerson } from "../named-person";
import { stableStringify } from "../stable-json";
import {
    cancelled,
    conflict,
    disabled,
    invalid,
    type MemoryState,
    memoryOffCause,
    stateKey,
    unavailable,
} from "./state";
import { TokenCache, type TokenStore } from "./token";
import {
    type CandidatesPayload,
    type ChainEnds,
    type CommitPayload,
    type DispositionEvent,
    MAX_COMMIT_OPERATIONS,
    MAX_COMMIT_TOKENS,
    MAX_READ_OBJECT_IDS,
    type MutationToken,
    type Parsed,
    type PreviewPayload,
    parseCandidatesResponse,
    parseChainEnds,
    parseChainHeads,
    parseCommitResponse,
    parseContestMarks,
    parsePreviewResponse,
    parseQueryResponse,
    parseReadResponse,
    parseStaleMarks,
    type QueryPayload,
    type ReadPayload,
    type ReadRow,
    type Sensitivity,
} from "./wire";

export interface KernelTransportCall {
    sessionId: string;
    projectRoot: string;
    method: string;
    body: unknown;
    signal?: AbortSignal;
    timeoutMs?: number;
    /** The `KernelTransport.connectionIdentity()` the body was built under; a transport whose identity has moved refuses to send it. */
    connectionIdentity?: string;
    /** The name that the route has to be opened with. Without this member no name is asked for, and `{ name: undefined }` asks for a route that names nobody. A transport refuses to send the body over a route of another name, as for a moved identity. */
    expectedPerson?: { name: string | undefined };
    /** Told for each answer, ahead of it: the `KernelTransport.routeOf` of the route that the request went over. */
    onServed?: (route: string) => void;
}

/** The bounds a rebind runs under: the same signal and remaining budget the failed request carried. */
export type KernelRebind = Omit<KernelTransportCall, "method" | "body">;

/** The transport surface the client depends on; `HostModuleTransport` is adapted onto it. */
export interface KernelTransport {
    /** False marks the daemon unreachable; a transport that starts the daemon during `call` answers true with no connection file. */
    connectionFileExists(): boolean;
    /** An opaque token that changes whenever the connection `call` would send on changes, so the daemon behind it may differ. Tokens and `as_of` positions are only valid against the daemon they were read from, so a body built under one identity must not be sent under another. */
    connectionIdentity?(): string;
    /** The person whose name the session's route to `projectRoot` was opened with; without a route, the one whom the next route names. */
    personOf?(sessionId: string, projectRoot: string): NamedPerson | undefined;
    /** Names the project and the person of the session's route, or of the next one where it has none. Two routes of one project and one person have one identity, also over two connections. */
    routeOf?(sessionId: string, projectRoot: string): string | undefined;
    /** Resolves the daemon's raw response. Rejects with `StoreLifecycleError` when the daemon is reachable but its store is not ready to serve, with `ConnectionIdentityChangedError` when the body's `connectionIdentity` or `expectedPerson` does not match and nothing was sent, with `LaneFullError` when the call found no place to wait and nothing was sent; any other rejection is a transport failure. */
    call(args: KernelTransportCall): Promise<unknown>;
    /** Rebinds the session route after the daemon reports `route_unbound`. The transport settles within `timeoutMs` and on `signal` exactly as `call` does, so a stalled rebind cannot hold a read or commit past the caller's deadline. */
    ensureRoute(args: KernelRebind): Promise<void>;
}

/** The store lifecycle states a transport can observe before any request reaches a kernel route. */
export type StoreLifecycleReason = "store_starting" | "store_unavailable";

/** Thrown by a transport whose daemon reports the store as not ready before the request is sent; the client maps `reason` to the same-named `unavailable` state instead of `invalid:internal`. */
export class StoreLifecycleError extends Error {
    constructor(readonly reason: StoreLifecycleReason) {
        super(`daemon store is ${reason === "store_starting" ? "starting" : "unavailable"}`);
        this.name = "StoreLifecycleError";
    }
}

/** Thrown by a transport that refused to send a body built under a previous connection identity, or for a route of another name. The refused attempt sent nothing, so the client treats it as `snapshot_diverged`, or as `outcome_unknown` where an earlier send of the same write lost its answer: its tokens are dropped and the caller's read-then-retry path rebuilds the request against the daemon now behind the transport. */
export class ConnectionIdentityChangedError extends Error {
    constructor() {
        super("daemon connection changed before the request was sent");
        this.name = "ConnectionIdentityChangedError";
    }
}

/** Thrown by a transport that had no place for the call to wait in. Nothing was sent, so the same call can be made again. */
export class LaneFullError extends Error {
    override readonly name = "LaneFullError";
    override readonly message = "module transport queue is full";
}

export type Surface = "auto_inject" | "auto_search" | "explicit_search";
export type SourceKind = "assistant" | "model" | "memory_classifier" | "user";

export interface DecisionSpecInput {
    decision_id: string;
    object_id: string;
    domain_id: string;
    proposition_id?: string;
    anchor_id?: string;
    evidence_id?: string;
    decision_kind: string;
    payload: { summary: string; rationale: string };
    source_id: string;
    source_revision: number;
    sensitivity?: Sensitivity;
    /** Whether the route's principal alone reads the row. The daemon refuses it on a route that names none; a successor carries what its predecessor did. */
    principal_only?: boolean;
}

/** A repository file at a git object id: the `evidence_ref` a dispute may cite. The daemon validates both fields. */
export interface EvidenceRef {
    path: string;
    git_object_id: string;
}

export interface DispositionOperation {
    op: "disposition";
    object_id: string;
    event: DispositionEvent;
    /** Names the approval that authorizes a move toward a less restrictive disposition; a tightening needs none. */
    approval_object_id?: string;
    /** A live Kernel evidence id of the bound project. `mark_disputed` and `contradict` carry this, `evidence_ref`, or both; every other event carries neither. */
    evidence_id?: string;
    /** A repository file the dispute cites; see `evidence_id` for which events take it. */
    evidence_ref?: EvidenceRef;
}

export type CommitOperation =
    | { op: "insert_decision"; spec: DecisionSpecInput }
    | { op: "supersede_decision"; replaced_object_id: string; spec: DecisionSpecInput }
    | { op: "retire_decision"; object_id: string }
    | DispositionOperation;

export interface CallOptions {
    signal?: AbortSignal;
    deadlineMs?: number;
}

export interface ReadArgs extends CallOptions {
    surface: Surface;
    asOf?: number | null;
    gated?: boolean;
    /** Scopes the read to the named objects before the daemon applies its row cap, so a targeted lookup reaches a live row a capped unfiltered snapshot drops. At most `MAX_READ_OBJECT_IDS` ids; a longer list answers `invalid_input` without a daemon round trip. */
    objectIds?: readonly string[];
    /** `before` supports pagination through results that exceed the daemon's row cap: the daemon serves only the rows that follow the named row in serving order. */
    before?: ReadCursor;
    /** `false` leaves the returned rows' mutation tokens out of the token cache, for a read whose rows the caller ranks and mostly discards. */
    cacheTokens?: boolean;
    /** Asks which memories the block of a new session has no room for. It goes with the first page of `explicit_search` at the tip. */
    blockRoom?: boolean;
}

/** `ReadCursor` identifies a row's position in the daemon's serving order. */
export interface ReadCursor {
    createdCommitSeq: number;
    objectId: string;
}

export interface IntentArgs {
    actor: string;
    /** Stable identity the operation key hashes together with the producer and actor; a redelivered identity with different request bytes hits `operation_key_reused` instead of committing twice, so caller-controlled free text never rides here — it goes in `cause`. */
    operationId: string;
    /** Free-text audit trail carried in `intent.cause`; never key or digest material. The daemon records it against the commit that applied, and a redelivery that regenerates the text must still replay that receipt rather than hit `operation_key_reused`. */
    cause: string;
    /** Defaults to the client's producer. */
    producer?: string;
    /** Derived from the canonical JSON of the operations when omitted. */
    requestDigest?: string;
}

export interface CommitArgs extends CallOptions, IntentArgs {
    operations: CommitOperation[];
    /**
     * The complete token set for the envelope. When omitted, the cache supplies
     * one token per replaced or retired object and reads any object without a
     * cached token. When given, no cache lookup happens. The daemon fences only the tokens it receives, so a target left out of a given set is mutated unfenced; the client does not refuse that, because an empty set is how a caller replays a receipt whose targets are already superseded, where a refresh read would answer `retracted` before the receipt lookup runs.
     */
    tokens?: MutationToken[];
    sourceKind?: SourceKind;
    assertedSourceClass?: string;
    assertedTaintClass?: string;
    /** `false` leaves the tokens of the receipt out of the token cache. */
    cacheTokens?: boolean;
    /** {@link KernelTransportCall.expectedPerson} of the name that the commit was previewed under. Over a route of another name the commit is not sent, and the answer is `snapshot_diverged`, or `outcome_unknown` where an earlier send of it lost its answer. The read that fetches a missing token asks for no name. */
    expectedPerson?: KernelTransportCall["expectedPerson"];
}

export type MutationArgs = Omit<CommitArgs, "operations" | "tokens" | "expectedPerson">;

/** A preview carries the same intent as the commit it stands in for, so the daemon parses the identity it would later record; tokens are refused, so none are collected. */
export interface PreviewArgs extends MutationArgs {
    operations: DispositionOperation[];
}

export type AvailableState = Extract<MemoryState, { kind: "available" }>;
export type NonAvailableState = Exclude<MemoryState, { kind: "available" }>;

/** `available` carries the payload; any other state carries only itself. */
export type KernelResult<P> = ({ state: AvailableState } & P) | { state: NonAvailableState };

/** Narrows a result to its payload-bearing arm. */
export function isAvailable<P>(result: KernelResult<P>): result is { state: AvailableState } & P {
    return result.state.kind === "available";
}

export type ReadResult = KernelResult<ReadPayload>;

export interface QueryArgs extends CallOptions {
    query: string;
    destination: "local" | "remote";
}

export type QueryResult = KernelResult<QueryPayload>;

export interface CandidatesArgs extends CallOptions {
    decisionObjectId: string;
    /** The `next` of a prior page; `null` starts at the first row. */
    after?: string | null;
    limit?: number;
}

export type CandidatesResult = KernelResult<CandidatesPayload>;

/**
 * A read projected to the value injectors and status surfaces carry: the state, the rows, and the snapshot position the
 * rows were read at. Without an `available` read there are no rows and no position, but for one case: where
 * `leavesCanonicalRows` holds of the gate's state, `readSearchMemorySnapshot` puts the rows and the position of an ungated
 * read under that state.
 */
export interface KernelMemorySnapshot {
    /** Those of `rows` that a person marked stale, `atLeast` where not every row that can be was asked about. `null` where the daemon did not say; absent where no row can be, and where nobody asked. */
    markedStale?: { ids: ReadonlySet<string>; atLeast: boolean } | null;
    state: MemoryState;
    rows: ReadRow[];
    knownAsOf: number | null;
    /** Mirrors the read's `truncated` flag: the daemon dropped rows to fit its per-read bounds, so `rows` is a capped prefix and counts derived from it are lower bounds. */
    truncated?: boolean;
    /** The root that `rows` were read under. */
    projectRoot?: string;
    /** Set by the sidebar's poll where OpenCode has not named the session's directory, so that the root of its block is not known. */
    blockRootUnknown?: boolean;
}

/** Resolves the client bound to one session and filesystem project root. */
export type KernelClientResolver = (args: {
    sessionId: string;
    projectRoot: string;
}) => KernelClient;

export function kernelMemorySnapshotFrom(result: ReadResult): KernelMemorySnapshot {
    return isAvailable(result)
        ? {
              state: result.state,
              rows: result.rows,
              knownAsOf: result.known_as_of,
              truncated: result.truncated,
          }
        : { state: result.state, rows: [], knownAsOf: null };
}
export type CommitResult = KernelResult<CommitPayload>;
export type PreviewResult = KernelResult<PreviewPayload>;

/** The daemon connection, and the `KernelTransport.routeOf` of a session's route over it. */
export interface HeldRoute {
    connection: string | undefined;
    reader: string;
}

export interface KernelClientOptions {
    transport: KernelTransport;
    enabled: boolean;
    memoryOffSources?: readonly MemoryOffSource[];
    sessionId: string;
    projectRoot: string;
    /** `intent.producer` on every write; part of the `(producer, operation_key)` identity. */
    producer?: string;
    tokens?: TokenStore;
    /** Bounds a call whose caller passes no `deadlineMs`. */
    defaultDeadlineMs?: number;
    /** Monotonic source every call deadline is measured against. Injectable for deterministic tests. */
    clock?: MonotonicClock;
    /** See `KernelClient.forUserList`, which alone sets it. */
    userList?: true;
    /** See `KernelClient.heldTo`, which alone sets it. */
    held?: { route: HeldRoute | undefined; changed: Error };
}

const DEFAULT_PRODUCER = "plugin";
const DEFAULT_DEADLINE_MS = 10_000;
/**
 * Fields of the operation key are joined with the ASCII unit separator. Every field but the last must be separator-free; then the joined bytes parse back to exactly one field list of that arity, so distinct inputs cannot collide by concatenation. The last field may itself be a separator-joined composite.
 */
export const OPERATION_KEY_SEPARATOR = "\u001f";

export function sha256Hex(input: string | Uint8Array): string {
    return createHash("sha256").update(input).digest("hex");
}

/** A separator-free value can precede another key field without shifting its boundary. */
export function isSeparatorFree(value: string): boolean {
    return !value.includes(OPERATION_KEY_SEPARATOR);
}

/** Rejects a non-final separator because it shifts field boundaries; persisted ids pin the join encoding, so escaping is not an option. */
function joinKeyFields(fields: readonly string[]): string {
    for (let index = 0; index + 1 < fields.length; index += 1) {
        if (!isSeparatorFree(fields[index] as string)) {
            throw new RangeError(
                `key field ${index} contains the U+001F separator and would shift the field boundary`,
            );
        }
    }
    return fields.join(OPERATION_KEY_SEPARATOR);
}

/** Stores persist ids minted here, so the separator, field order, and 32-hex slice are frozen byte-for-byte: the same inputs always resolve to the same id. Throws `RangeError` when a non-final field contains the separator. */
export function deriveObjectId(prefix: string, ...fields: readonly string[]): string {
    return `${prefix}_${sha256Hex(joinKeyFields(fields)).slice(0, 32)}`;
}

/** The body fields a commit is admitted under. `tokens` and `deadline_ms` stay out because the divergence retry and reissue legitimately change them. */
export interface RequestDigestInput {
    operations: readonly CommitOperation[];
    sourceKind: SourceKind;
    assertedSourceClass?: string;
    assertedTaintClass?: string;
}

/** Covers the operations and the classification fields (`source_kind`, asserted classes) that decide the stored trust class, so a reused key that changes any of them reads as a different body rather than a replay. */
export function deriveRequestDigest(input: RequestDigestInput): string {
    const body = {
        operations: input.operations,
        source_kind: input.sourceKind,
        asserted_source_class: input.assertedSourceClass,
        asserted_taint_class: input.assertedTaintClass,
    };
    // The JSON round-trip drops explicitly-undefined keys so a spec built by spread and a spec that omits the field hash identically; `stableStringify` then fixes key order.
    return sha256Hex(stableStringify(JSON.parse(JSON.stringify(body))));
}

/** The key names only the stable operation identity — never the body, which travels in `request_digest`, and never the free-text `cause` — so a redelivered identity with different bytes hits the daemon's `operation_key_reused` rejection instead of committing as a second operation. The project is not hashed here: the daemon prefixes every receipt key with the digest of the canonicalized bound root, so a root reached through a symlink and through its resolved path share one receipt namespace, which a client-side hash of the raw spelling would split. Throws `RangeError` when `producer` or `actor` contains the separator; `operationId` may be a separator-joined composite. */
export function deriveOperationKey(parts: {
    producer: string;
    actor: string;
    operationId: string;
}): string {
    return sha256Hex(joinKeyFields([parts.producer, parts.actor, parts.operationId]));
}

/** A successful invocation carries the connection identity its body was sent under, so the tokens in the response are recorded against the connection that minted them. */
type Invoked =
    | { ok: true; raw: unknown; reissued: boolean; connectionIdentity?: string }
    | { ok: false; state: NonAvailableState };

interface InvokeOptions {
    signal?: AbortSignal;
    deadline: Deadline;
    /** A write whose `outcome_unknown` is reissued once under the same identity and digest; the body is rebuilt per attempt so only `deadline_ms` reflects the budget left. */
    reissuable: boolean;
    /** A mutating call whose exhausted `outcome_unknown` must stay ambiguous: reads answer `daemon_absent` because re-reading is always safe, but a sent write may have committed and a definitive-looking failure invites a retry under a fresh identity. */
    mutating?: boolean;
    /** {@link KernelTransportCall.expectedPerson} */
    expectedPerson?: KernelTransportCall["expectedPerson"];
    /** The call goes out also where the plugin reads memory as off, since the daemon serves it there. */
    ifOff?: boolean;
}

/** The marks that the daemon applies also on a route whose memory is off (host wire protocol, section 7.12). */
const MARKS_IF_OFF: readonly DispositionEvent[] = ["mark_stale", "explicit_reject", "quarantine"];

/** Whether a commit of `operations`, and its preview, is served where memory is off: each is such a mark and names no approval. */
function isMarkIfOff(operations: readonly CommitOperation[]): boolean {
    const isServed = (sent: CommitOperation): boolean =>
        sent?.op === "disposition" &&
        MARKS_IF_OFF.includes(sent.event) &&
        (sent.approval_object_id ?? null) === null;
    return operations.length > 0 && operations.every(isServed);
}

function errorCodeOf(error: unknown): string | undefined {
    const code = caughtField(error, "code");
    return typeof code === "string" ? code : undefined;
}

/** host-client owns which connect-time failures are transient; a terminal `ConnectionFileError` falls through to `invalid(internal)` rather than reading as an absent daemon. */
function isDaemonAbsent(error: unknown): boolean {
    return isConnectTransient(error) || errorCodeOf(error) === "EIDNARA_HOST_CONNECTION_BACKOFF";
}

/** The code of a call that the transport ended with its time over while it waited, ahead of any send, for a place in its lane, a connection or a route. */
const WAIT_EXPIRED_CODE = "ETIMEDOUT";
/** How far ahead of the call's deadline such a wait can end: the lane turns a call away that has less than this left (`SERIAL_LANE_MIN_REMAINING_MS` of the module transport). With more left, the code is of another wait. */
const WAIT_EXPIRED_EARLY_MS = 25;

/** The host ends a cancelled request with this code. A commit that was under way can have gone through behind it (host wire protocol §9.2). */
const CANCELLED_CODE = "cancelled";

/** The kernel routes refuse an over-limit or malformed envelope with this transport code; it is the caller's input, not a daemon fault. */
const INVALID_PARAMS_CODE = "invalid_params";

/**
 * Codes a daemon answers when no `kernel.*` route matches the request, so the
 * caller sees the unknown-method state rather than an internal error.
 */
const UNKNOWN_METHOD_CODES: ReadonlySet<string> = new Set([
    "unrecognized_request_shape",
    "facade_envelope_not_supported",
]);

function isUnknownMethod(code: string | undefined): boolean {
    return code !== undefined && UNKNOWN_METHOD_CODES.has(code);
}

function nonAvailable(state: MemoryState): NonAvailableState {
    return state as NonAvailableState;
}

function isSnapshotDiverged(state: MemoryState): boolean {
    return state.kind === "unavailable" && state.reason === "snapshot_diverged";
}

export class KernelClient {
    private readonly options: KernelClientOptions;
    private readonly transport: KernelTransport;
    /** Whether memory is on for the session's project. */
    readonly enabled: boolean;
    private readonly memoryOffSources?: readonly MemoryOffSource[];
    private readonly sessionId: string;
    readonly projectRoot: string;
    private readonly producer: string;
    private readonly defaultDeadlineMs: number;
    private readonly clock: MonotonicClock | undefined;
    readonly tokens: TokenStore;

    /** The `invalid:internal` guidance points the operator at the plugin log, so the cause lands there, bounded and with its secrets masked. */
    private internal(method: string, error: unknown): MemoryState {
        return this.logged(invalid("internal"), method, error);
    }

    private logged(state: MemoryState, method: string, error: unknown): MemoryState {
        const code = isHostCallError(error)
            ? `${error.kind}${error.code ? `/${error.code}` : ""}`
            : "";
        const message = error instanceof Error ? error.message : String(error);
        sessionLog.warn(
            this.sessionId,
            `memory ${method} failed as ${stateKey(state)}${code ? ` (${code})` : ""}: ${clip(message, 300)}`,
        );
        return state;
    }

    constructor(options: KernelClientOptions) {
        this.transport = options.transport;
        this.enabled = options.enabled;
        this.memoryOffSources = options.memoryOffSources;
        this.sessionId = options.sessionId;
        this.projectRoot = options.projectRoot;
        this.producer = options.producer ?? DEFAULT_PRODUCER;
        this.tokens = options.tokens ?? new TokenCache();
        this.defaultDeadlineMs = options.defaultDeadlineMs ?? DEFAULT_DEADLINE_MS;
        this.clock = options.clock;
        this.options = { ...options, tokens: this.tokens };
    }

    /** What turned memory off, where the plugin reads it as off. */
    get memoryOffCause(): string | undefined {
        return this.enabled ? undefined : memoryOffCause(this.memoryOffSources);
    }

    /**
     * The client for the list that a user asks for, and for the memory that a mark's question shows. Where the plugin reads
     * memory as off, its reads go out and carry `user_list`, by which the daemon serves them there; every call that is
     * neither such a read nor one of the marks still ends at the gate. No tool of a model and nothing that feeds one may
     * take it.
     */
    forUserList(): KernelClient {
        return this.enabled ? this : new KernelClient({ ...this.options, userList: true });
    }

    private wireBody(method: string, fields: Record<string, unknown>): Record<string, unknown> {
        return {
            method,
            session_id: this.sessionId,
            project_root: this.projectRoot,
            ...fields,
        };
    }

    /** An invalid budget is the caller's input, so it answers `invalid_input` rather than letting `Deadline.start`'s `RangeError` escape into the tool. */
    private deadline(options: CallOptions): Deadline | NonAvailableState {
        const timeoutMs = options.deadlineMs ?? this.defaultDeadlineMs;
        if (!Number.isFinite(timeoutMs) || timeoutMs < 0) {
            return nonAvailable(invalid("invalid_input"));
        }
        return Deadline.start(timeoutMs, this.clock);
    }

    /** Preconditions every call shares, checked before any transport work. */
    private gate({ signal, ifOff }: InvokeOptions): NonAvailableState | null {
        if (!this.enabled && !ifOff) return nonAvailable(disabled(this.memoryOffSources));
        if (signal?.aborted) return nonAvailable(cancelled());
        if (!this.transport.connectionFileExists()) {
            return nonAvailable(unavailable("daemon_absent"));
        }
        return null;
    }

    private async invoke(
        method: string,
        bodyFor: () => Record<string, unknown>,
        options: InvokeOptions,
    ): Promise<Invoked> {
        const gated = this.gate(options);
        if (gated) return { ok: false, state: gated };
        const { held } = this.options;
        let rebound = false;
        let reissued = false;
        // After a mutating call's ambiguous send, every later failure exit stays `outcome_unknown`: a reissue that is never sent, an unbound route, or a transport error cannot resolve whether the first attempt committed, and any definitive-looking failure invites a retry under a fresh identity.
        const failed = (state: MemoryState): Invoked => ({
            ok: false,
            state:
                reissued && options.mutating
                    ? nonAvailable(unavailable("outcome_unknown"))
                    : nonAvailable(state),
        });
        const absent = (): Invoked => failed(unavailable("daemon_absent"));
        // The identity is read once, so every attempt — the first send, a reissue, a rebound route — carries the identity the call began under; a transport whose connection moved refuses it instead of delivering another daemon's tokens.
        const connectionIdentity = this.transport.connectionIdentity?.();
        // The caller's signal or the deadline ended the attempt. After a reissued unknown outcome on a write, or when the interrupted attempt itself threw one, the request may still be applied; a definitive cancellation or a passed deadline would invite a retry under a fresh identity. The signal is asked first, so an abort reads as one with the deadline over too.
        const interrupted = (unknownOutcome = false): Invoked => ({
            ok: false,
            state:
                (unknownOutcome || reissued) && options.mutating
                    ? nonAvailable(unavailable("outcome_unknown"))
                    : nonAvailable(
                          options.signal?.aborted ? cancelled() : unavailable("deadline_passed"),
                      ),
        });
        const bounds = (): Pick<KernelTransportCall, "signal" | "timeoutMs"> => ({
            ...(options.signal ? { signal: options.signal } : {}),
            timeoutMs: Math.max(1, options.deadline.remainingMs()),
        });
        // As where the transport refuses a moved identity. It sends over no other connection than `connectionIdentity`, so nothing of a held client goes out over another one.
        if (held?.route && connectionIdentity !== held.route.connection)
            return failed(unavailable("snapshot_diverged"));
        for (;;) {
            if (options.deadline.isExpired()) return interrupted();
            try {
                let served: string | undefined;
                const raw = await this.transport.call({
                    sessionId: this.sessionId,
                    projectRoot: this.projectRoot,
                    method,
                    body: bodyFor(),
                    ...bounds(),
                    ...(connectionIdentity === undefined ? {} : { connectionIdentity }),
                    expectedPerson: options.expectedPerson,
                    onServed: (route) => {
                        served = route;
                    },
                });
                if (held && (!served || served !== held.route?.reader)) throw held.changed;
                return {
                    ok: true,
                    raw,
                    reissued,
                    ...(connectionIdentity === undefined ? {} : { connectionIdentity }),
                };
            } catch (error) {
                if (held && error === held.changed) throw error;
                // A refused identity means that the tokens this body carried belong to a daemon that is gone, or that the route has another reader; they are dropped before any exit, including a cancellation, so the caller's next body is not built from them.
                const identityChanged = error instanceof ConnectionIdentityChangedError;
                if (identityChanged) this.tokens.dropProject(this.projectRoot);
                // An `outcome_unknown` thrown from a write while cancellation or the deadline fires must keep its classification: the daemon may have committed, and reporting an ordinary cancellation would claim a definitively unapplied request. The host's own `cancelled` says no more of a write.
                const isWriteEndedByHost =
                    options.mutating === true &&
                    isHostCallError(error) &&
                    error.kind === "terminal" &&
                    error.code === CANCELLED_CODE;
                const unknownOutcome =
                    isWriteEndedByHost ||
                    (isHostCallError(error) && error.kind === "outcome_unknown");
                // What the daemon said, or the check of it ahead of the send, holds also where it came as the time ended.
                const refusal = startRefusalOf(error);
                const isConclusive =
                    refusal !== undefined ||
                    error instanceof StoreLifecycleError ||
                    (isHostCallError(error) && error.kind === "terminal");
                if (options.signal?.aborted) return interrupted(unknownOutcome);
                // The transport's timer can end a wait ahead of the send a moment before this clock reads the end.
                const code = errorCodeOf(error);
                const earlyMs = code === WAIT_EXPIRED_CODE ? WAIT_EXPIRED_EARLY_MS : 0;
                if (options.deadline.remainingMs() <= earlyMs && !isConclusive) {
                    // The transport says `session_closed` in the place of the host's `cancelled`, so a write that ends so can have been sent.
                    const isClosed = code === "session_closed" && !isHostCallError(error);
                    return interrupted(unknownOutcome || isClosed);
                }
                if (identityChanged) return failed(unavailable("snapshot_diverged"));
                // Whoever cancelled it wants no second send.
                if (isWriteEndedByHost) return interrupted(true);
                if (isHostCallError(error)) {
                    if (error.kind === "not_sent") return absent();
                    if (error.kind === "outcome_unknown") {
                        if (options.reissuable && !reissued) {
                            reissued = true;
                            continue;
                        }
                        return options.mutating
                            ? { ok: false, state: nonAvailable(unavailable("outcome_unknown")) }
                            : absent();
                    }
                    if (error.code === "route_unbound") {
                        if (rebound) return absent();
                        if (options.deadline.isExpired()) return interrupted();
                        rebound = true;
                        try {
                            await this.transport.ensureRoute({
                                sessionId: this.sessionId,
                                projectRoot: this.projectRoot,
                                ...bounds(),
                            });
                        } catch {
                            // A rebind cut short by the caller or the budget is an interruption; any other failure leaves the route unbound and the daemon unreachable.
                            if (options.signal?.aborted || options.deadline.isExpired()) {
                                return interrupted();
                            }
                            return absent();
                        }
                        continue;
                    }
                    if (isUnknownMethod(error.code)) {
                        return failed(invalid("unrecognized_state"));
                    }
                    if (error.code === INVALID_PARAMS_CODE) {
                        return failed(invalid("invalid_input"));
                    }
                    return failed(this.internal(method, error));
                }
                if (refusal) return failed({ kind: "unavailable", ...refusal });
                if (isDaemonAbsent(error)) return absent();
                if (error instanceof StoreLifecycleError) return failed(unavailable(error.reason));
                if (error instanceof LaneFullError) {
                    return failed(this.logged(unavailable("lane_full"), method, error));
                }
                return failed(this.internal(method, error));
            }
        }
    }

    private async call<P>(
        method: string,
        bodyFor: () => Record<string, unknown>,
        options: InvokeOptions,
        parse: (raw: unknown) => Parsed<P>,
    ): Promise<{ result: KernelResult<P>; connectionIdentity?: string }> {
        const invoked = await this.invoke(method, bodyFor, options);
        if (!invoked.ok) return { result: { state: invoked.state } };
        const identity =
            invoked.connectionIdentity === undefined
                ? {}
                : { connectionIdentity: invoked.connectionIdentity };
        const parsed = parse(invoked.raw);
        if (parsed.state.kind !== "available" || parsed.payload === null) {
            // A daemon-produced negative state is taken as proof that a mutating request was not applied, but for four answers where a definitive-looking error would invite a fresh-identity retry. An undecodable response proves nothing: the commit may have succeeded and only its receipt was lost to a malformed payload. An `admission_policy` behind a reissue proves nothing of the first send: a route whose memory is off refuses ahead of the receipt lookup, and so does one with a transient result that waits (`unsupported_retention`). Nor does an `operation_key_reused` behind a reissue, which sends the same digest: it says that the key is used, as where the first send was applied and its memory erased since. An `unavailable` behind a reissue is still returned as it came, though a store that is not open looked for no receipt either.
            const undecodable =
                (parsed.state.kind === "invalid" && parsed.state.reason === "unrecognized_state") ||
                (parsed.state.kind === "available" && parsed.payload === null);
            const refusedBehindReissue =
                invoked.reissued &&
                parsed.state.kind === "invalid" &&
                (parsed.state.reason === "admission_policy" ||
                    parsed.state.reason === "unsupported_retention" ||
                    parsed.state.reason === "operation_key_reused");
            if ((undecodable || refusedBehindReissue) && options.mutating) {
                return { result: { state: nonAvailable(unavailable("outcome_unknown")) } };
            }
            return { result: { state: nonAvailable(parsed.state) }, ...identity };
        }
        return { result: { state: parsed.state, ...parsed.payload }, ...identity };
    }

    private async readAt(
        args: ReadArgs,
        asOf: number | null,
        deadline: Deadline,
    ): Promise<ReadResult> {
        const body = this.wireBody("kernel.read", {
            surface: args.surface,
            as_of: asOf,
            gated: args.gated ?? false,
            ...(args.blockRoom ? { block_room: true } : {}),
            ...(this.options.userList ? { user_list: true } : {}),
            ...(args.objectIds === undefined ? {} : { object_ids: [...args.objectIds] }),
            ...(args.before === undefined
                ? {}
                : {
                      before: {
                          created_commit_seq: args.before.createdCommitSeq,
                          object_id: args.before.objectId,
                      },
                  }),
        });
        const { result, connectionIdentity } = await this.call(
            "kernel.read",
            () => body,
            // Reads have no side effects, so an ambiguous transport outcome reissues once instead of answering daemon_absent for a transient drop.
            { signal: args.signal, deadline, reissuable: true, ifOff: this.options.userList },
            parseReadResponse,
        );
        if (this.enabled && isAvailable(result) && args.cacheTokens !== false) {
            this.tokens.remember(
                this.projectRoot,
                result.rows,
                result.known_as_of,
                connectionIdentity,
            );
        }
        return result;
    }

    /**
     * A read that diverges drops the project's tokens and reads the tip once; a second divergence surfaces as-is. A
     * read with a cursor is not sent again: its cursor is a position in the snapshot that diverged, so whoever reads the
     * pages stops there or begins at the first one.
     */
    async read(args: ReadArgs): Promise<ReadResult> {
        if (args.objectIds !== undefined && args.objectIds.length > MAX_READ_OBJECT_IDS) {
            return { state: nonAvailable(invalid("invalid_input")) };
        }
        const deadline = this.deadline(args);
        if (!(deadline instanceof Deadline)) return { state: deadline };
        const first = await this.readAt(args, args.asOf ?? null, deadline);
        if (!isSnapshotDiverged(first.state)) return first;
        this.tokens.dropProject(this.projectRoot);
        if (args.before !== undefined) return first;
        return await this.readAt(args, null, deadline);
    }

    /**
     * The daemon connection the next call would send on, and the name that it would send under; a change between two
     * calls means that a different daemon, or the same one for a different reader, may have answered them. Where the plugin
     * reads memory as off, only the client of the user's list has one, since asking the shared transport takes one of its
     * places; a mark goes out with an identity that its own call reads.
     */
    connectionIdentity(): string | undefined {
        if (!this.enabled && !this.options.userList) return undefined;
        const connection = this.transport.connectionIdentity?.();
        const person = this.person();
        return person === undefined ? connection : `${connection} ${person.name}`;
    }

    /** The person whose name this session's route was opened with; without a route, the one whom the next route names. `undefined` where that is nobody. */
    person(): NamedPerson | undefined {
        return this.transport.personOf?.(this.sessionId, this.projectRoot);
    }

    /** What the session's requests to `root` are answered over now. The connection is asked first, which lets go of one that has ended and of its routes. `undefined` where the plugin reads memory as off, and where the transport tells no route. */
    routeNow(root: string): HeldRoute | undefined {
        if (!this.enabled) return undefined;
        const connection = this.transport.connectionIdentity?.();
        const reader = this.transport.routeOf?.(this.sessionId, root);
        return reader === undefined ? undefined : { connection, reader };
    }

    /** This client, which sends nothing over another connection than that of `route` and answers `snapshot_diverged` there, and which throws `changed` in the place of an answer for another reader and of one whose route the transport does not tell. */
    heldTo(route: HeldRoute | undefined, changed: Error): KernelClient {
        return new KernelClient({ ...this.options, held: { route, changed } });
    }

    /** A budget on this client's clock, for calls that share it. */
    startDeadline(timeoutMs: number): Deadline {
        return Deadline.start(timeoutMs, this.clock);
    }

    /** Which of `objectIds`, 1 to 64, the daemon holds as marked stale, and which as disputed. A read's row says that it is labeled and not why. The answer is the tip's, also for rows read at an older snapshot: a mark made since is the person's later word, and it counts for each id asked about. */
    async staleMarks(
        args: CallOptions & { objectIds: readonly string[] },
    ): Promise<KernelResult<{ stale: string[]; disputed: string[] }>> {
        return await this.chain(args, parseStaleMarks);
    }

    /** The tip's own-head cautions and unread ids for contest excerpts, in 2 s at most where the caller names no deadline. */
    async contestMarks(
        args: CallOptions & { objectIds: readonly string[] },
    ): Promise<KernelResult<{ marked: string[]; unread: string[] }>> {
        return await this.chain(
            { ...args, deadlineMs: args.deadlineMs ?? 2_000 },
            parseContestMarks,
        );
    }

    /** One `retrieval.query` ranking within the call's deadline. Each attempt floors the remaining monotonic budget to whole milliseconds for `remaining_ms`, which the daemon decodes as a `u64`. A ranking has no side effects, so an ambiguous transport outcome reissues once. */
    async query(args: QueryArgs): Promise<QueryResult> {
        const deadline = this.deadline(args);
        if (!(deadline instanceof Deadline)) return { state: deadline };
        const { result } = await this.call(
            "retrieval.query",
            () =>
                this.wireBody("retrieval.query", {
                    query: args.query,
                    remaining_ms: Math.max(1, Math.floor(deadline.remainingMs())),
                    destination: args.destination,
                }),
            { signal: args.signal, deadline, reissuable: true },
            parseQueryResponse,
        );
        return result;
    }

    /** One `review.candidates` page of a decision's contradiction candidates. A read has no side effects, so an ambiguous transport outcome reissues once. */
    async candidates(args: CandidatesArgs): Promise<CandidatesResult> {
        const deadline = this.deadline(args);
        if (!(deadline instanceof Deadline)) return { state: deadline };
        const { result } = await this.call(
            "review.candidates",
            () =>
                this.wireBody("review.candidates", {
                    decision_object_id: args.decisionObjectId,
                    after: args.after ?? null,
                    ...(args.limit === undefined ? {} : { limit: args.limit }),
                }),
            { signal: args.signal, deadline, reissuable: true },
            parseCandidatesResponse,
        );
        // A page's next is the cursor after a stored row past the one asked for, so a next equal to after names no progress.
        if (
            isAvailable(result) &&
            result.kind === "page" &&
            result.next !== null &&
            result.next === (args.after ?? null)
        ) {
            return { state: nonAvailable(invalid("unrecognized_state")) };
        }
        return result;
    }

    private commitBody(
        args: CommitArgs,
        tokens: MutationToken[],
        deadline: Deadline,
        preview = false,
    ): Record<string, unknown> {
        const producer = args.producer ?? this.producer;
        const sourceKind = args.sourceKind ?? "assistant";
        const requestDigest =
            args.requestDigest ??
            deriveRequestDigest({
                operations: args.operations,
                sourceKind,
                assertedSourceClass: args.assertedSourceClass,
                assertedTaintClass: args.assertedTaintClass,
            });
        const operationKey = deriveOperationKey({
            producer,
            actor: args.actor,
            operationId: args.operationId,
        });
        return this.wireBody("kernel.commit", {
            intent: {
                producer,
                operation_key: operationKey,
                request_digest: requestDigest,
                actor: args.actor,
                cause: args.cause,
            },
            tokens,
            operations: args.operations,
            source_kind: sourceKind,
            ...(preview ? { preview: true } : {}),
            ...(args.assertedSourceClass === undefined
                ? {}
                : { asserted_source_class: args.assertedSourceClass }),
            ...(args.assertedTaintClass === undefined
                ? {}
                : { asserted_taint_class: args.assertedTaintClass }),
            // `deadline_ms` covers the daemon's blocking queue and pre-write lock waits, not an admitted write.
            // Send the caller's remaining time after any refresh, earlier attempt, or reissue.
            ...(args.deadlineMs === undefined
                ? {}
                : { deadline_ms: Math.max(1, Math.floor(deadline.remainingMs())) }),
        });
    }

    /** Tokens the commit needs: one per object an operation replaces or retires. */
    private targetIds(operations: readonly CommitOperation[]): string[] {
        const ids = new Set<string>();
        for (const operation of operations.filter(Boolean)) {
            if (operation.op === "supersede_decision") ids.add(operation.replaced_object_id);
            if (operation.op === "retire_decision") ids.add(operation.object_id);
        }
        return [...ids];
    }

    private collectTokens(args: CommitArgs): { tokens: MutationToken[]; missing: string[] } {
        if (args.tokens !== undefined) return { tokens: [...args.tokens], missing: [] };
        // Reads name the transport's current identity so the store drops tokens minted under a previous connection before they can enter this body.
        const connectionIdentity = this.transport.connectionIdentity?.();
        const tokens: MutationToken[] = [];
        const missing: string[] = [];
        for (const objectId of this.targetIds(args.operations)) {
            const cached = this.tokens.get(this.projectRoot, objectId, connectionIdentity);
            if (cached) tokens.push(cached);
            else missing.push(objectId);
        }
        return { tokens, missing };
    }

    private readTargets(
        objectIds: readonly string[],
        args: CallOptions,
        deadline: Deadline,
    ): Promise<ReadResult> {
        return this.readAt(
            { surface: "explicit_search", gated: false, signal: args.signal, objectIds },
            null,
            deadline,
        );
    }

    /**
     * A filtered read bypasses the daemon's newest-rows cap but remains subject to its byte budget, which keeps a newest-first prefix; so an id absent from a truncated batch is re-read alone before it is judged, since the daemon serves a page's first row whatever it weighs.
     * Returns the first non-available state, or `null` once every id has been read to a complete snapshot.
     */
    private async refreshTokens(
        ids: readonly string[],
        args: CallOptions,
        deadline: Deadline,
    ): Promise<NonAvailableState | null> {
        for (let start = 0; start < ids.length; start += MAX_READ_OBJECT_IDS) {
            const batch = ids.slice(start, start + MAX_READ_OBJECT_IDS);
            const read = await this.readTargets(batch, args, deadline);
            if (!isAvailable(read)) return read.state;
            if (!read.truncated) continue;
            for (const id of batch) {
                if (this.tokens.get(this.projectRoot, id)) continue;
                const single =
                    batch.length === 1 ? read : await this.readTargets([id], args, deadline);
                if (!isAvailable(single)) return single.state;
                // A one-object filter cannot exceed the byte budget, so a truncated empty reply is a daemon contract violation, not proof of retraction.
                if (single.truncated && single.rows.length === 0) {
                    const error = new Error("one object alone did not fit an answer");
                    return nonAvailable(this.internal("kernel.read", error));
                }
            }
        }
        return null;
    }

    /**
     * A target still absent after a complete refresh read on one connection is not live in this project's scope (retired, hidden, or foreign), so the envelope is never sent: the daemon checks only the tokens it receives and would otherwise mutate the object unfenced.
     * A connection that changed behind the refresh drops its tokens too, so nothing is known of the target then: `snapshot_diverged`, and `commit` reads once more.
     */
    private async commitOnce(args: CommitArgs, deadline: Deadline): Promise<CommitResult> {
        const ifOff = isMarkIfOff(args.operations);
        if (!this.enabled && !ifOff)
            return { state: nonAvailable(disabled(this.memoryOffSources)) };
        const connection = this.connectionIdentity();
        let { tokens, missing } = this.collectTokens(args);
        if (missing.length > 0) {
            const failure = await this.refreshTokens(missing, args, deadline);
            if (failure) return { state: failure };
            if (this.connectionIdentity() !== connection) {
                return { state: nonAvailable(unavailable("snapshot_diverged")) };
            }
            ({ tokens, missing } = this.collectTokens(args));
            if (missing.length > 0) return { state: nonAvailable(conflict("retracted")) };
        }
        const { result, connectionIdentity } = await this.call(
            "kernel.commit",
            () => this.commitBody(args, tokens, deadline),
            { ...args, deadline, reissuable: true, mutating: true, ifOff },
            parseCommitResponse,
        );
        if (this.enabled && isAvailable(result) && args.cacheTokens !== false) {
            this.tokens.rememberTokens(
                this.projectRoot,
                result.tokens,
                result.known_as_of,
                connectionIdentity,
            );
        }
        return result;
    }

    /**
     * One idempotent envelope. A target without a cached token triggers one ungated `explicit_search` read first; `snapshot_diverged` drops the project's tokens and reruns the read-then-commit once.
     * Caller-supplied tokens are sent verbatim, so their divergence is returned as-is: no re-read can change them, and a second identical send could only replace the definitive state with an ambiguous transport outcome.
     */
    async commit(input: CommitArgs): Promise<CommitResult> {
        // Every attempt of one call must send the identity and digest of the first: a reissue or divergence retry that read a caller-mutated argument object would leave as a second operation. The operations are cloned through JSON, which is the form the wire and the digest both see.
        const args: CommitArgs = {
            ...input,
            operations: JSON.parse(JSON.stringify(input.operations)) as CommitOperation[],
            ...(input.tokens === undefined
                ? {}
                : { tokens: input.tokens.map((token) => ({ ...token })) }),
            ...(input.expectedPerson && { expectedPerson: { ...input.expectedPerson } }),
        };
        // The key fields are hashed under the separator; a field carrying it is refused here so the derivation's `RangeError` never escapes into the tool.
        const producer = args.producer ?? this.producer;
        if (![producer, args.actor].every(isSeparatorFree)) {
            return { state: nonAvailable(invalid("invalid_input")) };
        }
        // The daemon refuses an envelope over its limits before any kernel work; refusing here spares the refresh reads that would otherwise spend the budget on a doomed envelope.
        if (
            args.operations.length > MAX_COMMIT_OPERATIONS ||
            (args.tokens?.length ?? 0) > MAX_COMMIT_TOKENS
        ) {
            return { state: nonAvailable(invalid("invalid_input")) };
        }
        const deadline = this.deadline(args);
        if (!(deadline instanceof Deadline)) return { state: deadline };
        const first = await this.commitOnce(args, deadline);
        if (!isSnapshotDiverged(first.state) || args.tokens !== undefined) return first;
        this.tokens.dropProject(this.projectRoot);
        const retried = await this.commitOnce(args, deadline);
        if (isSnapshotDiverged(retried.state)) this.tokens.dropProject(this.projectRoot);
        return retried;
    }

    private async previewOnce(args: PreviewArgs, deadline: Deadline): Promise<PreviewResult> {
        const ifOff = isMarkIfOff(args.operations);
        const { result } = await this.call(
            "kernel.commit",
            () => this.commitBody(args, [], deadline, true),
            // A preview writes nothing, so an ambiguous transport outcome reissues once, as a read does.
            { signal: args.signal, deadline, reissuable: true, ifOff },
            parsePreviewResponse,
        );
        return result;
    }

    /**
     * Judges disposition operations at the tip without writing: the reply
     * carries each surface's verdict before and after, and whether any surface
     * serving the object would change. No receipt is created, so the same
     * identity is still free for `commit`.
     *
     * Previews carry no tokens or `as_of`, so after a connection identity refusal the same body is sent once more against the new connection, as a diverged read re-reads the tip.
     */
    async previewDispositions(input: PreviewArgs): Promise<PreviewResult> {
        const args: PreviewArgs = {
            ...input,
            operations: JSON.parse(JSON.stringify(input.operations)) as DispositionOperation[],
        };
        const producer = args.producer ?? this.producer;
        if (![producer, args.actor].every(isSeparatorFree)) {
            return { state: nonAvailable(invalid("invalid_input")) };
        }
        if (args.operations.length > MAX_COMMIT_OPERATIONS) {
            return { state: nonAvailable(invalid("invalid_input")) };
        }
        const deadline = this.deadline(args);
        if (!(deadline instanceof Deadline)) return { state: deadline };
        const first = await this.previewOnce(args, deadline);
        if (!isSnapshotDiverged(first.state)) return first;
        return await this.previewOnce(args, deadline);
    }

    create(spec: DecisionSpecInput, args: MutationArgs): Promise<CommitResult> {
        return this.commit({ ...args, operations: [{ op: "insert_decision", spec }] });
    }

    revise(objectId: string, spec: DecisionSpecInput, args: MutationArgs): Promise<CommitResult> {
        return this.commit({
            ...args,
            operations: [{ op: "supersede_decision", replaced_object_id: objectId, spec }],
        });
    }

    /** Every merged object is superseded by the one survivor inside one envelope. */
    merge(
        objectIds: readonly string[],
        survivorSpec: DecisionSpecInput,
        args: MutationArgs,
    ): Promise<CommitResult> {
        return this.commit({
            ...args,
            operations: objectIds.map((objectId) => ({
                op: "supersede_decision" as const,
                replaced_object_id: objectId,
                spec: survivorSpec,
            })),
        });
    }

    archive(objectId: string, args: MutationArgs): Promise<CommitResult> {
        return this.commit({
            ...args,
            operations: [{ op: "retire_decision", object_id: objectId }],
        });
    }

    /** The newest version of each of `objectIds`, 1 to 64, that has a live one; an id that no correction replaced is its own. The daemon tells one that a surface hides as it tells a served one, so a caller names a head only where its own read serves it. */
    async chainHeads(
        args: CallOptions & { objectIds: readonly string[] },
    ): Promise<KernelResult<{ heads: ReadonlyMap<string, string> }>> {
        return await this.chain(args, parseChainHeads);
    }

    /** As `chainHeads`, and with the heads that do not live, for a caller that tells a retired id from one that nothing resolves. */
    async chainEnds(
        args: CallOptions & { objectIds: readonly string[] },
    ): Promise<KernelResult<{ ends: ChainEnds }>> {
        return await this.chain(args, parseChainEnds);
    }

    /** One `kernel.chain` call for `objectIds`. A lookup has no side effects, so an ambiguous transport outcome reissues once. */
    private async chain<P>(
        args: CallOptions & { objectIds: readonly string[] },
        parse: (raw: unknown, ids: readonly string[]) => Parsed<P>,
    ): Promise<KernelResult<P>> {
        const deadline = this.deadline(args);
        if (!(deadline instanceof Deadline)) return { state: deadline };
        const { result } = await this.call(
            "kernel.chain",
            () => this.wireBody("kernel.chain", { ids: args.objectIds }),
            { signal: args.signal, deadline, reissuable: true },
            (raw) => parse(raw, args.objectIds),
        );
        return result;
    }
}
