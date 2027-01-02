import { realpathSync } from "node:fs";
import { resolve } from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { calledEndpoint, type ShownEndpoint } from "../../shared/bedrock";
import type { CaptureQueue } from "../../shared/capture-queue";
import { getDataDir } from "../../shared/data-path";
import { getHarness } from "../../shared/harness";
import {
    AdmissionClass,
    AwsSourceError,
    type AwsSourceSelection,
    armExpiryTimer,
    type BindIdentity,
    captureAwsSource,
    checkedProcessDaemon,
    closingProcessClients,
    DAEMON_GENERATION_CHANGED_CODE,
    Deadline,
    HostCallError,
    type HostClient,
    type HostClientOptions,
    isConsumerReconnectTransient,
    isHostCallError,
    isRetryableRouteOpenCode,
    leaseProcessHostClient,
    MODEL_EXECUTION_CREDENTIAL_NAMES,
    MODEL_EXECUTION_CREDENTIAL_VALUE_CAP_BYTES,
    MODEL_EXECUTION_PROVIDERS,
    Priority,
    type ProcessClientLease,
    type ProviderAddresses,
    processAwsSource,
    type RouteAnswer,
    type RouteHandle,
    type RouteTarget,
    SocketClosedError,
    SocketTimeoutError,
    StaleRouteHandleError,
    sameDaemonId,
    sourceBinding,
    sourceClaimVersion,
} from "../../shared/host-client";
import {
    type ConnectionOrigin,
    createManagedLifecyclePolicy,
    type NativeStartupEnvelope,
    resolveConnectionOrigin,
    type StorageReadiness,
    WaiterDetachedError,
} from "../../shared/host-lifecycle";
import { evaluateWire } from "../../shared/host-lifecycle/compatibility";
import {
    type DaemonResultV1,
    isDaemonReason,
    isPersistentStartRefusal,
    remediationForReason,
} from "../../shared/host-lifecycle/contract";
import {
    bedrockEndpointObservation,
    memoryCaptureObservation,
    withStartedSettings,
} from "../../shared/host-lifecycle/managed-policy";
import {
    type ConnectionFileSelector,
    connectionFilePath,
    defaultConnectionFilePath,
    defaultConnectionFileSelector,
    holdsFinishedCopy,
} from "../../shared/host-lifecycle/paths";
import { refusedRootObstacle } from "../../shared/host-lifecycle/policy";
import { startingEnvironment } from "../../shared/host-lifecycle/starting-environment";
import {
    unconfirmedDaemon,
    unconfirmedDaemonOf,
} from "../../shared/host-lifecycle/unconfirmed-daemon";
import { log, logFact } from "../../shared/logger";
import { type MovedAddresses, NOT_TOLD } from "../../shared/moved-address";
import type { NamedPerson } from "../../shared/named-person";
import { networkNotice } from "../../shared/network-report";
import {
    type AddressSource,
    askAddresses,
    bedrockByVariable,
    movedAddresses,
    namesOf,
    sourceFor,
    startedWith,
    statedAddresses,
} from "../../shared/provider-address";
import { isRecord } from "../../shared/record-type-guard";
import type { Withheld } from "../../shared/runner-notice";
import {
    CLOSURE_HARNESSES,
    type ClosureHarness,
    type HarnessClosure,
    lockedHarnessClosures,
    type RunnerOffer,
    runnerOffer,
} from "../../shared/runner-offer";
import { withTimeout } from "../../shared/with-timeout";
import type { ModuleMethod } from "./module-wire";
import type { RustModeModuleClient } from "./transform-session-client";

const DEFAULT_MODULE_ID = "context";
const CONNECT_BACKOFF_INITIAL_MS = 1_000;
const CONNECT_BACKOFF_MAX_MS = 30_000;
const HANDSHAKE_TIMEOUT_MS = 2_000;
/** How long a prompt, a pass or its boundary look, waits in all while the daemon is silent. */
const PROMPT_WAIT_MS = 250;
/** The same where it comes inside the pause: time for a dial or an opening that is about to end. */
const PAUSED_PROMPT_WAIT_MS = 25;
/** Of a call that the pause behind a failed start or dial refused. Nothing of it was sent. */
export const CONNECTION_BACKOFF_CODE = "EIDNARA_HOST_CONNECTION_BACKOFF";
const MODULE_SEND_TIMEOUT_MS = 15_000;
export const TRANSFORM_SEND_TIMEOUT_MS = 5_000;
/** Consumers use this deadline for the module's exported `history_summarizer::MAX_WRAPUP_REQUEST_BUDGET`. */
export const MAX_WRAPUP_REQUEST_BUDGET_MS = 3_800_000;
const SERIAL_LANE_MAX_WAITERS = 16;
const SERIAL_LANE_MAX_WAITERS_PER_SESSION = 8;
const SERIAL_LANE_MIN_REMAINING_MS = 25;
const CANONICAL_ROOT_CACHE_MAX_ENTRIES = 256;
const ROUTE_OPEN_RETRY_BASE_MS = 100;
const ROUTE_OPEN_RETRY_CAP_MS = 2_000;
/** How long an opening of a route waits and begins tries, whoever waits for it. A try that is written goes on past it, to the end of the time that the client gives each try from its start. */
const ROUTE_OPENING_BUDGET_MS = 30_000;
/** How long the next route of a session waits for the close of the one that it replaces, whose requests can take longer. */
const REPLACED_ROUTE_WAIT_MS = 500;

/** Settles with `closing`, and at the latest {@link REPLACED_ROUTE_WAIT_MS} from now. */
const closedSoon = (closing: Promise<unknown>): Promise<unknown> =>
    withTimeout(closing, REPLACED_ROUTE_WAIT_MS, "the route is still open").catch(() => undefined);

/** The client's own timer for a request stands this far behind the call's deadline, so that the deadline decides. */
const REQUEST_TIMER_MARGIN_MS = 1_000;

export interface ManagedDemandResult {
    ok: boolean;
    reason: string;
    /** The daemon's state behind a refused start. */
    state?: string;
    checks?: DaemonResultV1["checks"];
    storage: StorageReadiness | null;
    /** `false` where no daemon said so: the look for the store failed. */
    storageReported?: boolean;
    authenticatedDaemonId?: Uint8Array;
}

type RefusedDemand = Pick<ManagedDemandResult, "reason" | "state" | "checks">;

export interface ManagedDemandStart {
    (request: {
        origin: ConnectionOrigin;
        capability: "context" | "local_embeddings";
        signal?: AbortSignal;
        deadlineMs?: number;
        startupEnvelope?: NativeStartupEnvelope;
        /** Hears that the start was refused after this caller had let go of it. Without it nobody is told of that. */
        onLateRefusal?: (refused: RefusedDemand) => void;
    }): Promise<ManagedDemandResult>;
    /** Reports a refused default root, with where it was refused, through the startup announcer without preparing a launch. */
    reportRefusedRoot?: (obstacle?: string) => void;
    /** Reports that the daemon the user's connection file names is of another build. A managed one is judged by the start check. */
    reportForeignDaemon?: () => void;
    /** Reports that the user's connection file is not there. A file that is refused, or whose daemon is gone, is no such case. */
    reportAbsentConnectionFile?: (file: string) => void;
}

export interface HostModuleTransportOptions {
    connectionFile?: string;
    moduleId?: string;
    requestTimeoutMs?: number;
    demandStart?: ManagedDemandStart;
    onRouteAnswer?: RouteAnswerListener;
    /**
     * Where the harness of the one instance that this transport serves sends its calls. Without it the transport serves
     * several, and looks for the instance of the session's directory.
     */
    addresses?: AddressSource;
}

/**
 * Receives what the host answered about each route that opens, beside the handle, and the addresses that the route
 * claimed. A route that opens before these are known has none, and no comparison of credentials, but it has that of what it
 * stated.
 */
export type RouteAnswerListener = (
    answer: RouteAnswer,
    daemonId: Uint8Array | undefined,
    addresses: MovedAddresses | undefined,
) => void;

export interface LazyManagedDemandStartOptions {
    declaringModuleUrl: string;
    parentPackageName: string;
    /** Receives the reason, remediation, and shared attempt of every refused start, the daemon's state behind it, and what the policy's `obstacle` says of it. */
    onRefusal?: (
        reason: string,
        remediation: string | null,
        attempt?: object,
        state?: string,
        obstacle?: string,
    ) => void;
    /** The caller invokes `onStorageUnavailable` only when the daemon reports storage as `unavailable`. */
    onStorageUnavailable?: () => void;
    onForeignDaemon?: () => void;
    onAbsentConnectionFile?: (file: string) => void;
    /** Receives the {@link networkNotice} of a daemon that reaches the providers by another way than this process. */
    onNetworkNotice?: (notice: string) => void;
    /** Receives the directory of the store where a start found none and begins one, also of a start whose caller has left. */
    onNewStore?: (directory: string) => void;
    /** The environment that decides how the daemon's model calls reach a provider; by default the one this process was started with. */
    startedEnvironment?: () => Readonly<Record<string, string | undefined>>;
}

let configuredManagedDemandStart: ManagedDemandStart | undefined;
let configuredPerson: NamedPerson | undefined;

/** The providers that a route claims as called elsewhere: those in `addresses`, and each one while these are not known. */
const movedProviders = (addresses: MovedAddresses | undefined): readonly string[] =>
    addresses === undefined ? MODEL_EXECUTION_PROVIDERS : Object.keys(addresses);

/** What a route shows of the harness's addresses: those that its claims stand for, and what it states to the host. */
interface ShownAddresses {
    /** `undefined` while the harness has not said. */
    readonly addresses: MovedAddresses | undefined;
    readonly stated: ProviderAddresses;
    /** {@link AddressSource.names} */
    readonly names: string | undefined;
}

/**
 * The version of what a route claims by `env` and `addresses`, and of what it states. While the addresses are not known it
 * claims as if each provider were moved, and an answer that names all of them has a version of its own, or nobody would be
 * told of it. The same holds for Bedrock while the daemon has not told its address. The models that are named count as
 * well: the statement is made by these, and the daemon reviews nothing by one that the route's bind did not know beside
 * another one of its provider.
 */
function claimVersion(
    env: Record<string, string | undefined>,
    { addresses, stated, names }: ShownAddresses,
): string {
    const version = managedCredentialSourceVersion(env, movedProviders(addresses));
    const shown = [version, ...Object.entries(stated).flat(), names].join(" ");
    if (addresses === undefined) return `unknown ${shown}`;
    return Object.values(addresses).includes(NOT_TOLD) ? `not told ${shown}` : shown;
}

/** The address that each daemon took for Pi's calls to Bedrock at its start, by the daemon's id. It keeps that one. */
const bedrockEndpoints = new Map<string, ShownEndpoint>();
const BEDROCK_QUESTION_MS = 2_000;
const QUEUE_QUESTION_MS = 500;

type Ask = <T>(question: Promise<T>) => Promise<T>;

/** The metrics of `host.status` over `client`, or `undefined` of a daemon that does not answer in `timeoutMs`. */
async function hostMetrics(
    client: HostClient,
    timeoutMs: number,
    expectedDaemonId: Uint8Array | undefined,
    ask: Ask,
): Promise<Record<string, unknown> | undefined> {
    try {
        const status = client.hostStatus({
            timeoutMs,
            ...(expectedDaemonId ? { expectedDaemonId } : {}),
        });
        return (await ask(status)).metrics;
    } catch {
        return undefined;
    }
}

/**
 * The address that the daemon behind `client` calls Bedrock at. `undefined` of one that does not answer, or has not
 * measured its model calls yet: it is asked again at the next call.
 */
async function bedrockEndpointOf(
    client: HostClient,
    timeoutMs: number,
    expectedDaemonId: Uint8Array | undefined,
    ask: Ask,
): Promise<ShownEndpoint | undefined> {
    const daemon = () => Buffer.from(client.authenticated?.daemonId ?? []).toString("hex");
    let endpoint = bedrockEndpoints.get(daemon());
    if (endpoint === undefined) {
        // Of one that does not answer, the route that opens next has the words: it meets the same daemon.
        const metrics = await hostMetrics(client, timeoutMs, expectedDaemonId, ask);
        endpoint = metrics && bedrockEndpointObservation(metrics);
        if (endpoint !== undefined && daemon() !== "") bedrockEndpoints.set(daemon(), endpoint);
    }
    return endpoint;
}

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
 * that capture whichever credential snapshot `env` carries. `moved` are the providers that the harness calls elsewhere.
 */
export function managedCredentialSourceVersion(
    env: Record<string, string | undefined>,
    moved: readonly string[] = [],
): string {
    const harness = getHarness();
    return harness === "opencode" || harness === "pi"
        ? sourceClaimVersion(harness, env, managedAwsSource(process.env), moved)
        : "";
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

/** Why this process has no files of a pinned release to offer a daemon; `undefined` where it offers some. */
export function withheldRunner(harness: ClosureHarness): Withheld | undefined {
    return runnerOffer(
        lockedHarnessClosures(harness),
        process.execPath,
        process.argv[1],
        realpathSync.native,
        process.versions.node,
    ).withheld;
}

const loggedOffers = new Set<string>();

/** Says in the log once per process what a harness offers a daemon. */
function logOffer(harness: ClosureHarness, what: string): void {
    const line = `[managed-start] ${harness} ${what}`;
    if (loggedOffers.has(line)) return;
    loggedOffers.add(line);
    log(line);
}

const logWithheldCandidate = (harness: ClosureHarness, reason: string): void =>
    logOffer(harness, `offers no files of the pinned release: ${reason}`);

export function buildManagedStartupEnvelope(
    parentPackageName: string,
    env: Record<string, string | undefined> = process.env,
    executable: string = process.execPath,
    entrypoint: string | undefined = process.argv[1],
    resolvePath: (path: string) => string = realpathSync.native,
    interpreterVersion: string = process.versions.node,
    reportWithheld: (harness: ClosureHarness, reason: string) => void = logWithheldCandidate,
    closuresOf: (harness: ClosureHarness) => HarnessClosure[] = lockedHarnessClosures,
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
    let candidate: RunnerOffer["candidate"];
    if (harness !== null) {
        const offer = runnerOffer(
            closuresOf(harness),
            executable,
            entrypoint,
            resolvePath,
            interpreterVersion,
        );
        candidate = offer.candidate;
        if (offer.withheld !== undefined) reportWithheld(harness, offer.withheld.reason);
        else if (offer.passedOver !== undefined)
            logOffer(harness, `offers what setup fetched, and not its own: ${offer.passedOver}`);
        else logOffer(harness, "offers its own files");
    }
    const opencode = harness === "opencode" ? candidate : undefined;
    const pi = harness === "pi" ? candidate : undefined;
    return {
        schema: 2,
        ...(opencode === undefined ? {} : { opencode }),
        ...(pi === undefined ? {} : { pi }),
        ...binding,
    };
}

let leftOutRunner: string | undefined;

/** Why the daemon took no runner from the latest managed start of this process, where that start says so. */
export function runnerLeftOut(): string | undefined {
    return leftOutRunner;
}

export function createLazyManagedDemandStart(
    options: LazyManagedDemandStartOptions,
): ManagedDemandStart {
    let policy: ReturnType<typeof createManagedLifecyclePolicy> | undefined;
    const start: ManagedDemandStart = async (request): Promise<ManagedDemandResult> => {
        // The caller's time runs from here. Preparation is synchronous and can outlast it, as where a busy disk syncs the launcher's copy; `demandStart` then begins the start and lets the caller go.
        const cameAt = performance.now();
        const attempt = policy?.hasLaunchTarget
            ? policy
            : createManagedLifecyclePolicy({
                  mode: "mutating",
                  declaringModuleUrl: options.declaringModuleUrl,
                  parentPackageName: options.parentPackageName,
                  startedEnvironment: options.startedEnvironment,
              });
        if (attempt.hasLaunchTarget) policy = attempt;
        let startupEnvelope: NativeStartupEnvelope;
        let started: Readonly<Record<string, string | undefined>>;
        try {
            started = (options.startedEnvironment ?? startingEnvironment)();
            startupEnvelope =
                request.startupEnvelope ??
                withStartedSettings(
                    buildManagedStartupEnvelope(options.parentPackageName),
                    started,
                );
        } catch (error) {
            const code = (error as { code?: unknown } | null)?.code;
            if (typeof code === "string") options.onRefusal?.(code, null);
            throw error;
        }
        const tellRefusal = (result: DaemonResultV1, shared?: object): void =>
            options.onRefusal?.(
                result.reason,
                result.remediation ?? null,
                shared,
                result.state,
                attempt.obstacle(result),
            );
        const { onLateRefusal, ...asked } = request;
        const outcome = await attempt
            .demandStart({ ...asked, cameAt, startupEnvelope, onNewStore: options.onNewStore })
            .catch((error: unknown) => {
                if (onLateRefusal && error instanceof WaiterDetachedError)
                    // The pause comes ahead of the notice, which can fail. No caller is left to hear of either.
                    void error.start
                        ?.then(
                            (result) => {
                                if (result.ok) return;
                                onLateRefusal(result);
                                return tellRefusal(result, error.start);
                            },
                            // What the policy says of such a start to a caller that still waits.
                            () => onLateRefusal({ reason: "startup_timeout" }),
                        )
                        .catch(() => log.warn("[managed-start] a refused start was not told"));
                throw error;
            });
        if (!outcome.result.ok) {
            tellRefusal(outcome.result, outcome.attempt);
        } else {
            leftOutRunner = outcome.result.checks.find(
                ({ id }) => id === "artifact.harness_copy",
            )?.reason;
            if (outcome.storage === "unavailable" && outcome.storageReported === true) {
                options.onStorageUnavailable?.();
            } else {
                const harness = harnessForParentPackage(options.parentPackageName);
                const notice = networkNotice(outcome.result, started, harness, process.env);
                if (notice !== undefined) options.onNetworkNotice?.(notice);
            }
        }
        return {
            ok: outcome.result.ok,
            reason: outcome.result.reason,
            state: outcome.result.state,
            checks: outcome.result.checks,
            storage: outcome.storage,
            ...(outcome.storageReported === undefined
                ? {}
                : { storageReported: outcome.storageReported }),
            ...(outcome.authenticatedDaemonId === undefined
                ? {}
                : { authenticatedDaemonId: outcome.authenticatedDaemonId }),
        };
    };
    start.reportRefusedRoot = (obstacle) => {
        const reason = "data_dir_insecure";
        const remediation = remediationForReason(reason);
        options.onRefusal?.(reason, remediation, undefined, "unavailable", obstacle);
    };
    start.reportForeignDaemon = () => options.onForeignDaemon?.();
    start.reportAbsentConnectionFile = (file) => options.onAbsentConnectionFile?.(file);
    return start;
}

export function configureManagedDemandStart(demandStart: ManagedDemandStart | undefined): void {
    configuredManagedDemandStart = demandStart;
}

/**
 * Names the person that the user configuration names, or nobody, for each route that this process opens from now on. A
 * route that is open keeps the name it was opened with.
 */
export function configurePrincipal(person: NamedPerson | undefined): void {
    configuredPerson = person;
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
                "route_gone",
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
    "deadline_expired",
    "aborted",
    "control_body_too_large",
    "frame_body_too_large",
    "invalid_max_stream_items",
]);

/** The code of a {@link refusedRoute}. */
const ROUTE_REFUSED_CODE = "route_refused";

function isConnectionFailure(error: unknown): boolean {
    // The daemon said this over a connection that works, and its words can still read like a lost one.
    if (isHostCallError(error) && error.code === ROUTE_REFUSED_CODE) return false;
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

/** Whether the daemon had the call that failed with `error`. It was up then, and may have done what the call asks. */
export const wasSent = (error: unknown): boolean => hostCallErrorKind(error) === "outcome_unknown";

function errorCodeOf(error: unknown): string | undefined {
    if (isRecord(error) && typeof error.code === "string") return error.code;
    return undefined;
}

/** What calls failed with ahead of their request, as where a route did not open: the daemon had the opening, and not the call. */
const routeFailures = new WeakSet<object>();
/** The codes of a sent call whose time ran out, the client's own timer among them, that a wait's end cut off, or whose
 * connection was lost. */
const UNANSWERED: ReadonlySet<string> = new Set([
    "request_deadline",
    "deadline_expired",
    "connection_dropped",
    "generation_retired",
    "write_failed",
    "aborted",
]);
/**
 * Whether the call that failed with `error` got no answer: nothing came back in the time of a call that was sent, its
 * connection was lost, or a start check met a running daemon that did not answer. It holds in the pause behind that too.
 */
export function gotNoAnswer(error: unknown): boolean {
    if (!isRecord(error)) return false;
    if (error.code === CONNECTION_BACKOFF_CODE) return gotNoAnswer(error.behind);
    if (error.isUnanswered === true) return true;
    if (routeFailures.has(error)) return false;
    return wasSent(error) && UNANSWERED.has(String(error.code));
}

/**
 * The codes of a daemon that has no place or no time now, or whose store is not open yet, and of a call whose time ran out
 * ahead of its sending. A store that did not open at all is the start check's to tell, by another word.
 */
const PASSING: ReadonlySet<string> = new Set([
    CONNECTION_BACKOFF_CODE,
    "deadline_expired",
    "queue_full",
    "replaced_during_read",
    "server_busy",
    "store_unavailable",
]);
/** The name of the error of a call that has to wait and finds each place taken, in its own lane or over all sessions. The file system has the code `EBUSY` too. */
const LANE_FULL = "ModuleLaneFullError";
/** Whether `error` refused the call for want of a place in its lane, ahead of any send. */
export function isLaneFull(error: unknown): boolean {
    return error instanceof Error && error.name === LANE_FULL && errorCodeOf(error) === "EBUSY";
}
/**
 * Whether `error` refused the call ahead of any work for a place that comes free by itself: in the session's lane, in the
 * ring to the daemon, or behind the pages of another pass. The connection is sound, so it is no failure of that.
 */
function isOutOfPlace(error: unknown): boolean {
    const code = errorCodeOf(error);
    if (isHostCallError(error))
        return error.kind === "terminal"
            ? code === "authority_transform_page_in_progress"
            : error.kind === "not_sent" && code === "ring_full";
    return isLaneFull(error);
}
const NO_ANSWER = new HostCallError("outcome_unknown", "no answer in time", "request_deadline");
/** What the native addon says of a dial that no daemon took up, or that another one answered. It gives no code. */
const DIAL_FAILED = /^shared-memory (?:setup failed|identity mismatch)/;
const DAEMON_FULL = /^shared-memory setup failed: the daemon serves as many connections as it can/;

/** What a failed call says of the same one a moment later. */
export type Later =
    /** The daemon is on its way up. */
    | "starting"
    /** Nothing answered, and the next call can be answered. */
    | "absent"
    /** The daemon has no place until another client closes. */
    | "full"
    /** The start has failed for a reason that stays until somebody acts. */
    | "failed";

/** `undefined` for a failure that says nothing of the daemon, or one that no waiting mends. */
export function answersLater(error: unknown): Later | undefined {
    if (error instanceof WaiterDetachedError) return error.isOfStartup ? "starting" : "absent";
    const code = errorCodeOf(error) ?? "";
    // The failure that began the pause says more than the pause.
    if (code === CONNECTION_BACKOFF_CODE && isRecord(error) && error.behind)
        return answersLater(error.behind);
    // A call that the daemon answered can fail under a word that a refused start has too.
    if (!isHostCallError(error) && isDaemonReason(code)) {
        if (code === "connections_full") return "full";
        if (isRecord(error) && error.isUnobserved === true) return "absent";
        if (isPersistentStartRefusal(code)) return "failed";
        return remediationForReason(code) === "wait_and_retry" ? "starting" : "absent";
    }
    const said = error instanceof Error ? error.message : "";
    if (DAEMON_FULL.test(said)) return "full";
    return PASSING.has(code) ||
        isRetryableRouteOpenCode(code) ||
        DIAL_FAILED.test(said) ||
        isOutOfPlace(error) ||
        isConnectionFailure(error)
        ? "absent"
        : undefined;
}

/**
 * Whether a failed call of the session, by what {@link answersLater} says of it, met a daemon that is not up yet. Where
 * a route of the session stands, only the word of a start says so. A client that cannot tell of routes says nothing.
 */
export function isNotUp(
    client: { hasSessionRoute?(sessionId: string): boolean },
    sessionId: string,
    later: Later | "unasked" | undefined,
): boolean {
    if (!client.hasSessionRoute) return false;
    return later === "starting" || (later === "absent" && !client.hasSessionRoute(sessionId));
}

/** The facade throws `HostCallError` only before any body write. */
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
export function untilAborted<T>(
    operation: Promise<T>,
    signal: AbortSignal | undefined,
): Promise<T> {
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
    /** {@link OpeningRoute.person} */
    person: NamedPerson | undefined;
}

/** What an attempt runs on: a client, the daemon that a start check named for it, and this transport's hold on it. */
interface CertifiedConnection extends ConnectionCertification {
    client: HostClient;
    lease: ProcessClientLease | null;
    /** `connectionGeneration` when this transport took the client. Another value means that it has let go of it since. */
    generation: number;
}

interface EnsuredRoute extends CertifiedConnection {
    route: RouteHandle;
    routeKey: string;
    /** The root the route was opened with; a body's `project_root` in the caller's spelling is sent as this. */
    projectRoot: string;
    /** {@link OpeningRoute.person} */
    person: NamedPerson | undefined;
}

/**
 * `expectedDaemonId` is absent when no lifecycle owner certifies identity, as with an explicit connection file. A connection keeps the one that it was taken for, so a turnover cannot remove the fence between a route's opening and the send of a body.
 */
interface ConnectionCertification {
    expectedDaemonId?: Uint8Array;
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

/** A question to the daemon: when it was put, and how many words of the daemon had come by then. */
type Question = { at: number; words: number };

interface SerialLaneWaiter {
    signal?: AbortSignal;
    deadline: Deadline;
    resolve: (release: () => void) => void;
    reject: (error: unknown) => void;
    onAbort: () => void;
    unwatch?: () => void;
    settled: boolean;
}

interface SerialLane {
    active: boolean;
    waiters: SerialLaneWaiter[];
    /** Incremented by `closeSession`; a call that observes a change must not replay its body. */
    closeEpoch: number;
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
    /** The person that the route names, as configured when its opening began. */
    person: NamedPerson | undefined;
    /** Settles with the close of the route that this one replaces, or once {@link closedSoon} waits no longer. */
    replaced?: Promise<unknown>;
}

/** Whether `method` is a tool facade of the daemon, whose body names it by `name` and has `arguments`. */
const isFacade = (method: ModuleMethod): boolean =>
    method === "eidnara_note" || method === "eidnara_search";

export function isModuleCallBodyValid(method: ModuleMethod, body: unknown): boolean {
    if (!isRecord(body)) return false;
    if (isFacade(method)) {
        const keys = Object.keys(body);
        return keys.length === 2 && body.name === method && isRecord(body.arguments);
    }
    return body.method === method;
}

/** The transport's own use of a connection ended while an attempt ran: it was closed, or took another. Nothing was sent. */
class ConnectionTurnoverError extends Error {
    readonly code = "ECONNRESET";
}

const DAEMON_CHANGED = "daemon changed after lifecycle compatibility validation";

/** The start check of a call named another daemon than the connection that the call was to join. Other calls can go on using that connection. */
class CheckConflictError extends ConnectionTurnoverError {}

/** The ways to end a lease, by what becomes of the client that other transports hold as well. */
type LetGo = "release" | "disown" | "retire";

function detached(stage: string): WaiterDetachedError {
    return new WaiterDetachedError("deadline", `module transport deadline expired ${stage}`);
}

/** What the callers of an opening are told when its time is over: `last`, with which the daemon refused the route until then. A route that the host took back says nothing of the connection. */
function refusedRoute(last: HostCallError): HostCallError {
    if (!isConnectionFailure(last)) return last;
    return new HostCallError(
        "terminal",
        `the daemon took the module route back each time: ${last.message}`,
        ROUTE_REFUSED_CODE,
    );
}

/**
 * The lanes of a session. A call that hands out or takes back capture work can wait on the daemon's store for seconds, and
 * one that offers messages to capture on the user's configuration file. No request of the session needs the answer. Such
 * calls keep their order among themselves in two lanes of their own, so that no other call queues behind one, and no
 * message waits for the work. The same holds for what the user asks by a command that waits on that file: a status that
 * looks at it, and the drop of what waits. No prompt queues behind these here. In the daemon all of them share one store.
 */
function lanesOf(sessionId: string) {
    return {
        calls: sessionId,
        offers: `${sessionId}\0offers`,
        capture: `${sessionId}\0capture`,
        asked: `${sessionId}\0asked`,
    };
}

function laneFor(sessionId: string, method: ModuleMethod, body: unknown): string {
    const { calls, offers, capture, asked } = lanesOf(sessionId);
    if (method === "memory.capture") return offers;
    if (method === "memory.capture.drop") return asked;
    if (method === "session.status" && isRecord(body) && body.looks === true) return asked;
    return method === "memory.capture.next" || method === "memory.capture.submit" ? capture : calls;
}

export class HostModuleTransport {
    private connectionFile: string | null;
    private readonly selectDefaultConnectionFile: ConnectionFileSelector | undefined;
    private readonly connectionOrigin: ConnectionOrigin;
    private readonly demandStart: ManagedDemandStart | undefined;
    private readonly moduleId: string;
    private readonly requestTimeoutMs: number;
    private readonly onRouteAnswer: RouteAnswerListener | undefined;
    private readonly addresses: AddressSource | undefined;
    private client: HostClient | null = null;
    /** This transport's part in `client`, which other transports of the process can hold as well. */
    private lease: ProcessClientLease | null = null;
    private routes = new Map<string, CachedRoute>();
    private routeOpenings = new Map<string, OpeningRoute>();
    /** The requests that are under way on each route. One that was given up counts until its cleanup has ended. */
    private readonly requestsOn = new WeakMap<RouteHandle, Set<Promise<unknown>>>();
    private canonicalRootCache = new Map<string, string>();
    // `sessionLanes` preserves request order within each lane of `lanesOf` while independent sessions overlap.
    // Both the aggregate and per-session counts cap queued work; active calls are not waiters.
    private sessionLanes = new Map<string, SerialLane>();
    private queuedLaneWaiters = 0;
    private wrapupSessions = new Map<string, number>();
    /** Asks of each call under way whether its session is still open. */
    private readonly callsUnderWay = new Map<() => boolean, string>();
    private ended = false;
    private startsNone = false;
    private nextProbeMs = 0;
    /** What began the time until then. */
    private failure: unknown;
    /** A question ran out of a caller's time, and the daemon has given no word since. */
    private isSilent = false;
    private words = 0;
    /** The last question on the way to a route: a start check, a dial, the daemon's build or the opening. */
    private reaching: Question | undefined;
    /** The prompts' own pause. It shortens their waits and holds back no attempt. */
    private promptPauseUntil = 0;
    /** The one prompt that asks over a silent connection. */
    private asker: Deadline | undefined;
    /** The most that a prompt which left early had left of its own time, until the daemon is heard. */
    unusedMs = 0;
    /** Of each prompt's deadline: when it ends while the daemon is silent, and whether it came outside the pause. */
    private readonly shortEnds = new WeakMap<Deadline, { at: number; isWhole: boolean }>();
    private readonly watches = new Set<() => void>();
    // A caller that joins the in-flight dial inherits the dial's demand certification.
    // A caller that joins the in-flight dial does not demand certification again.
    private connectionPromise: Promise<CertifiedConnection> | null = null;
    /** The finished start checks of the calls that joined the dial under way. A dial that reaches the daemon of one has a use as long as that call waits. */
    private waitingChecks: { daemonId: Uint8Array; waits: () => boolean }[] = [];
    /** The last connect that failed. Two dials of this transport can wait for one connect, and its failure counts once. */
    private failedConnect: Promise<HostClient> | undefined;
    private backoffMs = CONNECT_BACKOFF_INITIAL_MS;
    /** Consecutive dials whose connection-file snapshot deadline expired since the last success. */
    private snapshotExpiries = 0;
    private connectionGeneration = 0;
    /**
     * What the start check behind `client` said; `null` without a client.
     * An absent `expectedDaemonId` marks a passive connection with no lifecycle owner.
     * A passive connection has no lifecycle owner that can name a daemon.
     * A passive connection remains reusable because no daemon identity exists to re-check.
     */
    private connectionCertification: ConnectionCertification | null = null;
    /** The daemon that this transport has met over `client`; absent until the client names one. */
    private metDaemonId: Uint8Array | undefined;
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
        this.selectDefaultConnectionFile =
            options.connectionFile === undefined
                ? defaultConnectionFileSelector(getDataDir)
                : undefined;
        this.connectionFile =
            options.connectionFile ?? this.selectDefaultConnectionFile?.() ?? null;
        this.moduleId = options.moduleId ?? DEFAULT_MODULE_ID;
        this.requestTimeoutMs = options.requestTimeoutMs ?? MODULE_SEND_TIMEOUT_MS;
        this.demandStart = options.demandStart ?? configuredManagedDemandStart;
        this.onRouteAnswer = options.onRouteAnswer;
        this.addresses = options.addresses;
    }

    /** If the listener throws, the user gets no notice, and the route is used all the same. */
    private reportAnswer(
        client: HostClient,
        route: RouteHandle,
        addresses: MovedAddresses | undefined,
    ): void {
        try {
            const { harnessUnavailable, addressDifferences } = route;
            const answer = addresses ? route : { harnessUnavailable, addressDifferences };
            this.onRouteAnswer?.(answer, client.authenticated?.daemonId, addresses);
        } catch (error) {
            log("[eidnara] notice about a route's answer failed:", error);
        }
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

    private sessionClosedError(sessionId: string): Error & { code?: string } {
        const error = new Error(
            `module transport session ${sessionId} was closed while the call was in flight`,
        ) as Error & { code?: string };
        error.code = "session_closed";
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

    private cleanupLane(laneKey: string, lane = this.sessionLanes.get(laneKey)): void {
        if (!lane || lane.active || [...this.callsUnderWay.values()].includes(laneKey)) return;
        if (lane.waiters.length === 0 && this.sessionLanes.get(laneKey) === lane) {
            this.sessionLanes.delete(laneKey);
        }
    }

    private laneRelease(laneKey: string, lane: SerialLane): () => void {
        let released = false;
        return () => {
            if (released) return;
            released = true;
            lane.active = false;
            this.dispatchNextLaneWaiter(laneKey, lane);
        };
    }

    private dispatchNextLaneWaiter(laneKey: string, lane: SerialLane): void {
        if (lane.active) return;
        while (lane.waiters.length > 0) {
            const waiter = lane.waiters.shift();
            if (!waiter) continue;
            this.queuedLaneWaiters = Math.max(0, this.queuedLaneWaiters - 1);
            if (waiter.settled) continue;
            waiter.settled = true;
            waiter.unwatch?.();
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
            waiter.resolve(this.laneRelease(laneKey, lane));
            return;
        }
        this.cleanupLane(laneKey, lane);
    }

    private queueFullError(): Error & { code?: string } {
        const error = new Error("module transport queue is full") as Error & { code?: string };
        error.name = LANE_FULL;
        error.code = "EBUSY";
        return error;
    }

    private acquireCorrectnessLane(
        laneKey: string,
        signal: AbortSignal | undefined,
        deadline: Deadline,
    ): Promise<() => void> {
        if (signal?.aborted) {
            return Promise.reject(signal.reason ?? new Error("module transport call aborted"));
        }
        if (deadline.remainingMs() < SERIAL_LANE_MIN_REMAINING_MS) {
            return Promise.reject(this.laneTimeoutError());
        }
        const lane: SerialLane = this.sessionLanes.get(laneKey) ?? {
            active: false,
            waiters: [],
            closeEpoch: 0,
        };
        this.sessionLanes.set(laneKey, lane);
        if (!lane.active && lane.waiters.length === 0) {
            lane.active = true;
            return Promise.resolve(this.laneRelease(laneKey, lane));
        }
        if (
            this.queuedLaneWaiters >= SERIAL_LANE_MAX_WAITERS ||
            lane.waiters.length >= SERIAL_LANE_MAX_WAITERS_PER_SESSION
        ) {
            return Promise.reject(this.endOf(deadline, this.queueFullError()));
        }
        return new Promise<() => void>((resolve, reject) => {
            const waiter = {} as SerialLaneWaiter;
            const removeAndReject = (error: unknown): void => {
                if (waiter.settled) return;
                waiter.settled = true;
                waiter.unwatch?.();
                signal?.removeEventListener("abort", waiter.onAbort);
                const index = lane.waiters.indexOf(waiter);
                if (index >= 0) {
                    lane.waiters.splice(index, 1);
                    this.queuedLaneWaiters = Math.max(0, this.queuedLaneWaiters - 1);
                }
                reject(error);
                this.cleanupLane(laneKey, lane);
            };
            waiter.signal = signal;
            waiter.deadline = deadline;
            waiter.resolve = resolve;
            waiter.reject = reject;
            waiter.settled = false;
            waiter.onAbort = () =>
                removeAndReject(signal?.reason ?? new Error("module transport call aborted"));
            waiter.unwatch = this.watch(deadline, () =>
                removeAndReject(this.endOf(deadline, this.laneTimeoutError())),
            );
            if (waiter.settled) return;
            signal?.addEventListener("abort", waiter.onAbort, { once: true });
            lane.waiters.push(waiter);
            this.queuedLaneWaiters += 1;
        });
    }

    async call(args: {
        sessionId: string;
        projectRoot: string;
        method: ModuleMethod;
        /** Sent as given, but for a `project_root` equal to this call's `projectRoot`, which is sent as the root the route was opened with, unless that root holds the replacement character U+FFFD.  Its `method` and `looks` are read as the call is made. Its other members are read at the send, behind the opening of the route and again at a replay, so one of those that is a getter gives what stands then. */
        body: unknown;
        signal?: AbortSignal;
        /** `call()` does not retry after reconnecting; callers rebuild for the new connection. */
        generationSensitive?: boolean;
        /** The connection generation the body was built under. Checked after lane admission and route settlement, right before the send, so a turnover that lands while this call waits in the session lane returns `connection_generation_changed` instead of delivering the body to the new connection. */
        expectedGeneration?: number;
        /** The name that the route has to be opened with. Without this member no name is asked for, and `{ name: undefined }` asks for a route that names nobody. A route of another name is answered as another generation is, also where the generation is the same, and the body is not sent. */
        expectedPerson?: { name: string | undefined };
        /** Producer-backed calls can outlive the default transport budget. */
        timeoutMs?: number;
        /** The boundary look of a request that waits for the daemon. It has its whole time, whatever the silence. */
        isWaitedFor?: boolean;
        /** Asked in the moment ahead of each send, a replay's too. A `false` ends the call with nothing sent. */
        mayGo?: () => boolean;
    }): Promise<unknown> {
        // Deadline and wrapup policy key off `args.method`; a facade's body uses name/arguments instead of a method discriminator.
        if (!isModuleCallBodyValid(args.method, args.body)) {
            throw new TypeError(
                isFacade(args.method)
                    ? `module transport ${args.method} body must be exactly { name: "${args.method}", arguments: {...} }`
                    : `module transport body must carry method ${JSON.stringify(args.method)}`,
            );
        }
        if (this.ended) throw this.sessionClosedError(args.sessionId);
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
        const isPrompt = args.method === "transform" || args.method === "transform.boundary";
        if (isPrompt && !args.isWaitedFor) this.limitPrompt(deadline);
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
        // A body that belongs to the connection is sent on that one alone. A call that names no generation means the one that
        // stands as it begins. The field is read, since the getter lets go of a lost client and names the connection behind it.
        // That holds for one call: a turnover between two pages is seen only where the caller names the first page's.
        const expectedGeneration =
            args.expectedGeneration ??
            (args.generationSensitive ? this.connectionGeneration : undefined);
        const expectedPerson = args.expectedPerson && { ...args.expectedPerson };
        const laneKey = laneFor(args.sessionId, args.method, args.body);
        // The epoch is read before lane admission so a close that lands while this call is queued is observed.
        const closeEpoch = this.sessionLanes.get(laneKey)?.closeEpoch ?? 0;
        const sessionClosedSinceStart = (): boolean =>
            (this.sessionLanes.get(laneKey)?.closeEpoch ?? 0) !== closeEpoch;
        const assertSessionOpen = (): void => {
            if (sessionClosedSinceStart()) throw this.sessionClosedError(args.sessionId);
        };
        const isOpen = (): boolean => !sessionClosedSinceStart();
        this.callsUnderWay.set(isOpen, laneKey);
        let releaseLane: (() => void) | undefined;
        /** The attempt of a prompt, which goes on where this one leaves. Until its end a close of the session finds it. */
        let behind: Promise<unknown> = Promise.resolve();
        try {
            releaseLane = await this.acquireCorrectnessLane(laneKey, args.signal, deadline);
        } catch (error) {
            finishWrapupTracking();
            this.callsUnderWay.delete(isOpen);
            this.cleanupLane(laneKey);
            throw error;
        }
        // An abort or an expiry behind the write creates a bounded cleanup ticket.
        // Either settles the caller promptly while the session lane remains fenced until the cleanup ticket resolves; the facade retires the generation when the ticket expires.
        let cleanupTicket: Promise<void> | null = null;
        try {
            // This layer uses the facade's replay-free routeOpen/request primitives and solely decides whether to resend a body.
            // This layer uses only the facade's replay-free `routeOpen`/`request` primitives, so it alone decides whether to resend a body.
            let replaySpent = false;
            let checksAnew = false;
            // What failed ahead of the replay.
            let failed: unknown;
            for (;;) {
                let ensuredRoute: EnsuredRoute | null = null;
                let requestInvoked = false;
                // Another holder can have closed the client, or it can have left the daemon that this transport met over it. The attempt begins without it then, and does not spend the replay on hearing of it. A body that belongs to a connection has to hear of the new one.
                if (!args.generationSensitive) this.letGoOfEnded();
                // The connection generation at the start of this attempt, and what the attempt runs on once it has it.
                const attemptGeneration = this.connectionGeneration;
                const connected: Partial<CertifiedConnection> = {};
                try {
                    if (args.signal?.aborted) {
                        throw args.signal.reason ?? new Error("module transport call aborted");
                    }
                    const isBehind = this.isSilent && this.shortEnds.has(deadline);
                    if (isBehind && this.client) {
                        // One prompt at a time asks over a silent connection, and none inside the pause. Others join an opening.
                        const isTaken = this.isPaused() || (this.asker ?? deadline) !== deadline;
                        const routeKey = () =>
                            `${args.sessionId}\0${this.canonicalRoot(args.projectRoot)}`;
                        if (isTaken && !this.routeOpenings.has(routeKey())) {
                            this.unusedMs = Math.max(this.unusedMs, deadline.remainingMs());
                            throw this.connectionBackoffError();
                        }
                        this.asker ??= deadline;
                    }
                    const opening = this.ensureRoute(
                        args.sessionId,
                        args.projectRoot,
                        isBehind ? Deadline.start(this.requestTimeoutMs) : deadline,
                        isBehind ? undefined : args.signal,
                        assertSessionOpen,
                        connected,
                        checksAnew,
                    );
                    behind = opening.catch(() => {});
                    ensuredRoute = await this.within(untilAborted(opening, args.signal), deadline);
                    if (args.signal?.aborted) {
                        throw args.signal.reason ?? new Error("module transport call aborted");
                    }
                    // A close that landed during connection setup or route opening must stop the body before it is written.
                    assertSessionOpen();
                    // The facade admits synchronously, so an already-expired budget is refused here rather than after the body is on the wire.
                    if (deadline.isExpired()) {
                        throw new HostCallError(
                            "not_sent",
                            "module transport deadline expired before the request was written",
                            "deadline_expired",
                        );
                    }
                    const { generation, person } = ensuredRoute;
                    if (
                        (expectedGeneration ?? generation) !== generation ||
                        (expectedPerson && expectedPerson.name !== person?.name)
                    ) {
                        return {
                            transport_status: "connection_generation_changed",
                            previous_generation: expectedGeneration ?? generation,
                            current_generation: ensuredRoute.generation,
                        } satisfies ModuleTransportGenerationChangedResult;
                    }
                    if (args.mayGo?.() === false)
                        throw new Error(`module transport ${args.method} was withdrawn unsent`);
                    requestInvoked = true;
                    // The daemon accepts the bytes of the root the route was opened with or of its resolved form and resolves nothing, while a caller names the directory as its harness reports it. Any other root of a body is the daemon's to refuse, and so is a body whose route's root was no UTF-8 name: its string, which holds the replacement character, can name another directory.
                    const body =
                        isRecord(args.body) &&
                        args.body.project_root === args.projectRoot &&
                        !ensuredRoute.projectRoot.includes("\ufffd")
                            ? { ...args.body, project_root: ensuredRoute.projectRoot }
                            : args.body;
                    const response = await this.ask(
                        this.requestUntil(ensuredRoute, body, deadline, args.signal),
                        ensuredRoute.generation,
                    );
                    if (
                        this.client !== ensuredRoute.client ||
                        this.connectionGeneration !== ensuredRoute.generation
                    ) {
                        // The daemon answered, so the request ran, and the answer belongs to a connection this transport has let go of. The caller learns that the outcome is unknown: a write may be applied.
                        throw new HostCallError(
                            "outcome_unknown",
                            "the transport let go of its connection before the module answered",
                            "connection_changed",
                        );
                    }
                    return response;
                } catch (error) {
                    if (!requestInvoked && isRecord(error)) routeFailures.add(error);
                    const callerAborted = args.signal?.aborted === true;
                    if (!requestInvoked && deadline.isExpired()) this.noteSilence(this.reaching);
                    // The caller's own reason comes ahead of the write. Whatever it looks like, it says nothing of the route or the connection.
                    if (callerAborted && error === args.signal?.reason) {
                        assertSessionOpen();
                        throw error;
                    }
                    cleanupTicket = cleanupTicketOf(error);
                    const kind = hostCallErrorKind(error);
                    // It was asked, and the user stopped it ahead of its end.
                    const isStopped = callerAborted && this.isSilent && this.asker === deadline;
                    if (isStopped && kind === "outcome_unknown")
                        this.promptPauseUntil = performance.now() + this.backoffMs;
                    // The retry path evicts the route and retries once when the host proves no dispatch.
                    const unknownChannel =
                        kind === "terminal" && errorCodeOf(error) === "unknown_channel";
                    // The code treats a facade `not_sent`, a stale handle rejected before write, a request refused by a closed client, or a failure before `request()` as proven pre-send.
                    // A dial whose time ran out over the connection file sent nothing either. A process that stands still for a moment ends it so, for every call that waits for it, and the next dial is free to begin.
                    const provenNotSent =
                        kind === "not_sent" ||
                        isStaleRouteHandleFailure(error) ||
                        isClosedClientRefusal(error) ||
                        (!requestInvoked &&
                            (isConnectionFailure(error) || isSnapshotDeadlineExpiry(error)));
                    const replayEligible = unknownChannel || provenNotSent;
                    const previousGeneration = ensuredRoute?.generation ?? attemptGeneration;
                    let turnedOver = false;
                    if (unknownChannel || isStaleRouteHandleFailure(error)) {
                        // Route-level proof evicts the dead route while retaining the connection; the facade reconnects internally when its generation retires.
                        if (ensuredRoute) {
                            this.dropRoute(ensuredRoute.routeKey, ensuredRoute.route);
                            this.letGoIfLost(ensuredRoute);
                            turnedOver = true;
                        }
                    } else if (cleanupTicket === null && isConnectionFailure(error)) {
                        // A lost connection invalidates the route without resending a possibly sent body.
                        // An abort or an expiry behind the write has its cleanup ticket instead and leaves the connection to its other requests.
                        if (ensuredRoute) this.dropRoute(ensuredRoute.routeKey, ensuredRoute.route);
                        const teardown = this.letGoAfter(error, ensuredRoute ?? connected);
                        failed = error;
                        turnedOver = true;
                        // A body that may have reached the daemon has no cleanup ticket of its own, so the superseded connection's teardown fences the lane until the daemon has seen the connection go.
                        if (!provenNotSent) cleanupTicket = teardown;
                    }
                    // The body may have run. The caller learns that also where its session was closed meanwhile; nothing is sent again.
                    if (requestInvoked && kind === "outcome_unknown") throw error;
                    // A local close wins over recovery: neither a rebuild hint nor a replay may dispatch this body after `closeSession`.
                    assertSessionOpen();
                    checksAnew = error instanceof CheckConflictError;
                    // If the transport still has the same connection, a body that was built for that connection can still be sent.
                    const stayed = checksAnew && previousGeneration === this.connectionGeneration;
                    if (replayEligible && args.generationSensitive && !callerAborted && !stayed) {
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
                    // The replay met the pause that a failed dial began, so the dial's own error says what is wrong.
                    if (errorCodeOf(error) === CONNECTION_BACKOFF_CODE && failed) throw failed;
                    // `outcome_unknown` and all other unhandled outcomes propagate.
                    throw error;
                }
            }
        } finally {
            if (this.asker === deadline) this.asker = undefined;
            finishWrapupTracking();
            void behind.then(() => {
                this.callsUnderWay.delete(isOpen);
                this.cleanupLane(laneKey);
            });
            if (cleanupTicket) {
                const release = releaseLane;
                void cleanupTicket.catch(() => {}).finally(() => release());
            } else {
                releaseLane();
            }
        }
    }

    /**
     * Sends `body` once, ahead of `deadline` or not at all. A request whose call runs out of time behind that ends as one
     * that the caller aborts: the client cancels this request alone, and the error carries the ticket that settles with
     * the daemon's answer to the `Cancel`. The session's next call waits for that, and the connection stays open for
     * others. The host joins non-preview `kernel.commit` and upload page writes before that answer; an admitted effect may
     * already exist. Other work, such as `memory.capture`, `session.delete` or upload finish, can finish after the answer
     * (host wire protocol §9.2). Without an answer the client retires the connection when the ticket runs out.
     */
    private async requestUntil(
        { client, route, expectedDaemonId }: EnsuredRoute,
        body: unknown,
        deadline: Deadline,
        signal: AbortSignal | undefined,
    ): Promise<unknown> {
        const expiry = new AbortController();
        const cancelTimer = this.watch(deadline, () => expiry.abort());
        const requests = this.requestsOn.get(route) ?? new Set();
        this.requestsOn.set(route, requests);
        try {
            const request = client.request(route, body, {
                priority: Priority.Background,
                admissionClass: AdmissionClass.Normal,
                timeoutMs: deadline.remainingMs() + REQUEST_TIMER_MARGIN_MS,
                sendBy: deadline,
                signal: signal ? AbortSignal.any([signal, expiry.signal]) : expiry.signal,
                ...(expectedDaemonId === undefined ? {} : { expectedDaemonId }),
            });
            const ended = request.catch(cleanupTicketOf).catch(() => null);
            requests.add(ended);
            void ended.then(() => requests.delete(ended));
            return await request;
        } catch (error) {
            if (!expiry.signal.aborted || !isHostCallError(error) || error.code !== "aborted")
                throw error;
            const sent = error.kind !== "not_sent";
            const expired = new HostCallError(
                error.kind,
                `module transport deadline expired ${sent ? "waiting for the module response" : "before the request was written"}`,
                sent ? "request_deadline" : "deadline_expired",
            );
            expired.cleanup = error.cleanup;
            throw expired;
        } finally {
            cancelTimer();
        }
    }

    async deleteSession(
        sessionId: string,
        projectRoot: string,
        mayGo?: () => boolean,
    ): Promise<void> {
        const answer = await this.call({
            sessionId,
            projectRoot,
            method: "session.delete",
            body: { method: "session.delete", session_id: sessionId },
            mayGo,
        });
        if (!isRecord(answer) || answer.ok !== true)
            throw new Error("the daemon did not say that it deleted the session");
    }

    /** From here on no call of this transport asks for a managed start, also where it meets a lost connection. */
    endStarts(): void {
        this.startsNone = true;
    }

    hasSessionRoute(sessionId: string): boolean {
        const prefix = `${sessionId}\0`;
        return (
            [...this.routes.keys()].some((key) => key.startsWith(prefix)) ||
            [...this.routeOpenings.keys()].some((key) => key.startsWith(prefix))
        );
    }

    /** The person that the session's route names, one that is being opened included; without one, the person that the next route names. */
    personOf(sessionId: string, projectRoot: string): NamedPerson | undefined {
        const key = `${sessionId}\0${this.canonicalRoot(projectRoot)}`;
        const route = this.routes.get(key) ?? this.routeOpenings.get(key);
        return route ? route.person : configuredPerson;
    }

    closeSession(sessionId: string): void {
        const connection = this.client && this.connectionOver(this.client);
        const prefix = `${sessionId}\0`;
        let isCalling = false;
        for (const laneKey of Object.values(lanesOf(sessionId))) {
            const lane = this.sessionLanes.get(laneKey);
            if (!lane) continue;
            lane.closeEpoch += 1;
            isCalling = true;
        }
        // Closing the session fences in-flight opens so a late `route.open` success cannot repopulate the cache.
        let closedOpenings = false;
        for (const [key, opening] of [...this.routeOpenings.entries()]) {
            if (!key.startsWith(prefix)) continue;
            opening.state.closed = true;
            this.routeOpenings.delete(key);
            closedOpenings = true;
        }
        const routes = [...this.routes.entries()].filter(([key]) => key.startsWith(prefix));
        for (const [key, cachedRoute] of routes) {
            this.routes.delete(key);
            if (connection) this.closeRouteOf(connection, cachedRoute.route);
        }
        // Each call of this session ends by itself after what it waits for now. A dial under way goes on for the calls of other
        // sessions. What is left of routes and openings is theirs too, and an opening can have lost the caller that waited for it.
        const wanted =
            this.routes.size > 0 ||
            this.routeOpenings.size > 0 ||
            [...this.callsUnderWay.keys()].some((isOpen) => isOpen());
        if (routes.length === 0 && !closedOpenings && isCalling && !wanted) {
            void this.letGo();
        }
    }

    private async ensureRoute(
        sessionId: string,
        rawProjectRoot: string,
        deadline: Deadline = Deadline.start(this.requestTimeoutMs),
        signal?: AbortSignal,
        assertSessionOpen: () => void = () => {},
        /** Receives the connection that the route is opened on, so a caller whose opening fails knows which one failed. */
        connected?: Partial<CertifiedConnection>,
        checksAnew?: boolean,
    ): Promise<EnsuredRoute> {
        // The transport canonicalizes resolvable roots because transform and tool lanes can report symlink and resolved spellings, while the module keys lineage by `(session, root)` in a different filesystem namespace.
        const projectRoot = this.canonicalRoot(rawProjectRoot);
        // One identity may legitimately have multiple filesystem routes, such as worktrees. Reusing a route across roots would bind a session to the wrong tree.
        const routeKey = `${sessionId}\0${projectRoot}`;
        // The harness is asked while the connection comes, and a connection that is refused is the reason that counts.
        const source = sourceFor(sessionId, this.addresses);
        const asked = askAddresses(projectRoot, source);
        // A shared transport learns whose session it is when that instance's own transport calls, which can be during a wait.
        const sourceNow = () => this.addresses ?? sourceFor(sessionId, undefined);
        // The cache reads a route only after connection settlement, and its generation must match the current connection.
        const connection = await this.ensureConnected(
            deadline,
            signal,
            assertSessionOpen,
            checksAnew,
        );
        if (connected) Object.assign(connected, connection);
        const { client, expectedDaemonId, generation } = connection;
        const ask: Ask = (question) => this.ask(question, generation);
        if (asked)
            await this.beforeDeadline(
                untilAborted(asked, signal),
                deadline,
                "learning where the harness sends its calls",
                () => detached("while the harness was asked where it sends its calls"),
            );
        // The client of a Pi reads its variables at each call, and an extension can set one behind Pi's start.
        const environments = () =>
            getHarness() === "pi" ? [startedWith(projectRoot, sourceNow()) ?? {}, process.env] : [];
        const namesEndpoint = () => environments().some((env) => calledEndpoint(env) !== undefined);
        let endpoint = namesEndpoint()
            ? await untilAborted(
                  bedrockEndpointOf(
                      client,
                      deadline.stageBudgetMs(BEDROCK_QUESTION_MS),
                      expectedDaemonId,
                      ask,
                  ),
                  signal,
              )
            : undefined;
        const addressesNow = (): ShownAddresses => {
            const own = sourceNow();
            const named = movedAddresses(projectRoot, own);
            const byVariable = environments().map((env) => bedrockByVariable(endpoint, env));
            const addresses = named && Object.assign({}, ...byVariable, named);
            const stated = statedAddresses(projectRoot, own, addresses);
            return { addresses, stated, names: namesOf(projectRoot, own) };
        };
        // Ahead of the route cache too: to a call that waited, the routes of a newer connection look outdated.
        this.assertGoesOn(generation, assertSessionOpen);
        // The connection can come in the turn in which the caller leaves, who opens no route then.
        if (signal?.aborted) {
            throw signal.reason ?? new Error("module transport call aborted");
        }
        // The cache key includes credentials and what the route states of the harness's addresses, so a rotation or another statement invalidates routes, including routes to explicit credential-bearing daemons.
        const credentialSourceVersion = claimVersion(process.env, addressesNow());
        // Capturing expectedDaemonId prevents concurrent invalidation from changing the connection fence to no expectation during later awaits.
        const fence = expectedDaemonId === undefined ? {} : { expectedDaemonId };
        const existing = this.routes.get(routeKey);
        if (
            existing?.generation === generation &&
            (existing.credentialSourceVersion ?? "") === (credentialSourceVersion ?? "")
        ) {
            return { ...connection, ...existing, routeKey, projectRoot };
        }
        let replaced: Promise<unknown> | undefined;
        if (existing) {
            this.routes.delete(routeKey);
            replaced = closedSoon(this.closeBehindRequests(connection, routeKey, existing));
        }
        const opening = this.routeOpenings.get(routeKey);
        if (opening?.client === client && opening.generation === generation) {
            if ((opening.credentialSourceVersion ?? "") === (credentialSourceVersion ?? "")) {
                return await this.waitForRoute(opening.promise, deadline, signal);
            }
            // An open bound under older credentials must not be reused; its late success closes the route instead of caching it.
            // The daemon can have bound that one already, so the next open is written behind its end, too.
            opening.state.closed = true;
            replaced = Promise.all([replaced ?? opening.replaced, closedSoon(opening.promise)]);
            this.routeOpenings.delete(routeKey);
        }
        this.detachExpired(deadline, "before its route was opened");

        const state = { closed: false };
        const person = configuredPerson;
        const routeOpening = {
            client,
            generation,
            credentialSourceVersion,
            state,
            person,
            replaced,
        } as OpeningRoute;
        routeOpening.promise = (async (): Promise<EnsuredRoute> => {
            // A local close and a turnover can each come while the route opens. Neither is a failure of the connection.
            const assertWanted = (): void => {
                if (state.closed) {
                    throw new ConnectionTurnoverError("module route was closed while it opened");
                }
                this.assertGoesOn(generation);
            };
            const target: RouteTarget = { kind: "tool_provider", module_id: this.moduleId };
            const identity: BindIdentity = {
                project_root: projectRoot,
                harness: getHarness(),
                session: sessionId,
                ...(person === undefined ? {} : { principal: person.name }),
            };
            // The opening is the session's and not its first caller's: its waits and the starts of its tries share one budget of its own. Momentary target unavailability retries inside it with the facade's managed-route backoff.
            const budget = Deadline.start(ROUTE_OPENING_BUDGET_MS);
            // With both routes bound the daemon would take the other one for another instance's, and no change of who folds.
            if (replaced) {
                await replaced;
                assertWanted();
            }
            let checked = fence;
            if (expectedDaemonId === undefined) {
                this.reaching = this.question();
                checked = { expectedDaemonId: await this.assertOwnBuild(client, budget) };
                assertWanted();
            }
            let delayMs = ROUTE_OPEN_RETRY_BASE_MS;
            let refused: HostCallError | undefined;
            let route: RouteHandle;
            let bindVersion: string;
            let shown: ShownAddresses;
            for (;;) {
                // One snapshot of the credentials and the addresses, so `bindVersion` identifies what `routeOpen` claims.
                const credentialSource = snapshotCredentialSource(process.env);
                shown = addressesNow();
                bindVersion = claimVersion(credentialSource, shown);
                routeOpening.credentialSourceVersion = bindVersion;
                // The facade gives the connection up behind a try that it wrote and that is never answered.
                const question = client.routeOpen(target, identity, {
                    ...checked,
                    sendBy: budget,
                    credentialSource,
                    awsSource: managedAwsSource(process.env),
                    moved: movedProviders(shown.addresses),
                    addresses: shown.stated,
                });
                this.reaching = this.question();
                const trying = this.ask(question, generation);
                const last = refused;
                try {
                    // Behind a refusal nobody waits for the next answer past the budget.
                    route = last
                        ? await this.beforeDeadline(
                              trying,
                              budget,
                              "opening the module route",
                              () => last,
                          )
                        : await trying;
                    // A credential, or what the harness said of its addresses, can have changed while the route opened.
                    if (claimVersion(process.env, addressesNow()) === bindVersion) break;
                    // A caller that comes during the close waits for this opening, whose next try claims what holds now.
                    routeOpening.credentialSourceVersion = claimVersion(
                        process.env,
                        addressesNow(),
                    );
                    await closedSoon(client.closeRoute(route));
                    assertWanted();
                } catch (error) {
                    // The try can find the time over by itself, ahead of the timer that ends the wait for it.
                    const unsent =
                        isHostCallError(error) &&
                        error.kind === "not_sent" &&
                        error.code === "deadline_expired" &&
                        budget.isExpired();
                    if (last && (error === last || unsent)) {
                        // A route that comes later is nobody's.
                        void trying.then((late) => client.closeRoute(late)).catch(() => undefined);
                        throw last;
                    }
                    if (
                        !isHostCallError(error) ||
                        error.kind !== "terminal" ||
                        !isRetryableRouteOpenCode(error.code)
                    )
                        throw error;
                    refused = refusedRoute(error);
                    assertWanted();
                    await new Promise<void>((resolve) =>
                        setTimeout(resolve, budget.stageBudgetMs(delayMs)),
                    );
                    delayMs = Math.min(delayMs * 2, ROUTE_OPEN_RETRY_CAP_MS);
                    // A daemon that is starting can tell its address once it has measured its model calls.
                    if (endpoint === undefined && namesEndpoint())
                        endpoint = await bedrockEndpointOf(
                            client,
                            budget.stageBudgetMs(BEDROCK_QUESTION_MS),
                            checked.expectedDaemonId,
                            ask,
                        );
                    if (budget.isExpired()) throw refused;
                    // The fence and the connection can both move during the sleep; a local close or turnover must not start another bind.
                    assertWanted();
                }
            }
            try {
                assertWanted();
            } catch (error) {
                // The next opening waits for this one's end, and so for the close: until it is written, or half a second.
                await closedSoon(client.closeRoute(route));
                throw error;
            }
            this.metDaemonId ??= client.authenticated?.daemonId;
            this.routes.set(routeKey, {
                route,
                generation,
                credentialSourceVersion: bindVersion,
                person,
            });
            this.reportAnswer(client, route, shown.addresses);
            return { ...connection, route, routeKey, projectRoot, person };
        })();
        this.routeOpenings.set(routeKey, routeOpening);
        const promise = routeOpening.promise;
        // The opening outlives an aborted waiter: its settlement, not the waiter's, retires the map entry, so a late success is cached rather than duplicated by the next caller.
        void promise
            .catch((error: unknown) => {
                // Its waiters can have left, and no call would let go of a client that has met a daemon which no start check
                // named. It keeps a place there that the next start check can need.
                const code = errorCodeOf(error);
                if (code === "incompatible_daemon" && generation === this.connectionGeneration)
                    this.beginBackoff(error);
                if (isConnectionFailure(error) || code === "incompatible_daemon")
                    void this.letGoAfter(error, connection);
            })
            .finally(() => {
                if (this.routeOpenings.get(routeKey) === routeOpening) {
                    this.routeOpenings.delete(routeKey);
                }
            });
        return await this.waitForRoute(promise, deadline, signal);
    }

    /** A caller waits for a route until its own deadline or abort. The opening goes on, and the session's next call finds the route. */
    private waitForRoute(
        opening: Promise<EnsuredRoute>,
        deadline: Deadline,
        signal: AbortSignal | undefined,
    ): Promise<EnsuredRoute> {
        return this.beforeDeadline(
            untilAborted(opening, signal),
            deadline,
            "opening the module route",
            () => detached("while its route opened"),
        );
    }

    /** The connection file the transport dials; its absence means no daemon can be reached. */
    get connectionFilePath(): string | null {
        this.connectionFile ??= this.selectDefaultConnectionFile?.() ?? null;
        return this.connectionFile;
    }

    /** Advances each time this transport lets go of its connection. A mutation token's `known_as_of` is a position in the event sequence of the daemon that minted it, so an owner caching tokens across calls must discard them when this changes: the daemon behind the same connection file may have been replaced, and a cache that only advances cannot otherwise recover from a token ahead of the new daemon's sequence. Reading it lets go of a client that was closed or left its daemon meanwhile (`letGoOfEnded`), so a generation read before a call names the connection which that call uses. */
    get generation(): number {
        // The transports of one file share a client, and each holds its own part in it. The client closes for all of them where its connection is lost, where no start check has named its daemon and each of them needs one, and at the end of the last runtime. It serves no request then, so this transport lets go of its part: its generation advances, its routes are dropped, and its next call takes a connection anew.
        this.letGoOfEnded();
        return this.connectionGeneration;
    }

    /**
     * Lets go of a client that was closed, or that has left the daemon which this transport met over it. An id names one
     * run of a daemon. A start check's id fences each route and request, so a client that has one may connect again
     * behind it; without one, nothing else compares the daemons. A client that this transport has met no daemon over is
     * on its way to one, for this holder or for another, and stays.
     */
    private letGoOfEnded(): void {
        const { client, metDaemonId } = this;
        if (!client) return;
        const fenced = this.connectionCertification?.expectedDaemonId !== undefined;
        const left =
            !fenced && metDaemonId && !sameDaemonId(client.authenticated?.daemonId, metDaemonId);
        if (client.isClosed || left) void this.letGo();
    }

    /** The owner of this transport is done with it: the calls under way end with their sessions, and the transport lets go of the connection and its routes, so that no socket, channel poller, or ring mapping is kept for the process lifetime. The process closes the connection with its last holder. A later call on this instance dials or joins again. */
    disconnect(): void {
        for (const lane of this.sessionLanes.values()) lane.closeEpoch += 1;
        void this.letGo();
    }

    /**
     * Disconnects as `disconnect` does, and refuses every later call. A tool or a terminal request of an instance that has
     * ended can still wait for its session. Without this its call would take a connection that nobody lets go of.
     */
    end(): void {
        this.ended = true;
        this.disconnect();
    }

    canDemandStart(): boolean {
        return this.connectionOrigin === "managed-default" && this.demandStart !== undefined;
    }

    /**
     * Whether a call could only wait for the daemon's first start under its data root. That start copies the daemon's
     * files first, which takes longer than a request waits.
     */
    awaitsFirstStart(): boolean {
        if (this.client !== null || !this.canDemandStart()) return false;
        const resolution = this.selectDefaultConnectionFile?.resolution();
        return resolution?.ok === true && !holdsFinishedCopy(resolution.root);
    }

    /** Evicts and closes the cached route for one `(session, root)` after the daemon answers `route_unbound`. The daemon has no session binding for the channel but the host still owns it; dropping only the cached handle would leave that host route allocated until the connection generation changes, and every recovery would consume another one. The close is awaited through {@link closedSoon}, so for half a second at the most, and `folderUse` is the one caller that waits for it: the question of a folder closes the folder's route ahead of the session's first bind at the checkout's root, since the daemon changes who folds a session only where no other route of it stands. No kernel call waits for it: `HostClient.closeRoute` flushes under its own shutdown deadline, which the caller's deadline does not reach. */
    async forgetRoute(sessionId: string, rawProjectRoot: string): Promise<void> {
        const routeKey = `${sessionId}\0${this.canonicalRoot(rawProjectRoot)}`;
        const existing = this.routes.get(routeKey);
        this.routes.delete(routeKey);
        // Fencing the in-flight open keeps a late `route.open` success from
        // restoring the route this call evicts.
        const opening = this.routeOpenings.get(routeKey);
        if (opening) opening.state.closed = true;
        this.routeOpenings.delete(routeKey);
        if (existing && this.client) {
            const connection = this.connectionOver(this.client);
            await closedSoon(Promise.resolve(this.closeRouteOf(connection, existing.route)));
        }
    }

    /**
     * Closes a route that another one replaced, once the requests that are under way on it have ended: the lanes of a session
     * share a route, and a harness's list can grow while one of them waits. Until then a close of the session finds it. It ends
     * once the close is written; the daemon unbinds the route behind that, and nothing orders this ahead of the next bind. Where
     * the next route is bound ahead of it, as behind {@link closedSoon}, the daemon has the session on both, and takes a change
     * of who folds the session at a later bind alone.
     */
    private async closeBehindRequests(
        connection: CertifiedConnection,
        routeKey: string,
        replaced: CachedRoute,
    ): Promise<void> {
        const requests = this.requestsOn.get(replaced.route);
        const key = `${routeKey}\0${replaced.route.channel}`;
        this.routes.set(key, replaced);
        while (requests?.size) await Promise.all(requests);
        if (this.routes.get(key) !== replaced) return;
        this.routes.delete(key);
        await this.closeRouteOf(connection, replaced.route);
    }

    /**
     * Closes a route of `connection` on the host. A route that is gone is no failure of the connection. But the close can
     * meet a connection that is lost: this transport lets go of it then, so that its generation moves and no token of that
     * daemon goes to the next one.
     */
    private closeRouteOf(
        connection: CertifiedConnection,
        route: RouteHandle,
    ): Promise<void> | void {
        const { closeRoute } = connection.client as Partial<HostClient>;
        if (typeof closeRoute !== "function") return;
        const look = (): void => this.letGoIfLost(connection);
        return closeRoute.call(connection.client, route).then(look, look);
    }

    /** Lets go of `connection` where it is lost and still this transport's. Another holder can be connecting the client again, so it stays open for the others. */
    private letGoIfLost({ client, generation }: CertifiedConnection): void {
        if (generation === this.connectionGeneration && isLost(client)) void this.letGo();
    }

    private dropRoute(routeKey: string, route?: RouteHandle): void {
        const existing = this.routes.get(routeKey);
        if (!existing || (route && existing.route !== route)) return;
        this.routes.delete(routeKey);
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

    private requireConnectionFile(): string {
        const connectionFile = this.connectionFilePath;
        if (connectionFile === null) {
            if (this.canDemandStart()) {
                const refused = this.selectDefaultConnectionFile?.resolution();
                this.demandStart?.reportRefusedRoot?.(refusedRootObstacle(refused));
            }
            throw Object.assign(new Error("managed data directory is insecure"), {
                code: "data_dir_insecure",
            });
        }
        return connectionFile;
    }

    /**
     * Transports whose options are equal share one process client, so every option is a value that all
     * calls of the process have in common. Each call applies its own deadline while it waits, and a dial
     * that outlasts the call completes for the next one.
     */
    private clientOptions(connectionFile: string): HostClientOptions {
        return {
            connectionFile,
            handshakeTimeoutMs: HANDSHAKE_TIMEOUT_MS,
            credentialSource: process.env,
            awsSource: managedAwsSource(process.env),
        };
    }

    /**
     * The daemon that this process has a checked connection to. A start check opens connections of its own, for which a
     * full daemon has no place, also where one of its places is held by this very process. So a transport whose
     * neighbour has passed the check takes the neighbour's connection and asks for none.
     */
    private heldDaemon(connectionFile: string): Uint8Array | undefined {
        if (this.connectionOrigin !== "managed-default" || !this.demandStart) return undefined;
        return checkedProcessDaemon(connectionFile, () => this.clientOptions(connectionFile));
    }

    /**
     * Lets the next call ask for a daemon that did not answer, however long ago that was. The tries that a caller paces
     * itself do not lengthen the pause behind them, or the daemon would come back and be kept waiting for half a minute.
     */
    endBackoff(): void {
        this.nextProbeMs = 0;
        this.promptPauseUntil = 0;
        this.backoffMs = CONNECT_BACKOFF_INITIAL_MS;
    }

    /**
     * The last sample that the daemon of the live connection has of its capture queue. A client that has lost its connection
     * would dial for it, and can meet another daemon, so it is not asked.
     */
    async captureQueue(): Promise<CaptureQueue | undefined> {
        if (!this.client?.authenticated) return undefined;
        const daemonId = this.connectionCertification?.expectedDaemonId ?? this.metDaemonId;
        const metrics = await hostMetrics(this.client, QUEUE_QUESTION_MS, daemonId, this.ask);
        return metrics && memoryCaptureObservation(metrics);
    }

    private async demandManagedReadiness(
        deadline?: Deadline,
        signal?: AbortSignal,
    ): Promise<Uint8Array | undefined> {
        if (this.connectionOrigin !== "managed-default") return undefined;
        if (!this.demandStart) return undefined;
        if (this.startsNone) throw new Error("no daemon is started while the instance closes");
        const generation = this.connectionGeneration;
        const refusedStart = ({ reason: code, state, checks }: RefusedDemand): Error => {
            const said = unconfirmedDaemon(state, code) ?? `managed daemon demand failed: ${code}`;
            // A start that was cut ahead of any look at a running daemon has this reason too, and its check passes.
            const isUnanswered =
                code === "startup_timeout" &&
                state === "running" &&
                checks?.some((c) => c.id === "lifecycle.publication" && c.status === "fail");
            return Object.assign(new Error(said), { code, state, isUnanswered });
        };
        const onLateRefusal = (refused: RefusedDemand): void => {
            const isOld = this.client || generation !== this.connectionGeneration;
            if (!isOld) this.beginBackoff(refusedStart(refused));
        };
        const outcome = await this.demandStart({
            origin: this.connectionOrigin,
            capability: "context",
            // A pass is mostly gone ahead of a first start's end. A refusal behind it begins the pause here, once for all
            // callers that were let go.
            ...(this.awaitsFirstStart() ? { onLateRefusal } : {}),
            ...(signal ? { signal } : {}),
            ...(deadline ? { deadlineMs: Math.max(0, deadline.remainingMs()) } : {}),
        });
        if (!outcome.ok) throw refusedStart(outcome);
        if (outcome.storage !== "ready") {
            const code =
                outcome.storage === "starting" ? "storage_starting" : "storage_unavailable";
            const error = new Error(
                `managed daemon storage is ${outcome.storage ?? "unknown"}`,
            ) as Error & { code?: string; isUnobserved?: boolean };
            error.code = code;
            if (outcome.storageReported === false) error.isUnobserved = true;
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

    /**
     * Ahead of each step that takes something: a start check, a dial or a lease, and a route. Each comes behind a wait, in
     * which the call's session can have closed, and this transport can have let go of the connection that the attempt
     * began with, or have to let go of it: `generation` asks for that.
     */
    private assertGoesOn(generation: number, assertSessionOpen: () => void = () => {}): void {
        assertSessionOpen();
        if (generation !== this.generation) {
            throw new ConnectionTurnoverError(
                "the transport let go of its connection while the call waited",
            );
        }
    }

    /** A caller whose time is over takes no connection and begins no dial and no route: it leaves as one that waits for another's dial does. */
    private detachExpired(deadline: Deadline | undefined, stage: string): void {
        if (deadline?.isExpired()) throw detached(stage);
    }

    /** Waits for `shared` until the caller's own deadline or abort. What it waits for goes on without it. */
    private async waitWithin<T>(
        shared: Promise<T>,
        deadline?: Deadline,
        signal?: AbortSignal,
    ): Promise<T> {
        if (signal?.aborted) {
            throw signal.reason ?? new Error("module transport call aborted");
        }
        const stage = "while it waited for the daemon connection";
        shared.catch(() => {});
        let cancelTimer: (() => void) | undefined;
        let onAbort: (() => void) | undefined;
        try {
            const stops: Promise<T>[] = [shared];
            if (deadline) {
                this.detachExpired(deadline, stage);
                stops.push(
                    new Promise((_resolve, reject) => {
                        cancelTimer = armExpiryTimer(deadline, () => reject(detached(stage)));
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
            const settled = await Promise.race(stops);
            // The dial can settle in the turn in which the deadline passes, ahead of the timer.
            this.detachExpired(deadline, stage);
            return settled;
        } catch (error) {
            if (!signal?.aborted) this.detachExpired(deadline, stage);
            throw error;
        } finally {
            cancelTimer?.();
            if (onAbort) signal?.removeEventListener("abort", onAbort);
        }
    }

    private async ensureConnected(
        deadline?: Deadline,
        signal?: AbortSignal,
        assertSessionOpen?: () => void,
        /** The last start check of the call named another daemon than the connection of this transport, so the call joins a connection only after a new start check of its own. */
        checksAnew = false,
    ): Promise<CertifiedConnection> {
        assertSessionOpen?.();
        if (this.client) {
            const connection = this.connectionOver(this.client);
            if (!mayServe(connection.client, connection.expectedDaemonId)) {
                void this.letGo("disown");
            } else if (!checksAnew) return connection;
        }
        const joinable = this.connectionPromise;
        if (joinable && !checksAnew) {
            return await this.waitWithin(joinable, deadline, signal);
        }
        this.detachExpired(deadline, "before it asked for a daemon connection");
        const connectionFile = this.requireConnectionFile();
        const held = checksAnew ? undefined : this.heldDaemon(connectionFile);
        // The daemon serves few connections at a time, and a client counts as one of them until its close has ended. The start
        // check and the dial each need a free connection, so they wait for the closes.
        const closing = held === undefined && this.closes(connectionFile);
        const generation = this.connectionGeneration;
        if (closing) {
            await this.waitWithin(closing, deadline, signal);
            this.assertGoesOn(generation, assertSessionOpen);
            return await this.ensureConnected(deadline, signal, assertSessionOpen, checksAnew);
        }
        // The transport must not re-probe an unreachable daemon at full request rate.
        if (held === undefined && performance.now() < this.nextProbeMs) {
            throw this.connectionBackoffError();
        }
        let checkedDaemonId: Uint8Array | undefined;
        // The first start copies files and can take longer than any caller has. That is no silence.
        if (held === undefined && !this.awaitsFirstStart()) this.reaching = this.question();
        try {
            checkedDaemonId = held ?? (await this.demandManagedReadiness(deadline, signal));
            // Beside a connection it can be the word of another daemon.
            const { client } = this;
            const isItsOwn =
                !client || sameDaemonId(client.authenticated?.daemonId, checkedDaemonId);
            if (checkedDaemonId && !held && isItsOwn) this.heard(generation);
        } catch (error) {
            //
            // WaiterDetachedError reflects one caller's signal or deadline and must not arm the transport-wide backoff.
            // Arming backoff for WaiterDetachedError would apply one caller's cancellation to later transport demands.
            // is healthy.
            // Beside a connection that another call made meanwhile it is old news.
            // So it is where the transport has let go of a connection since, and a newer attempt says what is now.
            const isOld = this.client || generation !== this.connectionGeneration;
            if (!(error instanceof WaiterDetachedError) && !isOld) this.beginBackoff(error);
            throw error;
        }
        this.assertGoesOn(generation, assertSessionOpen);
        if (signal?.aborted) {
            throw signal.reason ?? new Error("module transport call aborted");
        }
        // A copy, so that callers cannot mutate the array used by an active connection fence.
        const expectedDaemonId = checkedDaemonId && Uint8Array.from(checkedDaemonId);
        // Another caller can have opened a dial, or completed one, while this demand was awaiting.
        // A completed dial has already cleared `connectionPromise`, so the live client is checked as well; starting a second flight here would replace it unowned and reject the first caller's in-flight response as a connection change.
        let joined: CertifiedConnection;
        if (this.client && !this.connectionPromise) {
            joined = this.connectionOver(this.client);
        } else {
            let dial = this.connectionPromise;
            if (!dial) {
                this.detachExpired(deadline, "before it dialed the daemon");
                dial = this.dial(generation, connectionFile, expectedDaemonId);
            } else if (expectedDaemonId) {
                const waits = (): boolean => {
                    if (signal?.aborted || deadline?.isExpired()) return false;
                    try {
                        this.assertGoesOn(generation, assertSessionOpen);
                        return true;
                    } catch {
                        return false;
                    }
                };
                this.waitingChecks.push({ daemonId: expectedDaemonId, waits });
            }
            joined = await this.waitWithin(dial, deadline, signal);
        }
        // Behind the wait, the client can be this transport's by another lease already.
        this.assertGoesOn(joined.generation, assertSessionOpen);
        // The connection keeps the certificate that it was taken with, which its routes and requests name. So only a caller
        // whose check named the same daemon, or who has none, may run on it, and that holds for the one that began the dial too.
        // Without a certificate the client alone says.
        const agrees =
            expectedDaemonId === undefined ||
            joined.expectedDaemonId === undefined ||
            sameDaemonId(joined.expectedDaemonId, expectedDaemonId);
        if (agrees && mayServe(joined.client, expectedDaemonId)) return joined;
        // Two ids do not say which daemon is the newer one. A connection whose client names its daemon stays for the calls that
        // use it, and the replay of this call makes a new start check: the call runs on the connection if that check names
        // the same daemon, and fails if it does not. A connection whose client names no daemon is let go of, and the replay
        // dials the daemon that the new start check names.
        if (expectedDaemonId) joined.lease?.alsoChecked(expectedDaemonId);
        if (agrees) void this.letGo("disown");
        else if (joined.client.authenticated === null) void this.letGo();
        throw new CheckConflictError(DAEMON_CHANGED);
    }

    /**
     * Takes the process's client for this transport, and dials where there is none. It begins for the call whose start check
     * named `expectedDaemonId`, and goes on without it.
     */
    private dial(
        generation: number,
        connectionFile: string,
        expectedDaemonId: Uint8Array | undefined,
    ): Promise<CertifiedConnection> {
        const joiners: typeof this.waitingChecks = [];
        this.waitingChecks = joiners;
        // The id that the connection is certified with: of the check that began the dial, or of a call that waits for it now.
        const certify = (
            client: HostClient,
            lease: ProcessClientLease,
        ): ConnectionCertification | undefined => {
            if (expectedDaemonId === undefined) return {};
            const waiting = joiners.filter(({ waits }) => waits()).map(({ daemonId }) => daemonId);
            const id = [expectedDaemonId, ...waiting].find((named) =>
                isClientOf(client, lease, named),
            );
            return id && { expectedDaemonId: id };
        };
        const connecting = (async (): Promise<CertifiedConnection> => {
            // Another client can have begun to close during the start check. An error during this wait is no failed dial, so it
            // begins no backoff.
            for (let end = this.closes(connectionFile); end; end = this.closes(connectionFile)) {
                await end;
                this.assertGoesOn(generation);
            }
            let lease: ProcessClientLease | null = null;
            let brought = false;
            try {
                const options = this.clientOptions(connectionFile);
                lease = leaseProcessHostClient(options, expectedDaemonId);
                // A client that was there already says nothing of the daemon now. One that another transport dials does.
                const stood = lease.dialed ? null : await Promise.race([lease.client, null]);
                this.reaching = stood ? undefined : this.question();
                let candidate = stood ?? (await lease.client);
                brought = true;
                this.assertGoesOn(generation);
                if (!lease.dialed && !certify(candidate, lease)) {
                    // The daemon was replaced while the process held a client of the old one. One more dial, or a part in the dial of a transport that has seen the same, finds the new one.
                    // It begins behind the close of a client that nobody may use, whose place it can need.
                    let end: Promise<unknown> | undefined = lease.disown();
                    for (; end; end = this.closes(connectionFile)) {
                        await end;
                        this.assertGoesOn(generation);
                    }
                    brought = false;
                    lease = leaseProcessHostClient(options, expectedDaemonId);
                    candidate = await lease.client;
                    brought = true;
                }
                this.assertGoesOn(generation);
                const certification = certify(candidate, lease);
                if (!certification) {
                    void lease.disown();
                    throw new ConnectionTurnoverError(DAEMON_CHANGED);
                }
                if (certification.expectedDaemonId)
                    lease.alsoChecked(certification.expectedDaemonId);
                this.client = candidate;
                this.lease = lease;
                this.connectionCertification = certification;
                this.metDaemonId = candidate.authenticated?.daemonId;
                this.routes.clear();
                this.backoffMs = CONNECT_BACKOFF_INITIAL_MS;
                this.nextProbeMs = 0;
                if (candidate !== stood) this.heard(generation);
                this.snapshotExpiries = 0;
                return this.connectionOver(candidate);
            } catch (error) {
                const superseded = generation !== this.connectionGeneration;
                void lease?.release();
                // The dial did its part; only this transport's use for it ended. Or the process holds a client of a daemon that another check has named: the replay takes that. Two ids do not say which is newer. Where this one is, the old client sees its connection end at the replay, and the next call finds the new daemon.
                if (brought && (superseded || this.heldDaemon(connectionFile) !== undefined))
                    throw error;
                if (!superseded) void this.letGo();
                if (!brought && lease) {
                    if (lease.client === this.failedConnect) throw error;
                    this.failedConnect = lease.client;
                }
                // One expired snapshot deadline is most often an event-loop stall in the host, which
                // leaves the next caller free to dial. A second in a row points at a stalled
                // filesystem, which backoff paces.
                const expiry = isSnapshotDeadlineExpiry(error);
                this.snapshotExpiries = expiry ? this.snapshotExpiries + 1 : 0;
                if (!expiry || this.snapshotExpiries > 1) this.beginBackoff(error);
                if (this.connectionOrigin === "explicit" && errorCodeOf(error) === "not_found")
                    this.demandStart?.reportAbsentConnectionFile?.(connectionFile);
                throw error;
            }
        })();
        this.connectionPromise = connecting;
        void connecting
            .catch(() => {})
            .finally(() => {
                // The transport can live on for long, and the calls that waited need not.
                joiners.length = 0;
                if (this.connectionPromise === connecting) this.connectionPromise = null;
            });
        return connecting;
    }

    private closes(connectionFile: string): Promise<unknown> | undefined {
        return closingProcessClients(connectionFile, () => this.clientOptions(connectionFile));
    }

    /** Several calls can share one start, whose failure begins one pause. The last verdict is what it says. */
    private beginBackoff(failure: unknown): void {
        this.failure = failure;
        this.reaching = undefined;
        const later = answersLater(failure);
        const code = errorCodeOf(failure);
        // A refusal that is no word of the daemon leaves the silence as it is. Behind the others the next prompt waits for its
        // attempt: the notice of each tells the user to send the next message.
        if (later !== "failed" || code === "incompatible_daemon")
            this.hush(later === "absent" && code !== "not_found");
        if (performance.now() < this.nextProbeMs) return;
        this.nextProbeMs = performance.now() + this.backoffMs;
        this.backoffMs = Math.min(this.backoffMs * 2, CONNECT_BACKOFF_MAX_MS);
    }

    private isPaused(): boolean {
        return performance.now() < Math.max(this.nextProbeMs, this.promptPauseUntil);
    }

    /** The daemon falls silent, or is so no more. Each wait asks for its end again, behind what its work ended with by then. */
    private hush(isSilent: boolean): void {
        this.isSilent = isSilent;
        for (const look of this.watches) setTimeout(look, 0);
    }

    private question(): Question {
        return { at: performance.now(), words: this.words };
    }

    /** A caller's time ran out over `asked`. What began the pause stays what it says. A silence has a
     * failure in any case, by which the daemon's next word ends it. */
    private noteSilence(asked: Question | undefined, failure: unknown = NO_ANSWER): void {
        if (asked?.words !== this.words || performance.now() - asked.at < PROMPT_WAIT_MS) return;
        if (!this.failure || !this.isPaused()) this.failure = failure;
        this.hush(true);
    }

    /** The daemon gave a word, over the connection of `generation`. */
    private heard(generation: number): void {
        if (generation !== this.connectionGeneration) return;
        this.words += 1;
        this.unusedMs = 0;
        if (this.failure === undefined) return;
        this.failure = undefined;
        this.endBackoff();
        this.hush(false);
    }

    /** Follows a question to the daemon. Any answer is a word of it, a refusal and the answer to a cancel among them. */
    private readonly ask = <T>(
        answer: Promise<T>,
        generation = this.connectionGeneration,
    ): Promise<T> => {
        const asked = this.question();
        const hears = (): void => this.heard(generation);
        answer.then(hears, (error: unknown) => {
            const kind = hostCallErrorKind(error);
            if (kind === "terminal") hears();
            if (kind !== "outcome_unknown" || generation !== this.connectionGeneration) return;
            if (errorCodeOf(error)?.includes("deadline")) this.noteSilence(asked, error);
            // The ticket of a connection that is given up settles too, and that one is lost by then.
            const looks = (): void => void (this.client && !isLost(this.client) && hears());
            cleanupTicketOf(error)?.then(looks, () => {});
        });
        return answer;
    };

    private limitPrompt(deadline: Deadline): void {
        const isWhole = !this.isPaused();
        const waitMs = isWhole ? PROMPT_WAIT_MS : PAUSED_PROMPT_WAIT_MS;
        this.shortEnds.set(deadline, { at: performance.now() + waitMs, isWhole });
    }

    /** Runs `onEnd` at the end of `deadline`, or at its short one, which is asked again each time the daemon falls silent or is heard. A whole quarter that ends begins the pause. */
    private watch(deadline: Deadline, onEnd: () => void): () => void {
        const short = this.shortEnds.get(deadline);
        let timer: ReturnType<typeof setTimeout> | undefined;
        const look = (): void => {
            clearTimeout(timer);
            if (!this.watches.has(look)) return;
            const now = performance.now();
            const end = short && this.isSilent ? short.at : Infinity;
            const leftMs = Math.min(end - now, deadline.remainingMs());
            if (leftMs > 0) timer = setTimeout(look, leftMs);
            else {
                if (end <= now) this.unusedMs = Math.max(this.unusedMs, deadline.remainingMs());
                if (short?.isWhole && end <= now) this.promptPauseUntil = now + this.backoffMs;
                this.watches.delete(look);
                onEnd();
            }
        };
        this.watches.add(look);
        look();
        return () => {
            clearTimeout(timer);
            this.watches.delete(look);
        };
    }

    /** What a call says whose time is over: `own`, or of a silent daemon what a prompt inside the pause says. */
    private endOf(deadline: Deadline, own: Error = detached("on the way to the daemon")): Error {
        return this.isSilent && this.shortEnds.has(deadline) ? this.connectionBackoffError() : own;
    }

    /** Waits for `way`, for a prompt until the end that `watch` finds. The steps of another call end by themselves. */
    private within<T>(way: Promise<T>, deadline: Deadline): Promise<T> {
        if (!this.shortEnds.has(deadline)) return way;
        return new Promise<T>((resolve, reject) => {
            const unwatch = this.watch(deadline, () => reject(this.endOf(deadline)));
            void way.then(resolve, reject).finally(unwatch);
        });
    }

    private connectionBackoffError(): Error & { code?: string; behind?: unknown } {
        const asks = this.asker && this.shortEnds.get(this.asker);
        const pausedUntil = Math.max(this.nextProbeMs, this.promptPauseUntil, asks?.at ?? 0);
        const remainingMs = Math.max(0, Math.ceil(pausedUntil - performance.now()));
        const error = new Error(
            unconfirmedDaemonOf(this.failure) ??
                `daemon connection backoff active for another ${remainingMs} ms`,
        ) as Error & { code?: string; behind?: unknown };
        error.code = CONNECTION_BACKOFF_CODE;
        // Not its `cause`: a chain with a lost connection in it reads as one.
        error.behind = this.failure;
        return error;
    }

    /**
     * For a connection that no start check named a daemon for, as one over an explicit connection file. A managed one goes
     * to the daemon whose compatibility the check read, by its id.
     */
    private async assertOwnBuild(client: HostClient, budget: Deadline): Promise<Uint8Array> {
        const generation = this.connectionGeneration;
        const timeoutMs = budget.stageBudgetMs(ROUTE_OPENING_BUDGET_MS);
        if (!client.authenticated) await this.ask(client.hostStatus({ timeoutMs }), generation);
        const expectedDaemonId = client.authenticated?.daemonId;
        if (!expectedDaemonId) {
            throw new ConnectionTurnoverError("the daemon went while it was asked for its build");
        }
        const own = client.hostStatus({
            timeoutMs: budget.stageBudgetMs(ROUTE_OPENING_BUDGET_MS),
            expectedDaemonId,
        });
        const status = await this.ask(own, generation);
        const verdict = evaluateWire(status.wireDigest);
        if (verdict.ok) return expectedDaemonId;
        if (this.connectionOrigin === "explicit") this.demandStart?.reportForeignDaemon?.();
        throw Object.assign(new Error(`no route was asked for: ${verdict.detail}`), {
            code: verdict.reason,
        });
    }

    /** The connection that this transport holds now, whose client is `client`. */
    private connectionOver(client: HostClient): CertifiedConnection {
        const { lease, connectionGeneration: generation } = this;
        return { client, lease, generation, ...this.connectionCertification };
    }

    /**
     * An attempt over `connection` failed with `error`. No error of a call says that the connection is lost: its client
     * says so, and is closed for every holder then. Otherwise this transport lets go of its own part, and the others use
     * the connection on. Answers with the teardown that the session's next call waits for.
     */
    private letGoAfter(error: unknown, connection: Partial<CertifiedConnection>): Promise<void> {
        const { client, lease, generation } = connection;
        // The transport has let go of the connection before, or it never was the attempt's: what it holds now stands.
        if (!client || error instanceof ConnectionTurnoverError) return Promise.resolve();
        const how: LetGo = isLost(client)
            ? "retire"
            : errorCodeOf(error) === DAEMON_GENERATION_CHANGED_CODE
              ? "disown"
              : "release";
        if (generation === this.connectionGeneration) return this.letGo(how);
        return lease?.[how]() ?? Promise.resolve();
    }

    /** Ends this transport's part in the connection; `how` says what becomes of the client that other transports hold as well. */
    private letGo(how: LetGo = "release"): Promise<void> {
        const client = this.client as Partial<HostClient> | null;
        const { lease } = this;
        const routes = [...this.routes.values()];
        // Without a connection there is nothing to let go of but a dial under way.
        if (client) logFact("connection_let_go", { how });
        this.connectionGeneration += 1;
        this.connectionCertification = null;
        this.metDaemonId = undefined;
        this.client = null;
        this.lease = null;
        // A dial under way stops by itself when it next compares the generation. The next call does not wait for that dial.
        this.connectionPromise = null;
        this.routes.clear();
        this.routeOpenings.clear();
        const teardown = lease?.[how]() ?? Promise.resolve();
        // A connection that stays open keeps the host's routes, whose number is limited.
        if (client && !client.isClosed && typeof client.closeRoute === "function") {
            for (const { route } of routes) {
                void client.closeRoute(route).catch(() => undefined);
            }
        }
        return teardown;
    }
}

/** Whether `client` was closed, or has no connection now. */
function isLost(client: HostClient): boolean {
    return client.isClosed || client.authenticated === null;
}

/** Whether `client` may serve a call that a start check sent to the daemon `expected`. A client that names no daemon has lost its connection, and names the daemon again at its next route. */
function mayServe(client: HostClient, expected: Uint8Array | undefined): boolean {
    const actual = client.authenticated?.daemonId;
    return expected === undefined || actual === undefined || sameDaemonId(actual, expected);
}

/**
 * Whether a dial for the daemon `expected` may use `client`. A client that the process held already and that has lost its
 * connection may: it connects again at its next route, which names the daemon. A second client beside it would take a
 * second place of the daemon as soon as the other holder used the first. A client that this dial brought has to show
 * its daemon.
 */
function isClientOf(
    client: HostClient,
    lease: ProcessClientLease,
    expected: Uint8Array | undefined,
): boolean {
    if (expected === undefined) return true;
    const actual = client.authenticated?.daemonId;
    return sameDaemonId(actual, expected) || (actual === undefined && !lease.dialed);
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
    lockedHarnessClosures,
    managedCredentialSourceVersion,
    runnerOffer,
    currentManagedDemandStart: () => configuredManagedDemandStart,
};

/**
 * The daemon client every harness hands to the transform, tool backends, and session commands.
 * `connectionFile` undefined selects the default connection file for the current harness.
 */
export function createHostModuleClient(
    connectionFile: string | undefined,
    onRouteAnswer?: RouteAnswerListener,
    addresses?: AddressSource,
): HostModuleClient {
    const transport = new HostModuleTransport({
        ...(connectionFile === undefined ? {} : { connectionFile }),
        ...(onRouteAnswer ? { onRouteAnswer } : {}),
        ...(addresses ? { addresses } : {}),
    });
    return {
        get store() {
            const file = transport.connectionFilePath;
            if (file === null) return "managed-default";
            // The second is the first with no link on the way to the data home followed.
            const own = [defaultConnectionFilePath(getDataDir), connectionFilePath(getDataDir())];
            return own.includes(resolve(file)) ? "managed-default" : resolve(file);
        },
        call: (args) => transport.call(args),
        deleteSession: (...args) => transport.deleteSession(...args),
        closeSession: (sessionId) => transport.closeSession(sessionId),
        forgetRoute: (...args) => transport.forgetRoute(...args),
        hasSessionRoute: (sessionId) => transport.hasSessionRoute(sessionId),
        personOf: (sessionId, projectRoot) => transport.personOf(sessionId, projectRoot),
        endStarts: () => transport.endStarts(),
        generation: () => transport.generation,
        captureQueue: () => transport.captureQueue(),
        endBackoff: () => transport.endBackoff(),
        get unusedMs() {
            return transport.unusedMs;
        },
        awaitsFirstStart: () => transport.awaitsFirstStart(),
        disconnect: () => transport.disconnect(),
        end: () => transport.end(),
    };
}

/** The daemon client plus the teardown its owner calls when the runtime that created it is disposed. A disposed runtime that only closed its sessions would leave the transport's socket, channel poller, and ring mappings cached for the process lifetime, and a reload with a different connection file would then hold one live transport per reload. */
export interface HostModuleClient extends RustModeModuleClient {
    /**
     * Resolves with the daemon's own yes alone. `mayGo` is asked in the moment ahead of each send, and rejects the call
     * with nothing sent where it answers `false`.
     */
    deleteSession(sessionId: string, projectRoot: string, mayGo?: () => boolean): Promise<void>;
    closeSession(sessionId: string): void;
    forgetRoute(sessionId: string, projectRoot: string): Promise<void>;
    disconnect(): void;
    /** Ends the client with its instance. No later call begins. */
    end(): void;
}
