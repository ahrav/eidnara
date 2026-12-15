import { realpathSync } from "node:fs";
import hostRelease from "../../../../../release/host-release.json";
import productionInputs from "../../../../../release/production-inputs.lock.json";
import { getDataDir } from "../../shared/data-path";
import { getHarness } from "../../shared/harness";
import {
    AdmissionClass,
    AwsSourceError,
    type AwsSourceSelection,
    armExpiryTimer,
    type BindIdentity,
    captureAwsSource,
    DAEMON_GENERATION_CHANGED_CODE,
    Deadline,
    evictProcessHostClient,
    HostCallError,
    type HostClient,
    type HostClientOptions,
    isConsumerReconnectTransient,
    isHostCallError,
    isRetryableRouteOpenCode,
    MODEL_EXECUTION_CREDENTIAL_NAMES,
    MODEL_EXECUTION_CREDENTIAL_VALUE_CAP_BYTES,
    Priority,
    processAwsSource,
    processHostClient,
    type RouteHandle,
    type RouteTarget,
    SocketClosedError,
    SocketTimeoutError,
    StaleRouteHandleError,
    sameDaemonId,
    sourceBinding,
    sourceClaimVersion,
} from "../../shared/host-client";
import { isUnconfirmedCommitTerminal, SESSION_CLOSED_CODE } from "../../shared/host-client/errors";
import {
    type ConnectionOrigin,
    createManagedLifecyclePolicy,
    type NativeStartupEnvelope,
    resolveConnectionOrigin,
    type StorageReadiness,
    WaiterDetachedError,
} from "../../shared/host-lifecycle";
import { defaultConnectionFilePath } from "../../shared/host-lifecycle/paths";
import { isRecord } from "../../shared/record-type-guard";
import type { ModuleMethod } from "./module-wire";
import type { RustModeModuleClient } from "./transform-session-client";

const DEFAULT_MODULE_ID = "context";
const CONNECT_BACKOFF_INITIAL_MS = 1_000;
const CONNECT_BACKOFF_MAX_MS = 30_000;
const HANDSHAKE_TIMEOUT_MS = 2_000;
const MODULE_SEND_TIMEOUT_MS = 15_000;
export const TRANSFORM_SEND_TIMEOUT_MS = 5_000;
/** Consumers use this deadline for the module's exported `history_summarizer::MAX_WRAPUP_REQUEST_BUDGET`. */
export const MAX_WRAPUP_REQUEST_BUDGET_MS = 3_800_000;
const SERIAL_LANE_MAX_WAITERS = 16;
const MAX_ROUTE_OPENINGS = 64;
const MAX_OWNED_ROUTES = 1_024;
const MAX_FOREIGN_RETIREMENT_PROBES = 4;
const SERIAL_LANE_MAX_WAITERS_PER_SESSION = 8;
const SERIAL_LANE_MIN_REMAINING_MS = 25;
const CANONICAL_ROOT_CACHE_MAX_ENTRIES = 256;
const ROUTE_OPEN_RETRY_BASE_MS = 100;
const ROUTE_OPEN_RETRY_CAP_MS = 2_000;

function getDefaultConnectionFile(): string {
    // Dial the lifecycle resolver's path exactly; otherwise a ready demand can target a different daemon. Use application storage only when no lifecycle root resolves.
    return defaultConnectionFilePath(getDataDir());
}

export interface ManagedDemandResult {
    ok: boolean;
    reason: string;
    storage: StorageReadiness | null;
    authenticatedDaemonId?: Uint8Array;
}

export type ManagedDemandStart = (request: {
    origin: ConnectionOrigin;
    capability: "context" | "local_embeddings";
    signal?: AbortSignal;
    deadlineMs?: number;
    startupEnvelope?: NativeStartupEnvelope;
}) => Promise<ManagedDemandResult>;

export interface HostModuleTransportOptions {
    connectionFile?: string;
    moduleId?: string;
    requestTimeoutMs?: number;
    demandStart?: ManagedDemandStart;
}

export interface LazyManagedDemandStartOptions {
    declaringModuleUrl: string;
    parentPackageName: string;
    /** Receives the reason, remediation, and shared attempt of every refused start. */
    onRefusal?: (reason: string, remediation: string | null, attempt?: object) => void;
}

let configuredManagedDemandStart: ManagedDemandStart | undefined;

function snapshotCredentialSource(
    env: Record<string, string | undefined>,
): Readonly<Record<string, string | undefined>> {
    const snapshot: Record<string, string | undefined> = {};
    for (const name of MODEL_EXECUTION_CREDENTIAL_NAMES) snapshot[name] = env[name];
    return Object.freeze(snapshot);
}

/**
 * The owner's AWS source for a managed route, failing as `harness_unavailable`, the same
 * refusal the lifecycle policy answers for an inadmissible selector at startup.
 */
function managedAwsSource(env: Record<string, string | undefined>): AwsSourceSelection {
    try {
        return env === process.env ? processAwsSource() : captureAwsSource(env);
    } catch (error) {
        if (!(error instanceof AwsSourceError)) throw error;
        throw Object.assign(new Error(`managed AWS source is inadmissible: ${error.message}`), {
            code: "harness_unavailable",
            cause: error,
        });
    }
}

/**
 * The owner source is selected once per process, so a route's version and its claims derive from
 * that capture whichever credential snapshot `env` carries.
 */
export function managedCredentialSourceVersion(env: Record<string, string | undefined>): string {
    const harness = getHarness();
    return harness === "opencode" || harness === "pi"
        ? sourceClaimVersion(harness, env, managedAwsSource(process.env))
        : "";
}

interface HarnessClosure {
    readonly manifest_sha256: string;
    readonly source_roots: readonly string[];
    readonly platforms: readonly string[];
    readonly anchors: Readonly<
        Record<
            string,
            {
                readonly from: "executable" | "interpreter" | "entrypoint";
                readonly source_path: string;
            }
        >
    >;
}

/** The harnesses the lock qualifies a closure for; `lockedHarnessClosure` reads the lock by these names. */
const CLOSURE_HARNESSES = ["opencode", "pi"] as const;
type ClosureHarness = (typeof CLOSURE_HARNESSES)[number];

/**
 * The lock's closure entry carries the digest the daemon pins, the source
 * roots, the platforms, and one anchor per root naming which process path
 * (executable, interpreter, or entrypoint) resolves that root and the
 * path the anchor file has inside it.
 */
function lockedHarnessClosure(harness: ClosureHarness): HarnessClosure {
    const closure = productionInputs.harnesses[harness].closure;
    const anchors: Record<string, HarnessClosure["anchors"][string]> = {};
    for (const [root, anchor] of Object.entries(closure.anchors)) {
        if (
            anchor.from !== "executable" &&
            anchor.from !== "interpreter" &&
            anchor.from !== "entrypoint"
        ) {
            throw new Error(`locked closure anchor for ${harness}/${root} names an unknown source`);
        }
        anchors[root] = { from: anchor.from, source_path: anchor.source_path };
    }
    return {
        manifest_sha256: closure.sha256,
        source_roots: closure.source_roots,
        platforms: closure.platforms,
        anchors,
    };
}

/**
 * The harness a parent package declares for its closure. Only a package the
 * release contract names as a parent may carry a closure; the CLI is a parent
 * with no harness closure of its own.
 */
export function harnessForParentPackage(parentPackageName: string): ClosureHarness | null {
    const parents: readonly string[] = hostRelease.packages.parents;
    if (!parents.includes(parentPackageName)) {
        throw new Error(
            `${parentPackageName} is not a parent package the release contract names: ${parents.join(", ")}`,
        );
    }
    for (const harness of CLOSURE_HARNESSES) {
        if (parentPackageName.endsWith(`/${harness}`)) return harness;
    }
    return null;
}

function closureCandidate(
    closure: HarnessClosure,
    executable: string,
    entrypoint: string | undefined,
    resolvePath: (path: string) => string,
): { manifest_sha256: string; source_roots: Record<string, string> } | undefined {
    const platform =
        process.platform === "linux" && process.arch === "x64" ? "linux-x64-gnu" : undefined;
    if (platform === undefined || !closure.platforms.includes(platform)) {
        return undefined;
    }
    const sourceRoots: Record<string, string> = {};
    for (const root of closure.source_roots) {
        const anchor = closure.anchors[root];
        if (anchor === undefined) return undefined;
        const unresolved = anchor.from === "entrypoint" ? entrypoint : executable;
        if (unresolved === undefined || !unresolved.startsWith("/")) {
            return undefined;
        }
        let actual: string;
        try {
            actual = resolvePath(unresolved);
        } catch {
            return undefined;
        }
        const suffix = `/${anchor.source_path}`;
        if (!actual.endsWith(suffix)) return undefined;
        sourceRoots[root] = actual.slice(0, -suffix.length) || "/";
    }
    return {
        manifest_sha256: closure.manifest_sha256,
        source_roots: sourceRoots,
    };
}

export function buildManagedStartupEnvelope(
    parentPackageName: string,
    env: Record<string, string | undefined> = process.env,
    executable: string = process.execPath,
    entrypoint: string | undefined = process.argv[1],
    resolvePath: (path: string) => string = realpathSync.native,
): NativeStartupEnvelope {
    const collected: Record<string, string> = {};
    for (const name of MODEL_EXECUTION_CREDENTIAL_NAMES) {
        const value = env[name];
        if (value !== undefined && value.length !== 0) collected[name] = value;
    }
    const selection = managedAwsSource(env);
    const binding = sourceBinding(selection, collected);
    for (const value of Object.values(binding.credentials ?? {})) {
        if (Buffer.byteLength(value) > MODEL_EXECUTION_CREDENTIAL_VALUE_CAP_BYTES) {
            const error = new Error("managed credential value exceeds its size cap") as Error & {
                code?: string;
            };
            error.code = "credential_value_too_large";
            throw error;
        }
    }
    const harness = harnessForParentPackage(parentPackageName);
    const candidate =
        harness === null
            ? undefined
            : closureCandidate(lockedHarnessClosure(harness), executable, entrypoint, resolvePath);
    const opencode = harness === "opencode" ? candidate : undefined;
    const pi = harness === "pi" ? candidate : undefined;
    return {
        schema: 2,
        ...(opencode === undefined ? {} : { opencode }),
        ...(pi === undefined ? {} : { pi }),
        ...binding,
    };
}

export function createLazyManagedDemandStart(
    options: LazyManagedDemandStartOptions,
): ManagedDemandStart {
    let policy: ReturnType<typeof createManagedLifecyclePolicy> | undefined;
    return async (request): Promise<ManagedDemandResult> => {
        // Start the caller deadline before synchronous policy preparation, which can block abort timers; `demandStart` rejects non-positive residuals before native startup.
        const startedAt = performance.now();
        policy ??= createManagedLifecyclePolicy({
            mode: "mutating",
            declaringModuleUrl: options.declaringModuleUrl,
            parentPackageName: options.parentPackageName,
        });
        // Envelope construction is synchronous preparation, so it is measured before the residual is taken.
        let startupEnvelope: NativeStartupEnvelope;
        try {
            startupEnvelope =
                request.startupEnvelope ?? buildManagedStartupEnvelope(options.parentPackageName);
        } catch (error) {
            const code = (error as { code?: unknown } | null)?.code;
            if (typeof code === "string") options.onRefusal?.(code, null);
            throw error;
        }
        const preparationMs = performance.now() - startedAt;
        const deadlineMs =
            request.deadlineMs === undefined ? undefined : request.deadlineMs - preparationMs;
        const outcome = await policy.demandStart({
            ...request,
            ...(deadlineMs === undefined ? {} : { deadlineMs }),
            startupEnvelope,
        });
        if (!outcome.result.ok) {
            options.onRefusal?.(
                outcome.result.reason,
                outcome.result.remediation ?? null,
                outcome.attempt,
            );
        }
        return {
            ok: outcome.result.ok,
            reason: outcome.result.reason,
            storage: outcome.storage,
            ...(outcome.authenticatedDaemonId === undefined
                ? {}
                : { authenticatedDaemonId: outcome.authenticatedDaemonId }),
        };
    };
}

export function configureManagedDemandStart(demandStart: ManagedDemandStart | undefined): void {
    configuredManagedDemandStart = demandStart;
}

function errorChainSome(
    error: unknown,
    predicate: (value: Record<string, unknown>) => boolean,
): boolean {
    let current = error;
    const seen = new Set<unknown>();
    while (isRecord(current) && !seen.has(current)) {
        seen.add(current);
        if (predicate(current)) return true;
        current = current.cause;
    }
    return false;
}

/** Recognize route errors by wire-visible shape because plugin bundles can use a different client copy.
 * */
function isStaleOrDeadRouteFailure(error: unknown): boolean {
    return errorChainSome(error, (current) => {
        const code = typeof current.code === "string" ? current.code : "";
        const name = typeof current.name === "string" ? current.name : "";
        const message = typeof current.message === "string" ? current.message : "";
        return (
            [
                "stale_route_handle",
                "route_closed",
                "unknown_channel",
                "unrecognized_channel",
            ].includes(code) ||
            name === "StaleRouteHandleError" ||
            /route handle \(\d+,\s*\d+\) is not live on the current connection/i.test(message) ||
            /\b(?:unknown|unrecognized) channel\b/i.test(message)
        );
    });
}

/** Request-local `not_sent` codes; they do not invalidate the connection or route. */
const LOCAL_NOT_SENT_CODES = new Set([
    "memory_cap",
    "ring_full",
    "pending_capacity",
    "deadline_expired",
    "aborted",
    "control_body_too_large",
    "frame_body_too_large",
    "invalid_max_stream_items",
    "route_open_withdrawn",
]);

function isConnectionFailure(error: unknown): boolean {
    if (hostCallErrorKind(error) === "terminal" || errorCodeOf(error) === "route_gone")
        return false;
    // One caller's own deadline or abort is not a connection failure. It carries ETIMEDOUT so
    // callers classifying retryability on `code` see a timeout, but treating it as a
    // connection failure would invalidate the shared connection and bump the generation,
    // which evicts the still-connecting owner's candidate — one waiter's deadline would
    // abort the connect for every waiter. The backoff path already excludes this class.
    if (error instanceof WaiterDetachedError) {
        return false;
    }
    if (
        isHostCallError(error) &&
        error.kind === "not_sent" &&
        LOCAL_NOT_SENT_CODES.has(error.code ?? "")
    ) {
        return false;
    }
    if (
        error instanceof SocketClosedError ||
        error instanceof SocketTimeoutError ||
        error instanceof StaleRouteHandleError ||
        isConsumerReconnectTransient(error) ||
        isStaleOrDeadRouteFailure(error)
    ) {
        return true;
    }
    return errorChainSome(error, (current) => {
        const code = typeof current.code === "string" ? current.code : "";
        const message = typeof current.message === "string" ? current.message : "";
        return (
            [
                "ENOENT",
                "ECONNREFUSED",
                "ECONNRESET",
                "EPIPE",
                "ETIMEDOUT",
                "request_deadline",
                "generation_retired",
                "deadline_exceeded_no_drop_observed",
                "connection_dropped",
                DAEMON_GENERATION_CHANGED_CODE,
            ].includes(code) ||
            /\bclient closed\b|\bconnection closed\b|\bclosed the connection\b/i.test(message)
        );
    });
}

/**
 * Recognize `HostCallError.kind` through the cross-bundle check, which requires an `Error` with the wire-visible name; validate `kind` at runtime because foreign bundle fields are untyped.
 */
function hostCallErrorKind(error: unknown): HostCallError["kind"] | undefined {
    if (!isHostCallError(error)) return undefined;
    const kind: unknown = error.kind;
    return kind === "not_sent" || kind === "outcome_unknown" || kind === "terminal"
        ? kind
        : undefined;
}

function errorCodeOf(error: unknown): string | undefined {
    if (isRecord(error) && typeof error.code === "string") return error.code;
    return undefined;
}

function isStaleRouteHandleFailure(error: unknown): boolean {
    if (error instanceof StaleRouteHandleError) return true;
    return (
        isRecord(error) &&
        (error.name === "StaleRouteHandleError" || error.code === "stale_route_handle")
    );
}

/** The facade answers `client_closed` when it refuses work on a closed client, before it writes any byte of the request. */
function isClosedClientRefusal(error: unknown): boolean {
    return isRecord(error) && error.name === "HostClientError" && error.code === "client_closed";
}

/** Attach a bounded cleanup ticket when caller abort can race a possible send. */
/** Rejects with the signal's reason as soon as it aborts; `operation` itself keeps running. */
function untilAborted<T>(operation: Promise<T>, signal: AbortSignal | undefined): Promise<T> {
    if (!signal) return operation;
    const abortError = (): unknown => signal.reason ?? new Error("module transport call aborted");
    if (signal.aborted) return Promise.reject(abortError());
    return new Promise<T>((resolve, reject) => {
        const onAbort = (): void => reject(abortError());
        signal.addEventListener("abort", onAbort, { once: true });
        operation.then(resolve, reject).finally(() => {
            signal.removeEventListener("abort", onAbort);
        });
    });
}

function cleanupTicketOf(error: unknown): Promise<void> | null {
    if (!isRecord(error) || error.name !== "HostCallError") return null;
    const cleanup = (error as { cleanup?: unknown }).cleanup;
    return cleanup instanceof Promise ? (cleanup as Promise<void>) : null;
}

interface CachedRoute {
    route: RouteHandle;
    generation: number;
    credentialSourceVersion?: string;
    releasePreparation?: () => void;
}

interface EnsuredRoute {
    client: HostClient;
    route: RouteHandle;
    routeKey: string;
    generation: number;
    /**
     * Capture the connection's certified identity once so concurrent invalidation cannot remove the fence between route open and body send.
     */
    expectedDaemonId?: Uint8Array;
}

/**
 * `expectedDaemonId` is absent when no lifecycle owner certifies identity, as with an explicit connection file; `null` means no demand has settled for the live connection.
 */
interface ConnectionCertification {
    expectedDaemonId?: Uint8Array;
}

/** `CertifiedConnection` pairs a client with certification validated during dialing. */
interface CertifiedConnection extends ConnectionCertification {
    client: HostClient;
}

export interface ModuleTransportGenerationChangedResult {
    transport_status: "connection_generation_changed";
    previous_generation: number;
    current_generation: number;
}

export function isModuleTransportGenerationChangedResult(
    value: unknown,
): value is ModuleTransportGenerationChangedResult {
    return (
        isRecord(value) &&
        value.transport_status === "connection_generation_changed" &&
        typeof value.previous_generation === "number" &&
        typeof value.current_generation === "number"
    );
}

interface SerialLaneWaiter {
    signal?: AbortSignal;
    deadline: Deadline;
    resolve: (release: () => void) => void;
    reject: (error: unknown) => void;
    onAbort: () => void;
    timer: ReturnType<typeof setTimeout>;
    settled: boolean;
}

interface SerialLane {
    active: boolean;
    waiters: SerialLaneWaiter[];
    /** A close advances the epoch to fence route preparation and requests from the old session. */
    closeEpoch: number;
    /** The route on which the active call may have dispatched its body. */
    dispatch?: EnsuredRoute;
}

interface OpeningRoute {
    client: HostClient;
    generation: number;
    credentialSourceVersion?: string;
    state: {
        /** `closeSession` sets `closed` during an in-flight open; the open then skips caching its route. */
        closed: boolean;
    };
    promise: Promise<EnsuredRoute>;
    settled: Promise<void>;
    join(): () => void;
}

export function isModuleCallBodyValid(method: ModuleMethod, body: unknown): boolean {
    if (!isRecord(body)) return false;
    if (method === "eidnara_note") {
        const keys = Object.keys(body);
        return keys.length === 2 && body.name === "eidnara_note" && isRecord(body.arguments);
    }
    return body.method === method;
}

export class HostModuleTransport {
    private readonly connectionFile: string;
    private readonly connectionOrigin: ConnectionOrigin;
    private readonly demandStart: ManagedDemandStart | undefined;
    private readonly moduleId: string;
    private readonly requestTimeoutMs: number;
    private client: HostClient | null = null;
    private clientCacheOptions: HostClientOptions | null = null;
    private routes = new Map<string, CachedRoute>();
    private routeOpenings = new Map<string, OpeningRoute>();
    // The teardown of each client this transport has retired, so a later failure on that client fences its lane on the same teardown.
    private readonly teardowns = new WeakMap<HostClient, Promise<void>>();
    private readonly closedRoutes = new WeakSet<RouteHandle>();
    private readonly closingSessions = new Map<string, Set<Promise<void>>>();
    private readonly unconfirmedCloses = new Map<string, Map<RouteHandle, Uint8Array>>();
    private unconfirmedRouteCount = 0;
    private retirementProbeOffset = 0;
    private pendingRetirements = 0;
    private liveOpenReservations = 0;
    private readonly closeTickets = new WeakMap<RouteHandle, Promise<void>>();

    private canonicalRootCache = new Map<string, string>();
    // `sessionLanes` preserves request order within each session while independent sessions overlap.
    // Both the aggregate and per-session counts cap queued work; active calls are not waiters.
    private sessionLanes = new Map<string, SerialLane>();
    private queuedLaneWaiters = 0;
    private wrapupSessions = new Map<string, number>();
    private nextProbeMs = 0;
    // A caller that joins the in-flight dial inherits the dial's demand certification.
    // A caller that joins the in-flight dial does not demand certification again.
    private connectionPromise: Promise<CertifiedConnection> | null = null;
    private backoffMs = CONNECT_BACKOFF_INITIAL_MS;
    /** Consecutive dials whose connection-file snapshot deadline expired since the last success. */
    private snapshotExpiries = 0;
    private connectionGeneration = 0;
    private explicitDaemonId: Uint8Array | undefined;
    /**
     * `connectionCertification` is `null` until a demand settles for the live connection.
     * An absent `expectedDaemonId` marks a passive connection with no lifecycle owner.
     * A passive connection has no lifecycle owner that can name a daemon.
     * A passive connection remains reusable because no daemon identity exists to re-check.
     */
    private connectionCertification: ConnectionCertification | null = null;
    constructor(
        connectionFileOrOptions?: string | HostModuleTransportOptions,
        moduleId = DEFAULT_MODULE_ID,
        requestTimeoutMs = MODULE_SEND_TIMEOUT_MS,
    ) {
        const options =
            typeof connectionFileOrOptions === "object"
                ? connectionFileOrOptions
                : {
                      connectionFile: connectionFileOrOptions,
                      moduleId,
                      requestTimeoutMs,
                  };
        this.connectionOrigin = resolveConnectionOrigin({ connectionFile: options.connectionFile });
        this.connectionFile = options.connectionFile ?? getDefaultConnectionFile();
        this.moduleId = options.moduleId ?? DEFAULT_MODULE_ID;
        this.requestTimeoutMs = options.requestTimeoutMs ?? MODULE_SEND_TIMEOUT_MS;
        this.demandStart = options.demandStart ?? configuredManagedDemandStart;
    }

    private deadlineError(detail: string): Error & { code?: string } {
        const error = new Error(`module transport deadline expired ${detail}`) as Error & {
            code?: string;
        };
        error.code = "ETIMEDOUT";
        return error;
    }

    private laneTimeoutError(): Error & { code?: string } {
        return this.deadlineError("while queued");
    }

    private connectionChangedError(detail: string): Error & { code?: string } {
        const error = new Error(detail) as Error & { code?: string };
        error.code = "ECONNRESET";
        return error;
    }

    private routeOpeningWithdrawn(): HostCallError {
        return new HostCallError(
            "not_sent",
            "module route opening was withdrawn",
            "route_open_withdrawn",
        );
    }

    private sessionClosedError(sessionId: string): Error & { code?: string } {
        const error = new Error(
            `module transport session ${sessionId} was closed while the call was in flight`,
        ) as Error & { code?: string };
        error.code = SESSION_CLOSED_CODE;
        return error;
    }

    private async beforeDeadline<T>(
        operation: Promise<T>,
        deadline: Deadline,
        detail: string,
        makeError: () => Error = () => this.deadlineError(detail),
    ): Promise<T> {
        // The race can abandon `operation` when the deadline fires first or the caller's catch invalidates the connection.
        // An abandoned `operation` promise can reject after the race settles.
        // `close()` can reject an abandoned `operation` promise by failing pending requests with `client closed`.
        // An unhandled rejection from an abandoned promise makes Bun print a stack to host stderr.
        // A no-op handler subscribed before the race handles post-race rejections.
        // The race still receives `operation`'s original settlement.
        // The no-op handler receives post-race rejections instead of the process-level unhandled hook.
        operation.catch(() => {});
        if (deadline.remainingMs() <= 0) throw makeError();
        let cancelTimer: (() => void) | undefined;
        try {
            return await Promise.race([
                operation,
                new Promise<T>((_resolve, reject) => {
                    // `armExpiryTimer` rejects only after `deadline.isExpired()` returns `true`.
                    // Treat a timer rejection as expiry only when `deadline.isExpired()` confirms it.
                    // An early timer rejection would allow the pre-send replay token to spend a second connect and route open.
                    cancelTimer = armExpiryTimer(deadline, () => reject(makeError()));
                }),
            ]);
        } finally {
            cancelTimer?.();
        }
    }

    private sessionCloseFence(sessionId: string): () => boolean {
        const epoch = this.sessionLanes.get(sessionId)?.closeEpoch ?? 0;
        return () => (this.sessionLanes.get(sessionId)?.closeEpoch ?? 0) !== epoch;
    }

    private cleanupLane(sessionId: string, lane: SerialLane): void {
        if (
            !lane.active &&
            lane.waiters.length === 0 &&
            this.sessionLanes.get(sessionId) === lane
        ) {
            this.sessionLanes.delete(sessionId);
        }
    }

    private laneRelease(sessionId: string, lane: SerialLane): () => void {
        let released = false;
        return () => {
            if (released) return;
            released = true;
            lane.active = false;
            delete lane.dispatch;
            this.dispatchNextLaneWaiter(sessionId, lane);
        };
    }

    private dispatchNextLaneWaiter(sessionId: string, lane: SerialLane): void {
        if (lane.active) return;
        while (lane.waiters.length > 0) {
            const waiter = lane.waiters.shift();
            if (!waiter) continue;
            this.queuedLaneWaiters = Math.max(0, this.queuedLaneWaiters - 1);
            if (waiter.settled) continue;
            waiter.settled = true;
            clearTimeout(waiter.timer);
            waiter.signal?.removeEventListener("abort", waiter.onAbort);
            if (waiter.signal?.aborted) {
                waiter.reject(waiter.signal.reason ?? new Error("module transport call aborted"));
                continue;
            }
            if (waiter.deadline.remainingMs() < SERIAL_LANE_MIN_REMAINING_MS) {
                waiter.reject(this.laneTimeoutError());
                continue;
            }
            lane.active = true;
            waiter.resolve(this.laneRelease(sessionId, lane));
            return;
        }
        this.cleanupLane(sessionId, lane);
    }

    private queueFullError(): Error & { code?: string } {
        const error = new Error("module transport queue is full") as Error & { code?: string };
        error.code = "EBUSY";
        return error;
    }

    private acquireCorrectnessLane(
        sessionId: string,
        signal: AbortSignal | undefined,
        deadline: Deadline,
    ): Promise<() => void> {
        if (signal?.aborted) {
            return Promise.reject(signal.reason ?? new Error("module transport call aborted"));
        }
        if (deadline.remainingMs() < SERIAL_LANE_MIN_REMAINING_MS) {
            return Promise.reject(this.laneTimeoutError());
        }
        const lane: SerialLane = this.sessionLanes.get(sessionId) ?? {
            active: false,
            waiters: [],
            closeEpoch: 0,
        };
        this.sessionLanes.set(sessionId, lane);
        if (!lane.active && lane.waiters.length === 0) {
            lane.active = true;
            return Promise.resolve(this.laneRelease(sessionId, lane));
        }
        if (
            this.queuedLaneWaiters >= SERIAL_LANE_MAX_WAITERS ||
            lane.waiters.length >= SERIAL_LANE_MAX_WAITERS_PER_SESSION
        ) {
            return Promise.reject(this.queueFullError());
        }
        return new Promise<() => void>((resolve, reject) => {
            const waiter = {} as SerialLaneWaiter;
            const removeAndReject = (error: unknown): void => {
                if (waiter.settled) return;
                waiter.settled = true;
                clearTimeout(waiter.timer);
                signal?.removeEventListener("abort", waiter.onAbort);
                const index = lane.waiters.indexOf(waiter);
                if (index >= 0) {
                    lane.waiters.splice(index, 1);
                    this.queuedLaneWaiters = Math.max(0, this.queuedLaneWaiters - 1);
                }
                reject(error);
                this.cleanupLane(sessionId, lane);
            };
            waiter.signal = signal;
            waiter.deadline = deadline;
            waiter.resolve = resolve;
            waiter.reject = reject;
            waiter.settled = false;
            waiter.onAbort = () =>
                removeAndReject(signal?.reason ?? new Error("module transport call aborted"));
            waiter.timer = setTimeout(
                () => removeAndReject(this.laneTimeoutError()),
                Math.max(0, deadline.remainingMs()),
            );
            signal?.addEventListener("abort", waiter.onAbort, { once: true });
            lane.waiters.push(waiter);
            this.queuedLaneWaiters += 1;
        });
    }

    async call(args: {
        sessionId: string;
        projectRoot: string;
        method: ModuleMethod;
        body: unknown;
        signal?: AbortSignal;
        /** `call()` does not retry after reconnecting; callers rebuild for the new connection. */
        generationSensitive?: boolean;
        /** The connection generation the body was built under. Checked after lane admission and route settlement, right before the send, so a turnover that lands while this call waits in the session lane returns `connection_generation_changed` instead of delivering the body to the new connection. */
        expectedGeneration?: number;
        /** Producer-backed calls can outlive the default transport budget. */
        timeoutMs?: number;
    }): Promise<unknown> {
        // Deadline and wrapup policy key off `args.method`; eidnara_note is the one facade whose body uses name/arguments instead of a method discriminator.
        if (!isModuleCallBodyValid(args.method, args.body)) {
            throw new TypeError(
                args.method === "eidnara_note"
                    ? 'module transport eidnara_note body must be exactly { name: "eidnara_note", arguments: {...} }'
                    : `module transport body must carry method ${JSON.stringify(args.method)}`,
            );
        }
        const wrapupInFlight = (this.wrapupSessions.get(args.sessionId) ?? 0) > 0;
        // The transform deadline class, which `transform.boundary` discovery shares, is a hard ceiling: a caller-supplied `timeoutMs` shortens it but never lifts it, because both run on the prompt path and must settle within one bounded budget.
        const operationTimeoutMs =
            args.method === "transform" || args.method === "transform.boundary"
                ? Math.min(args.timeoutMs ?? this.requestTimeoutMs, TRANSFORM_SEND_TIMEOUT_MS)
                : (args.timeoutMs ??
                  (args.method === "session.wrapup" ||
                  (args.method === "session.status" && wrapupInFlight)
                      ? MAX_WRAPUP_REQUEST_BUDGET_MS
                      : this.requestTimeoutMs));
        // `operationDeadline` is an immutable absolute deadline created before session-lane admission.
        // `operationDeadline` is shared by connect, route open, and request.
        // The deadline covers admission, connect, route opening, request, and permitted replay; cleanup uses the facade's separate bounded ticket.
        const deadline = Deadline.start(operationTimeoutMs);
        const tracksWrapup = args.method === "session.wrapup";
        if (tracksWrapup) {
            this.wrapupSessions.set(
                args.sessionId,
                (this.wrapupSessions.get(args.sessionId) ?? 0) + 1,
            );
        }
        const finishWrapupTracking = (): void => {
            if (!tracksWrapup) return;
            const remaining = (this.wrapupSessions.get(args.sessionId) ?? 1) - 1;
            if (remaining > 0) this.wrapupSessions.set(args.sessionId, remaining);
            else this.wrapupSessions.delete(args.sessionId);
        };
        // The epoch is read before lane admission so a close that lands while this call is queued is observed.
        const sessionClosedSinceStart = this.sessionCloseFence(args.sessionId);
        const projectRoot = this.canonicalRoot(args.projectRoot);
        let releaseLane: (() => void) | undefined;
        try {
            releaseLane = await this.acquireCorrectnessLane(args.sessionId, args.signal, deadline);
        } catch (error) {
            finishWrapupTracking();
            throw error;
        }
        // A post-write abort creates a bounded cleanup ticket.
        // A post-write abort settles the caller promptly while the session lane remains fenced until the cleanup ticket resolves; the facade retires the generation on expiry.
        let cleanupTicket: Promise<void> | null = null;
        const lane = this.sessionLanes.get(args.sessionId);
        try {
            // This layer uses the facade's replay-free routeOpen/request primitives and solely decides whether to resend a body.
            // This layer uses only the facade's replay-free `routeOpen`/`request` primitives, so it alone decides whether to resend a body.
            let replaySpent = false;
            for (;;) {
                let ensuredRoute: EnsuredRoute | null = null;
                let requestInvoked = false;
                // The connection generation at the start of this attempt, and the client the attempt connected with once it has one.
                const attemptGeneration = this.connectionGeneration;
                const connected: { client?: HostClient } = {};
                try {
                    if (args.signal?.aborted) {
                        throw args.signal.reason ?? new Error("module transport call aborted");
                    }
                    ensuredRoute = await this.ensureRoute(
                        args.sessionId,
                        projectRoot,
                        deadline,
                        args.signal,
                        sessionClosedSinceStart,
                        connected,
                        "request",
                    );
                    if (args.signal?.aborted) {
                        throw args.signal.reason ?? new Error("module transport call aborted");
                    }
                    // A close that landed during connection setup or route opening must stop the body before it is written.
                    if (sessionClosedSinceStart()) {
                        throw this.sessionClosedError(args.sessionId);
                    }
                    // The facade admits synchronously, so an already-expired budget is refused here rather than after the body is on the wire.
                    if (deadline.isExpired()) {
                        throw new HostCallError(
                            "not_sent",
                            "module transport deadline expired before the request was written",
                            "deadline_expired",
                        );
                    }
                    if (
                        args.expectedGeneration !== undefined &&
                        this.connectionGeneration !== args.expectedGeneration
                    ) {
                        return {
                            transport_status: "connection_generation_changed",
                            previous_generation: args.expectedGeneration,
                            current_generation: this.connectionGeneration,
                        } satisfies ModuleTransportGenerationChangedResult;
                    }
                    if (
                        this.client !== ensuredRoute.client ||
                        this.connectionGeneration !== ensuredRoute.generation
                    ) {
                        throw new HostCallError(
                            "not_sent",
                            "connection changed before dispatch",
                            DAEMON_GENERATION_CHANGED_CODE,
                        );
                    }
                    if (this.closedRoutes.has(ensuredRoute.route)) {
                        throw this.routeOpeningWithdrawn();
                    }
                    requestInvoked = true;
                    if (lane) lane.dispatch = ensuredRoute;
                    const response = await this.beforeDeadline(
                        ensuredRoute.client.request(ensuredRoute.route, args.body, {
                            priority: Priority.Background,
                            admissionClass: AdmissionClass.Normal,
                            timeoutMs: Math.max(1, deadline.remainingMs()),
                            signal: args.signal,
                            ...(ensuredRoute.expectedDaemonId === undefined
                                ? {}
                                : { expectedDaemonId: ensuredRoute.expectedDaemonId }),
                        }),
                        deadline,
                        "waiting for the module response",
                        // A local deadline after `request` invocation means the body may be on the wire, never `not_sent`.
                        () =>
                            new HostCallError(
                                "outcome_unknown",
                                "module transport deadline expired waiting for the module response",
                                "request_deadline",
                            ),
                    );
                    if (
                        this.client !== ensuredRoute.client ||
                        this.connectionGeneration !== ensuredRoute.generation
                    ) {
                        // The daemon answered, so the request ran, and the answer belongs to a connection this transport has retired. The caller learns that the outcome is unknown: a write may be applied.
                        throw new HostCallError(
                            "outcome_unknown",
                            "daemon connection changed while awaiting the module response",
                            "connection_changed",
                        );
                    }
                    return response;
                } catch (error) {
                    if (
                        !requestInvoked &&
                        args.signal?.aborted &&
                        Object.is(error, args.signal.reason)
                    ) {
                        if (sessionClosedSinceStart())
                            throw this.sessionClosedError(args.sessionId);
                        throw error;
                    }
                    cleanupTicket = cleanupTicketOf(error);
                    const kind = hostCallErrorKind(error);
                    const callerAborted = args.signal?.aborted === true;
                    // The retry path evicts the route and retries once when the host proves no dispatch.
                    const unknownChannel =
                        kind === "terminal" && errorCodeOf(error) === "unknown_channel";
                    // The code treats a facade `not_sent`, a stale handle rejected before write, a request refused by a closed client, or a failure before `request()` as proven pre-send.
                    const staleHandle =
                        (!requestInvoked || kind !== "terminal") &&
                        isStaleRouteHandleFailure(error);
                    const provenNotSent =
                        kind === "not_sent" ||
                        staleHandle ||
                        isClosedClientRefusal(error) ||
                        (!requestInvoked && isConnectionFailure(error));
                    const replayEligible = unknownChannel || provenNotSent;
                    if (replayEligible && lane) delete lane.dispatch;
                    const previousGeneration = ensuredRoute?.generation ?? attemptGeneration;
                    let turnedOver = false;
                    const goodbye =
                        errorCodeOf(error) === "route_gone" &&
                        (kind === "not_sent" || kind === "outcome_unknown");
                    if (unknownChannel || staleHandle || goodbye) {
                        if (goodbye && ensuredRoute) {
                            if (lane?.dispatch === ensuredRoute) delete lane.dispatch;
                            if (!provenNotSent)
                                cleanupTicket ??= this.teardowns.get(ensuredRoute.client) ?? null;
                        }
                        // Route-level proof evicts the dead route while retaining the connection; the facade reconnects internally when its generation retires.
                        if (ensuredRoute) {
                            if (staleHandle && !unknownChannel && !goodbye) {
                                this.accountForLostRoute(
                                    args.sessionId,
                                    ensuredRoute.client,
                                    ensuredRoute.route,
                                );
                            }
                            this.dropRoute(ensuredRoute.routeKey, ensuredRoute.route);
                            turnedOver = true;
                        }
                    } else if (
                        requestInvoked &&
                        ensuredRoute &&
                        errorCodeOf(error) === "request_deadline" &&
                        this.closeTickets.has(ensuredRoute.route)
                    ) {
                        cleanupTicket ??= this.closeTickets.get(ensuredRoute.route) ?? null;
                        throw new HostCallError(
                            "outcome_unknown",
                            "withdrawn route reached the request deadline",
                            sessionClosedSinceStart() ? SESSION_CLOSED_CODE : "route_gone",
                            error,
                        );
                    } else if (
                        cleanupTicket === null &&
                        (!requestInvoked || kind !== "terminal") &&
                        isConnectionFailure(error)
                    ) {
                        // A possible send invalidates the route without resending the body.
                        // A post-write abort relies on the bounded cleanup ticket instead of resending a possibly sent body.
                        // After a possible send, a post-write abort uses Cancel and the cleanup ticket rather than resending the body.
                        let teardown: Promise<void>;
                        if (ensuredRoute) {
                            this.accountForLostRoute(
                                args.sessionId,
                                ensuredRoute.client,
                                ensuredRoute.route,
                            );
                            this.dropRoute(ensuredRoute.routeKey, ensuredRoute.route);
                        }
                        const failed = ensuredRoute?.client ?? connected.client;
                        if (failed) {
                            // The failure belongs to the client this attempt connected with, which is retired by identity: a client that has replaced it since stays open.
                            teardown =
                                !requestInvoked && this.client !== failed
                                    ? Promise.resolve()
                                    : this.invalidateConnection(failed);
                        } else if (this.connectionGeneration === attemptGeneration) {
                            teardown = this.invalidateConnection();
                        } else {
                            // The attempt failed before it had a client, and the generation moved since it began: its own dial retired the failed connection, or another holder did. The current client may be a replacement, which stays open.
                            teardown = Promise.resolve();
                        }
                        turnedOver = true;
                        // A body that may have reached the daemon has no cleanup ticket of its own, so the superseded connection's teardown fences the lane until the daemon has seen the connection go.
                        if (!provenNotSent) cleanupTicket = teardown;
                    }
                    if (sessionClosedSinceStart()) {
                        const closed = this.sessionClosedError(args.sessionId);
                        const cancelledCommit =
                            args.method === "kernel.commit" &&
                            isRecord(args.body) &&
                            args.body.preview !== true &&
                            isUnconfirmedCommitTerminal(error);
                        if (
                            requestInvoked &&
                            !replayEligible &&
                            (kind !== "terminal" || cancelledCommit)
                        ) {
                            throw new HostCallError(
                                "outcome_unknown",
                                closed.message,
                                closed.code,
                                error,
                            );
                        }
                        throw closed;
                    }
                    if (replayEligible && args.generationSensitive && !callerAborted) {
                        // Recovery does not cross a route or connection generation.
                        if (turnedOver || previousGeneration !== this.connectionGeneration) {
                            return {
                                transport_status: "connection_generation_changed",
                                previous_generation: previousGeneration,
                                current_generation: this.connectionGeneration,
                            } satisfies ModuleTransportGenerationChangedResult;
                        }
                        // A pre-send refusal with no route or connection turnover is the caller's real failure.
                        throw error;
                    }
                    if (replayEligible && !replaySpent && !callerAborted && !deadline.isExpired()) {
                        replaySpent = true;
                        continue;
                    }
                    // `outcome_unknown` and all other unhandled outcomes propagate.
                    throw error;
                }
            }
        } finally {
            finishWrapupTracking();
            if (cleanupTicket) {
                const release = releaseLane;
                void cleanupTicket.catch(() => {}).finally(() => release());
            } else {
                releaseLane();
            }
        }
    }

    async deleteSession(sessionId: string, projectRoot: string): Promise<void> {
        await this.call({
            sessionId,
            projectRoot,
            method: "session.delete",
            body: { method: "session.delete", session_id: sessionId },
        });
    }

    /**
     * `prepareSession` opens the session's route before its first call.
     * One `requestTimeoutMs` deadline covers lane admission and route setup.
     * Aborting this preparation fences any pending bind it started. An abort
     * while joining another bind detaches this preparation's wait.
     */
    async prepareSession(
        sessionId: string,
        projectRoot: string,
        signal?: AbortSignal,
    ): Promise<void> {
        const deadline = Deadline.start(this.requestTimeoutMs);
        const sessionClosed = this.sessionCloseFence(sessionId);
        const releaseLane = await this.acquireCorrectnessLane(sessionId, signal, deadline);
        try {
            await this.ensureRoute(
                sessionId,
                this.canonicalRoot(projectRoot),
                deadline,
                signal,
                sessionClosed,
                undefined,
                "preparation",
            );
        } catch (error) {
            if (sessionClosed()) throw this.sessionClosedError(sessionId);
            throw error;
        } finally {
            releaseLane();
        }
    }

    hasSessionRoute(sessionId: string): boolean {
        const prefix = `${sessionId}\0`;
        return (
            [...this.routes.keys()].some((key) => key.startsWith(prefix)) ||
            [...this.routeOpenings.keys()].some((key) => key.startsWith(prefix))
        );
    }

    closeSession(sessionId: string): void {
        const client = this.client;
        const prefix = `${sessionId}\0`;
        const lane = this.sessionLanes.get(sessionId);
        if (lane) lane.closeEpoch += 1;
        // Closing the session fences in-flight opens so a late `route.open` success cannot repopulate the cache.
        for (const [key, opening] of [...this.routeOpenings.entries()]) {
            if (!key.startsWith(prefix)) continue;
            this.withdrawOpening(sessionId, opening);
        }
        const routes = [...this.routes.entries()].filter(([key]) => key.startsWith(prefix));
        for (const [key, cachedRoute] of routes) {
            this.routes.delete(key);
            cachedRoute.releasePreparation?.();
            if (client) this.closeCachedRoute(sessionId, client, cachedRoute.route);
        }
        if (client && lane?.dispatch?.client === client) {
            const route = lane.dispatch.route;
            if (
                client.isRouteLive?.(route) !== false ||
                typeof client.hasAcknowledgedRouteRetirement === "function"
            ) {
                this.closeCachedRoute(sessionId, client, route);
                if (lane.dispatch) {
                    delete lane.dispatch;
                    void this.invalidateConnection(client);
                }
            } else {
                delete lane.dispatch;
            }
        }
    }

    private async ensureRoute(
        sessionId: string,
        projectRoot: string,
        deadline: Deadline = Deadline.start(this.requestTimeoutMs),
        signal?: AbortSignal,
        sessionClosed: () => boolean = () => false,
        /** Receives the client the route is opened on, so a caller whose opening fails knows which client failed. */
        connected?: { client?: HostClient },
        purpose: "request" | "preparation" = "request",
    ): Promise<EnsuredRoute> {
        const preparing = purpose === "preparation";
        // The transport canonicalizes resolvable roots because transform and tool lanes can report symlink and resolved spellings, while the module keys lineage by `(session, root)` in a different filesystem namespace.
        // One identity may legitimately have multiple filesystem routes, such as worktrees. Reusing a route across roots would bind a session to the wrong tree.
        const routeKey = `${sessionId}\0${projectRoot}`;
        let reclaimed = false;
        for (;;) {
            if (sessionClosed()) throw this.sessionClosedError(sessionId);
            signal?.throwIfAborted();
            for (;;) {
                const closing = this.closingSessions.get(sessionId);
                if (!closing?.size) break;
                await this.waitForRetirement(Promise.all([...closing]), deadline, signal);
                if (sessionClosed()) throw this.sessionClosedError(sessionId);
            }
            // The cache reads a route only after connection settlement, and its generation must match the current connection.
            const { client, expectedDaemonId } = await this.ensureConnected(
                deadline,
                signal,
                purpose,
            );
            if (connected) connected.client = client;
            if (sessionClosed()) throw this.sessionClosedError(sessionId);

            let routeDaemonId = expectedDaemonId;
            if (this.unconfirmedRouteCount) {
                const current =
                    client.authenticated?.daemonId ??
                    (await this.beforeDeadline(
                        untilAborted(client.authenticateBefore(deadline, expectedDaemonId), signal),
                        deadline,
                        "authenticating for route retirement",
                        () => new WaiterDetachedError("deadline"),
                    ));
                if (sessionClosed()) throw this.sessionClosedError(sessionId);
                signal?.throwIfAborted();
                if (deadline.isExpired()) throw new WaiterDetachedError("deadline");
                if (this.client !== client)
                    throw this.connectionChangedError(
                        "daemon changed during route retirement check",
                    );
                routeDaemonId = expectedDaemonId ?? current;
                for (const [session, routes] of this.unconfirmedCloses) {
                    for (const [handle, old] of routes) {
                        if (!sameDaemonId(old, current))
                            this.forgetUnconfirmedClose(session, routes, handle);
                    }
                }
                const uncertain = this.unconfirmedCloses.get(sessionId);
                if (typeof client.routeRetired === "function") {
                    if (uncertain) {
                        for (const [handle, daemon] of uncertain) {
                            const retired = await this.proveRetirement(
                                client,
                                handle,
                                daemon,
                                deadline,
                                signal,
                            );
                            if (sessionClosed()) throw this.sessionClosedError(sessionId);
                            if (!retired) break;
                            this.forgetUnconfirmedClose(sessionId, uncertain, handle);
                        }
                    }
                }
                if (this.unconfirmedCloses.has(sessionId)) {
                    throw new HostCallError(
                        "not_sent",
                        "prior route retirement was not confirmed",
                        "route_open_withdrawn",
                    );
                }
            }
            signal?.throwIfAborted();
            if (this.closingSessions.get(sessionId)?.size) {
                continue;
            }
            // The cache key includes credentials so credential rotation invalidates routes, including routes to explicit credential-bearing daemons.
            const credentialSourceVersion = managedCredentialSourceVersion(process.env);
            // Capturing expectedDaemonId prevents concurrent invalidation from changing the connection fence to no expectation during later awaits.
            let fence = routeDaemonId === undefined ? {} : { expectedDaemonId: routeDaemonId };
            const generation = this.connectionGeneration;
            const existing = this.routes.get(routeKey);
            if (
                existing?.generation === generation &&
                (existing.credentialSourceVersion ?? "") === (credentialSourceVersion ?? "")
            ) {
                if (!preparing) existing.releasePreparation?.();
                return { client, route: existing.route, routeKey, generation, ...fence };
            }
            if (existing) {
                this.routes.delete(routeKey);
                existing.releasePreparation?.();
                this.closedRoutes.add(existing.route);
                await this.waitForRetirement(
                    this.retireRoute(sessionId, client, existing.route),
                    deadline,
                    signal,
                );
                continue;
            }
            const opening = this.routeOpenings.get(routeKey);
            if (opening?.client === client && opening.generation === generation) {
                if (
                    !opening.state.closed &&
                    (opening.credentialSourceVersion ?? "") === (credentialSourceVersion ?? "")
                ) {
                    // A joiner keeps its own deadline and signal; the shared open runs on. Its expiry is a waiter detach, not a connection failure.
                    const leave = opening.join();
                    const ownerExpired = Symbol("shared bind deadline");
                    const joined = await this.beforeDeadline(
                        untilAborted(
                            opening.promise.catch((error: unknown) => {
                                if (
                                    error instanceof WaiterDetachedError &&
                                    error.cause_kind === "deadline"
                                )
                                    return ownerExpired;
                                throw error;
                            }),
                            signal,
                        ),
                        deadline,
                        "opening the module route",
                        () => new WaiterDetachedError("deadline"),
                    ).finally(leave);
                    if (sessionClosed()) throw this.sessionClosedError(sessionId);
                    signal?.throwIfAborted();
                    if (deadline.isExpired()) throw new WaiterDetachedError("deadline");
                    if (typeof joined !== "symbol") {
                        const entry = this.routes.get(joined.routeKey);
                        if (!preparing && entry?.route === joined.route)
                            entry.releasePreparation?.();
                        return joined;
                    }
                    if (opening.state.closed) throw this.routeOpeningWithdrawn();
                    if (this.client !== client || this.connectionGeneration !== generation) {
                        throw this.connectionChangedError(
                            "daemon connection changed while joining a module route",
                        );
                    }
                    if (this.routeOpenings.get(routeKey) === opening)
                        this.routeOpenings.delete(routeKey);
                    continue;
                }
                // An open bound under older credentials must not be reused; its late success closes the route instead of caching it.
                this.withdrawOpening(sessionId, opening);
                await this.waitForRetirement(opening.settled, deadline, signal);
                if (sessionClosed()) throw this.sessionClosedError(sessionId);
                continue;
            }

            if (this.routeOpenings.size >= MAX_ROUTE_OPENINGS) throw this.queueFullError();
            if (this.ownedRouteCount() >= MAX_OWNED_ROUTES) {
                if (!reclaimed) {
                    reclaimed = true;
                    await this.reclaimRetirement(client, sessionId, deadline, signal);
                    continue;
                }
                throw this.queueFullError();
            }
            const state = { closed: false };
            let joiners = 0;
            const routeOpening = {
                client,
                generation,
                credentialSourceVersion,
                state,
                join: () => {
                    joiners += 1;
                    return () => {
                        joiners -= 1;
                    };
                },
            } as OpeningRoute;
            this.liveOpenReservations += 1;
            routeOpening.promise = (async (): Promise<EnsuredRoute> => {
                const target: RouteTarget = { kind: "tool_provider", module_id: this.moduleId };
                const identity: BindIdentity = {
                    project_root: projectRoot,
                    harness: getHarness(),
                    session: sessionId,
                };
                // Momentary target unavailability retries with the facade's managed-route backoff, all inside the caller's deadline.
                let delayMs = ROUTE_OPEN_RETRY_BASE_MS;
                let route: RouteHandle;
                let bindVersion: string;
                for (;;) {
                    // One credential-source snapshot, so `bindVersion` identifies the credentials sent to `routeOpen`.
                    const credentialSource = snapshotCredentialSource(process.env);
                    bindVersion = managedCredentialSourceVersion(credentialSource);
                    routeOpening.credentialSourceVersion = bindVersion;
                    if (deadline.isExpired()) throw new WaiterDetachedError("deadline");
                    if (this.client !== client || this.connectionGeneration !== generation) {
                        throw this.connectionChangedError("daemon connection changed before bind");
                    }
                    const open = client.routeOpen(target, identity, {
                        ...fence,
                        credentialSource,
                        awsSource: managedAwsSource(process.env),
                    });
                    void open.catch((error: unknown) => {
                        if (isConnectionFailure(error) && !isStaleOrDeadRouteFailure(error)) {
                            void this.invalidateConnection(client);
                        }
                    });
                    try {
                        route = await open;
                        break;
                    } catch (error) {
                        const retryable =
                            isHostCallError(error) &&
                            error.kind === "terminal" &&
                            isRetryableRouteOpenCode(error.code);
                        if (!retryable || preparing || state.closed || this.client !== client)
                            throw error;
                        await new Promise<void>((resolve) =>
                            setTimeout(resolve, deadline.stageBudgetMs(delayMs)),
                        );
                        delayMs = Math.min(delayMs * 2, ROUTE_OPEN_RETRY_CAP_MS);
                        if (deadline.isExpired()) throw new WaiterDetachedError("deadline");
                        // The fence and the connection can both move during the sleep; a local close or turnover must not start another bind.
                        if (state.closed) throw this.routeOpeningWithdrawn();
                        if (this.client !== client || generation !== this.connectionGeneration) {
                            throw this.connectionChangedError(
                                "daemon connection changed while opening module route",
                            );
                        }
                    }
                }
                const withdrawn =
                    state.closed ||
                    (joiners === 0 && deadline.isExpired()) ||
                    (preparing && signal?.aborted);
                if (
                    withdrawn ||
                    this.client !== client ||
                    generation !== this.connectionGeneration
                ) {
                    await this.retireRoute(sessionId, client, route, false);
                    if (withdrawn) {
                        throw this.routeOpeningWithdrawn();
                    }
                    throw this.connectionChangedError(
                        "daemon connection changed while opening module route",
                    );
                }
                if (this.connectionOrigin !== "managed-default") {
                    const actual =
                        client.authenticatedRouteDaemon?.(route) ?? client.authenticated?.daemonId;
                    const pinned = (this.explicitDaemonId ??= actual);
                    if (pinned && actual && !sameDaemonId(pinned, actual)) {
                        await this.retireRoute(sessionId, client, route, false);
                        throw new HostCallError(
                            "not_sent",
                            "authenticated daemon changed while binding",
                            DAEMON_GENERATION_CHANGED_CODE,
                        );
                    }
                    if (pinned) fence = { expectedDaemonId: pinned };
                }
                const entry: CachedRoute = {
                    route,
                    generation,
                    credentialSourceVersion: bindVersion,
                };
                if (preparing && signal) {
                    const withdraw = () => {
                        if (this.routes.get(routeKey) !== entry) return;
                        this.routes.delete(routeKey);
                        entry.releasePreparation?.();
                        this.closeCachedRoute(sessionId, client, route);
                    };
                    entry.releasePreparation = () => {
                        signal.removeEventListener("abort", withdraw);
                        delete entry.releasePreparation;
                    };
                    signal.addEventListener("abort", withdraw, { once: true });
                }
                this.routes.set(routeKey, entry);
                return { client, route, routeKey, generation, ...fence };
            })();
            this.routeOpenings.set(routeKey, routeOpening);
            const clear = () => {
                this.liveOpenReservations -= 1;
                if (this.routeOpenings.get(routeKey) === routeOpening)
                    this.routeOpenings.delete(routeKey);
            };
            routeOpening.settled = routeOpening.promise.then(clear, clear);
            try {
                const route = await this.beforeDeadline(
                    untilAborted(routeOpening.promise, signal),
                    deadline,
                    "opening the module route",
                    () => new WaiterDetachedError("deadline"),
                );
                if (sessionClosed()) throw this.sessionClosedError(sessionId);
                signal?.throwIfAborted();
                if (deadline.isExpired()) throw new WaiterDetachedError("deadline");
                return route;
            } catch (error) {
                if (
                    preparing &&
                    signal?.aborted &&
                    this.routeOpenings.get(routeKey) === routeOpening
                ) {
                    this.withdrawOpening(sessionId, routeOpening);
                }
                throw error;
            }
        }
    }

    private async waitForRetirement(
        settled: Promise<unknown>,
        deadline: Deadline,
        signal?: AbortSignal,
    ): Promise<void> {
        await this.beforeDeadline(
            untilAborted(settled, signal),
            deadline,
            "waiting for route retirement",
            () => new WaiterDetachedError("deadline"),
        );
        signal?.throwIfAborted();
        if (deadline.isExpired()) throw new WaiterDetachedError("deadline");
    }

    /** The connection file the transport dials; its absence means no daemon can be reached. */
    get connectionFilePath(): string {
        return this.connectionFile;
    }

    /** Advances on every connection invalidation. A mutation token's `known_as_of` is a position in the event sequence of the daemon that minted it, so an owner caching tokens across calls must discard them when this changes: the daemon behind the same connection file may have been replaced, and a cache that only advances cannot otherwise recover from a token ahead of the new daemon's sequence. Reading it first retires a client another holder closed, so a generation read before a call names the connection that call dials. */
    get generation(): number {
        // Every transport that dials one daemon holds the same process-wide client, and each holder's invalidation closes it for all of them. A closed client serves no request, so this transport retires it as a superseded connection: its generation advances, its routes are dropped, and its next call dials.
        const client = this.client;
        if (client?.isClosed) void this.invalidateConnection(client);
        return this.connectionGeneration;
    }

    /** Tears down the live connection, its routes, and cached capabilities so an owner evicting this transport does not strand a socket, channel poller, or ring mappings for the process lifetime. A later call on this instance redials. */
    disconnect(): void {
        void this.invalidateConnection();
    }

    canDemandStart(): boolean {
        return this.connectionOrigin === "managed-default" && this.demandStart !== undefined;
    }

    /** Evicts and closes the cached route for one `(session, root)` after the daemon answers `route_unbound`. The daemon has no session binding for the channel but the host still owns it; dropping only the cached handle would leave that host route allocated until the connection generation changes, and every recovery would consume another one. The close is not awaited: `HostClient.closeRoute` flushes under its own shutdown deadline, and the caller's deadline does not reach here, so waiting could hold a cancelled kernel call open for seconds. */
    forgetRoute(sessionId: string, rawProjectRoot: string): void {
        const routeKey = `${sessionId}\0${this.canonicalRoot(rawProjectRoot)}`;
        const existing = this.routes.get(routeKey);
        this.routes.delete(routeKey);
        existing?.releasePreparation?.();
        // Fencing the in-flight open keeps a late `route.open` success from
        // restoring the route this call evicts.
        const opening = this.routeOpenings.get(routeKey);
        if (opening) this.withdrawOpening(sessionId, opening);
        const client = this.client;
        if (!existing || !client) return;
        this.closeCachedRoute(sessionId, client, existing.route);
    }

    private closeCachedRoute(sessionId: string, client: HostClient, route: RouteHandle): void {
        this.closedRoutes.add(route);
        const closeRoute = (client as Partial<HostClient>).closeRoute;
        if (typeof closeRoute !== "function") return;
        const lane = this.sessionLanes.get(sessionId);
        if (lane?.dispatch?.client === client && lane.dispatch.route === route) {
            delete lane.dispatch;
        }
        void this.retireRoute(sessionId, client, route);
    }

    private retireRoute(
        sessionId: string,
        client: HostClient,
        route: RouteHandle,
        charge = true,
    ): Promise<void> {
        const daemon = client.authenticatedRouteDaemon?.(route);
        const fail = (error: unknown) => {
            if (isStaleRouteHandleFailure(error)) {
                this.accountForLostRoute(sessionId, client, route);
                return;
            }
            if (this.client === client) {
                return this.invalidateConnection(client);
            }
        };
        try {
            if (typeof client.closeRouteUntilGone !== "function") {
                return client.closeRoute(route).catch(fail);
            }
            const close = client.closeRouteUntilGone(route);
            const settled = close.settled.then((ack) => {
                if (ack === false && daemon)
                    this.rememberUnconfirmedClose(sessionId, route, daemon);
            });
            this.closeTickets.set(route, settled);
            this.trackRetirement(sessionId, settled, charge);
            void close.sent.catch(fail);
            return settled;
        } catch (error) {
            return Promise.resolve(fail(error));
        }
    }

    private accountForLostRoute(sessionId: string, client: HostClient, route: RouteHandle): void {
        if (client.hasAcknowledgedRouteRetirement?.(route)) return;
        const daemon = client.authenticatedRouteDaemon?.(route);
        if (daemon) this.rememberUnconfirmedClose(sessionId, route, daemon);
    }

    private rememberUnconfirmedClose(
        sessionId: string,
        route: RouteHandle,
        daemon: Uint8Array,
    ): void {
        const lost = this.unconfirmedCloses.get(sessionId);
        if (lost?.has(route)) return;
        const routes = lost ?? new Map<RouteHandle, Uint8Array>();
        routes.set(route, daemon);
        this.unconfirmedCloses.set(sessionId, routes);
        this.unconfirmedRouteCount += 1;
    }

    private ownedRouteCount(): number {
        return (
            this.routes.size +
            this.liveOpenReservations +
            this.pendingRetirements +
            this.unconfirmedRouteCount
        );
    }

    private async proveRetirement(
        client: HostClient,
        handle: RouteHandle,
        daemon: Uint8Array,
        deadline: Deadline,
        signal?: AbortSignal,
    ): Promise<boolean> {
        let retired = false;
        try {
            retired = await this.beforeDeadline(
                untilAborted(client.routeRetired(handle, deadline, daemon), signal),
                deadline,
                "proving prior route retirement",
                () => new WaiterDetachedError("deadline"),
            );
        } catch (error) {
            if (!isHostCallError(error) || error.kind !== "terminal") throw error;
        }
        signal?.throwIfAborted();
        if (deadline.isExpired()) throw new WaiterDetachedError("deadline");
        if (this.client !== client)
            throw this.connectionChangedError("daemon changed during route retirement proof");
        return retired;
    }

    private async reclaimRetirement(
        client: HostClient,
        sessionId: string,
        deadline: Deadline,
        signal?: AbortSignal,
    ): Promise<boolean> {
        if (typeof client.routeRetired !== "function") return false;
        const records = [...this.unconfirmedCloses].flatMap(([owner, routes]) =>
            owner === sessionId
                ? []
                : [...routes].map(([handle, daemon]) => ({ owner, routes, handle, daemon })),
        );
        if (records.length === 0) return false;
        for (let n = 0; n < Math.min(MAX_FOREIGN_RETIREMENT_PROBES, records.length); n += 1) {
            const offset = this.retirementProbeOffset % records.length;
            this.retirementProbeOffset = (offset + 1) % records.length;
            const record = records[offset];
            if (this.ownedRouteCount() < MAX_OWNED_ROUTES) return true;
            if (!record || !record.routes.has(record.handle)) continue;
            if (
                await this.proveRetirement(client, record.handle, record.daemon, deadline, signal)
            ) {
                this.forgetUnconfirmedClose(record.owner, record.routes, record.handle);
                return true;
            }
        }
        return false;
    }

    private forgetUnconfirmedClose(
        sessionId: string,
        routes: Map<RouteHandle, Uint8Array>,
        handle: RouteHandle,
    ): void {
        if (!routes.delete(handle)) return;
        this.unconfirmedRouteCount -= 1;
        if (routes.size === 0 && this.unconfirmedCloses.get(sessionId) === routes) {
            this.unconfirmedCloses.delete(sessionId);
        }
    }

    private trackRetirement(sessionId: string, settled: Promise<void>, charge: boolean): void {
        const pending = this.closingSessions.get(sessionId) ?? new Set<Promise<void>>();
        this.closingSessions.set(sessionId, pending);
        if (pending.has(settled)) return;
        pending.add(settled);
        if (charge) this.pendingRetirements += 1;
        void settled.then(() => {
            if (charge) this.pendingRetirements -= 1;
            pending.delete(settled);
            if (pending.size === 0 && this.closingSessions.get(sessionId) === pending) {
                this.closingSessions.delete(sessionId);
            }
        });
    }

    private withdrawOpening(sessionId: string, opening: OpeningRoute): void {
        if (opening.state.closed) return;
        opening.state.closed = true;
        this.trackRetirement(sessionId, opening.settled, false);
    }

    private dropRoute(routeKey: string, route?: RouteHandle): void {
        const existing = this.routes.get(routeKey);
        if (!existing || (route && existing.route !== route)) return;
        this.routes.delete(routeKey);
        existing.releasePreparation?.();
    }

    /** `canonicalRoot` resolves symlinks on every call so a retargeted link keys its new target. Missing roots retain their last resolution, or the input spelling, to avoid request failure or route-key rebinding. The method is public so clients built over this transport can key state by the same root bound to the route. */
    canonicalRoot(root: string): string {
        let resolved: string;
        try {
            resolved = realpathSync.native(root);
        } catch {
            resolved = this.canonicalRootCache.get(root) ?? root;
        }
        this.canonicalRootCache.delete(root);
        this.canonicalRootCache.set(root, resolved);
        while (this.canonicalRootCache.size > CANONICAL_ROOT_CACHE_MAX_ENTRIES) {
            const oldestRoot = this.canonicalRootCache.keys().next().value as string | undefined;
            if (oldestRoot === undefined) break;
            this.canonicalRootCache.delete(oldestRoot);
        }
        return resolved;
    }

    private clientOptions(deadline?: Deadline): HostClientOptions {
        // Derive the handshake stage from the operation deadline without ever
        // extending the preserved 2-second handshake budget (plan KTD5).
        const handshakeTimeoutMs = deadline
            ? Math.max(1, deadline.stageBudgetMs(HANDSHAKE_TIMEOUT_MS))
            : HANDSHAKE_TIMEOUT_MS;
        return {
            connectionFile: this.connectionFile,
            handshakeTimeoutMs,
            credentialSource: process.env,
            awsSource: managedAwsSource(process.env),
        };
    }

    private async demandManagedReadiness(
        deadline?: Deadline,
        signal?: AbortSignal,
    ): Promise<Uint8Array | undefined> {
        if (this.connectionOrigin !== "managed-default") return undefined;
        if (!this.demandStart) return undefined;
        const outcome = await this.demandStart({
            origin: this.connectionOrigin,
            capability: "context",
            ...(signal ? { signal } : {}),
            ...(deadline ? { deadlineMs: Math.max(0, deadline.remainingMs()) } : {}),
        });
        if (!outcome.ok) {
            const error = new Error(`managed daemon demand failed: ${outcome.reason}`) as Error & {
                code?: string;
            };
            error.code = outcome.reason;
            throw error;
        }
        if (outcome.storage !== "ready") {
            const code =
                outcome.storage === "starting" ? "storage_starting" : "storage_unavailable";
            const error = new Error(
                `managed daemon storage is ${outcome.storage ?? "unknown"}`,
            ) as Error & { code?: string };
            error.code = code;
            throw error;
        }
        if (outcome.authenticatedDaemonId === undefined) {
            throw Object.assign(
                new Error("managed lifecycle compatibility returned no daemon identity"),
                { code: "incompatible_daemon" },
            );
        }
        return outcome.authenticatedDaemonId;
    }

    private async waitForSharedConnection(
        shared: Promise<CertifiedConnection>,
        deadline?: Deadline,
        signal?: AbortSignal,
    ): Promise<CertifiedConnection> {
        if (signal?.aborted) {
            throw signal.reason ?? new Error("module transport call aborted");
        }
        shared.catch(() => {});
        let cancelTimer: (() => void) | undefined;
        let onAbort: (() => void) | undefined;
        try {
            const stops: Promise<CertifiedConnection>[] = [shared];
            if (deadline) {
                if (deadline.remainingMs() <= 0) {
                    throw new WaiterDetachedError("deadline");
                }
                stops.push(
                    new Promise((_resolve, reject) => {
                        cancelTimer = armExpiryTimer(deadline, () =>
                            reject(new WaiterDetachedError("deadline")),
                        );
                    }),
                );
            }
            if (signal) {
                stops.push(
                    new Promise((_resolve, reject) => {
                        onAbort = () =>
                            reject(signal.reason ?? new Error("module transport call aborted"));
                        signal.addEventListener("abort", onAbort, { once: true });
                    }),
                );
            }
            return await Promise.race(stops);
        } finally {
            cancelTimer?.();
            if (onAbort) signal?.removeEventListener("abort", onAbort);
        }
    }

    private async ensureConnected(
        deadline?: Deadline,
        signal?: AbortSignal,
        purpose: "request" | "preparation" = "request",
    ): Promise<CertifiedConnection> {
        const cached = this.client;
        if (cached) {
            if (this.connectionOrigin !== "managed-default") {
                const actual = cached.authenticated?.daemonId;
                const pinned = (this.explicitDaemonId ??= actual);
                if (!pinned || !actual || sameDaemonId(actual, pinned)) {
                    return { client: cached, ...(pinned ? { expectedDaemonId: pinned } : {}) };
                }
            }
            const certified = this.connectionCertification;
            if (this.connectionOrigin === "managed-default" && certified) {
                const expected = certified.expectedDaemonId;
                if (expected === undefined) return { client: cached };
                const actual = cached.authenticated?.daemonId;
                // Only an identity that is present and different is a real rotation.
                if (actual === null || actual === undefined || sameDaemonId(actual, expected)) {
                    return { client: cached, expectedDaemonId: expected };
                }
            }
            void this.invalidateConnection(cached);
        }
        const joinable = this.connectionPromise;
        if (joinable) {
            return await this.waitForSharedConnection(joinable, deadline, signal);
        }
        // The transport must not re-probe an unreachable daemon at full request rate.
        if (performance.now() < this.nextProbeMs) {
            throw this.connectionBackoffError();
        }
        let expectedDaemonId: Uint8Array | undefined;
        try {
            expectedDaemonId = await this.demandManagedReadiness(deadline, signal);
        } catch (error) {
            if (
                !(error instanceof WaiterDetachedError) &&
                (purpose === "request" || errorCodeOf(error) !== "storage_starting")
            ) {
                this.nextProbeMs = performance.now() + this.backoffMs;
                this.backoffMs = Math.min(this.backoffMs * 2, CONNECT_BACKOFF_MAX_MS);
            }
            throw error;
        }
        // certification owns a copy of expectedDaemonId so callers cannot mutate the array used by an active connection fence.
        const certification: ConnectionCertification =
            expectedDaemonId === undefined
                ? {}
                : { expectedDaemonId: Uint8Array.from(expectedDaemonId) };
        this.connectionCertification = certification;
        if (signal?.aborted) {
            throw signal.reason ?? new Error("module transport call aborted");
        }
        // Another caller can have opened a dial, or completed one, while this demand was awaiting.
        // A completed dial has already cleared `connectionPromise`, so the live client is checked as well; starting a second flight here would replace it unowned and reject the first caller's in-flight response as a connection change.
        const raced = this.connectionPromise;
        const live = this.client;
        const joined: CertifiedConnection | null = raced
            ? await this.waitForSharedConnection(raced, deadline, signal)
            : live
              ? {
                    client: live,
                    ...certification,
                    ...(this.explicitDaemonId ? { expectedDaemonId: this.explicitDaemonId } : {}),
                }
              : null;
        if (joined) {
            if (
                expectedDaemonId !== undefined &&
                !sameDaemonId(joined.client.authenticated?.daemonId, expectedDaemonId)
            ) {
                void this.invalidateConnection(joined.client);
                throw this.connectionChangedError(
                    "daemon changed after lifecycle compatibility validation",
                );
            }
            return joined;
        }
        const generation = this.connectionGeneration;
        const connecting = (async (): Promise<CertifiedConnection> => {
            let candidate: HostClient | null = null;
            try {
                const options = this.clientOptions(deadline);
                candidate = await processHostClient(options);
                if (
                    expectedDaemonId !== undefined &&
                    !sameDaemonId(candidate.authenticated?.daemonId, expectedDaemonId)
                ) {
                    // The owner cache retains this resolved client; closing it without eviction serves a closed instance to later callers under the same key.
                    await evictProcessHostClient(options, candidate);
                    candidate.close();
                    throw this.connectionChangedError(
                        "daemon changed after lifecycle compatibility validation",
                    );
                }
                if (generation !== this.connectionGeneration) {
                    // On generation mismatch, the catch skips `invalidateConnection`, so this branch evicts and closes `candidate`.
                    await evictProcessHostClient(options, candidate);
                    candidate.close();
                    throw this.connectionChangedError("daemon connection attempt was superseded");
                }
                this.client = candidate;
                this.explicitDaemonId =
                    this.connectionOrigin === "managed-default"
                        ? undefined
                        : candidate.authenticated?.daemonId;
                this.clientCacheOptions = options;
                this.routes.clear();
                this.backoffMs = CONNECT_BACKOFF_INITIAL_MS;
                this.nextProbeMs = 0;
                this.snapshotExpiries = 0;
                return {
                    client: candidate,
                    ...certification,
                    ...(this.explicitDaemonId ? { expectedDaemonId: this.explicitDaemonId } : {}),
                };
            } catch (error) {
                if (generation === this.connectionGeneration) void this.invalidateConnection();
                // One expired snapshot deadline is the caller's budget running out, often across
                // an event-loop stall in the host, and leaves the next caller free to dial. A
                // second in a row points at a stalled filesystem, which backoff paces.
                const expiry = isSnapshotDeadlineExpiry(error);
                this.snapshotExpiries = expiry ? this.snapshotExpiries + 1 : 0;
                if (!expiry || this.snapshotExpiries > 1) {
                    this.nextProbeMs = performance.now() + this.backoffMs;
                    this.backoffMs = Math.min(this.backoffMs * 2, CONNECT_BACKOFF_MAX_MS);
                }
                throw error;
            }
        })();
        this.connectionPromise = connecting;
        void connecting
            .catch(() => {})
            .finally(() => {
                if (this.connectionPromise === connecting) this.connectionPromise = null;
            });
        return await this.waitForSharedConnection(connecting, deadline, signal);
    }

    private connectionBackoffError(): Error & { code?: string } {
        const remainingMs = Math.max(0, Math.ceil(this.nextProbeMs - performance.now()));
        const error = new Error(
            `daemon connection backoff active for another ${remainingMs} ms`,
        ) as Error & { code?: string };
        error.code = "EIDNARA_HOST_CONNECTION_BACKOFF";
        return error;
    }

    /** Returns the superseded connection's bounded teardown: cache eviction, then `closeAsync`. A client this transport retired earlier answers with that teardown. */
    private invalidateConnection(client: HostClient | null = this.client): Promise<void> {
        if (client && this.client !== client) {
            return this.teardowns.get(client) ?? Promise.resolve();
        }
        this.connectionGeneration += 1;
        this.connectionCertification = null;
        this.explicitDaemonId = undefined;
        const superseded = this.client;
        const supersededOptions = this.clientCacheOptions;
        this.client = null;
        this.clientCacheOptions = null;
        for (const [key, route] of this.routes) {
            route.releasePreparation?.();
            if (superseded)
                this.accountForLostRoute(key.slice(0, key.indexOf("\0")), superseded, route.route);
        }
        this.routes.clear();
        this.routeOpenings.clear();
        // A retained entry holds a resolved client whose channel owns a polling interval and two ring mappings, and `handshakeTimeoutMs` is deadline-derived, so reconnects do not reuse one entry.
        if (superseded && supersededOptions) {
            const teardown = evictProcessHostClient(supersededOptions, superseded).then(
                () => superseded.closeAsync().catch(() => undefined),
                () => undefined,
            );
            this.teardowns.set(superseded, teardown);
            return teardown;
        }
        return Promise.resolve();
    }
}

function isSnapshotDeadlineExpiry(error: unknown): boolean {
    return (
        error instanceof Error &&
        error.name === "ConnectionFileError" &&
        (error as { code?: unknown }).code === "deadline_expired"
    );
}

export const __moduleTransportTest = {
    CLOSURE_HARNESSES,
    DEFAULT_MODULE_ID,
    TRANSFORM_SEND_TIMEOUT_MS,
    isConnectionFailure,
    isStaleOrDeadRouteFailure,
    lockedHarnessClosure,
    managedCredentialSourceVersion,
};

/**
 * The daemon client every harness hands to the transform, tool backends, and session commands.
 * `connectionFile` undefined selects the default connection file for the current harness.
 */
export function createHostModuleClient(connectionFile: string | undefined): HostModuleClient {
    const transport = new HostModuleTransport(connectionFile);
    return {
        call: (args) => transport.call(args),
        deleteSession: (sessionId, projectRoot) => transport.deleteSession(sessionId, projectRoot),
        prepareSession: (sessionId, projectRoot, signal) =>
            transport.prepareSession(sessionId, projectRoot, signal),
        closeSession: (sessionId) => transport.closeSession(sessionId),
        hasSessionRoute: (sessionId) => transport.hasSessionRoute(sessionId),
        disconnect: () => transport.disconnect(),
    };
}

/** The daemon client plus the teardown its owner calls when the runtime that created it is disposed. A disposed runtime that only closed its sessions would leave the transport's socket, channel poller, and ring mappings cached for the process lifetime, and a reload with a different connection file would then hold one live transport per reload. */
export interface HostModuleClient extends RustModeModuleClient {
    disconnect(): void;
}
