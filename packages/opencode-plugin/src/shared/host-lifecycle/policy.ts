/**
 * Shared lifecycle ownership policy: the one place that composes data-root
 * resolution, filesystem admission, the platform gate, bootstrap trust, the
 * native lifecycle transaction, and demand-start coalescing.
 *
 * Ownership rules (KTD13/KTD17): only `managed-default` connection origin may
 * reach {@link HostLifecyclePolicy.demandStart}; explicit connection files
 * and injected clients never construct a policy call. Concurrent managed
 * demands coalesce on one shared native start keyed by data root and startup
 * envelope; each caller races the shared promise against its own
 * signal/deadline, and a detaching caller never cancels the native work.
 *
 * Every operation returns one KTD12 v1 result object. Pre-native failures are
 * synthesized locally with the bounded no-follow root classifier; no raw
 * path, stderr text, or native error chain rides on any result.
 */

import { lstatSync, readdirSync, readFileSync, readlinkSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import type { ShownEndpoint } from "../bedrock";
import type { CaptureQueue } from "../capture-queue";
import type { AuthenticatedPeer, CatalogEntry } from "../host-client";
import { log } from "../logger";
import type { NetworkReport } from "../network-report";
import type { OpenFilesShortage } from "../open-files";
import { hasParentPathComponent } from "../path-spelling";
import { isHeldStrictly } from "../safe-ancestor";
import { DISPLAY_UNSAFE, shellQuote } from "../shell-quote";
import type { AwsCredentialsHealth } from "../source-health";
import { stableStringify } from "../stable-json";
import type { FailedRuns } from "../summarizer-failure";
import {
    BootstrapError,
    checkPlatform,
    type LifecycleFailureReason,
    launcherRefusal,
    type PlatformGate,
    type PlatformReaders,
    releaseRetainedBootstrap,
    type StagingFault,
} from "./bootstrap";
import {
    COMPATIBILITY_STAGES,
    type CompatibilityStage,
    type CompatibilityVerdict,
    compatibilityStageIndex,
    evaluateCompatibility,
    type ObservedEpochs,
} from "./compatibility";
import {
    classifyPreNativeRoots,
    DAEMON_RESULT_SCHEMA,
    type DaemonCheck,
    type DaemonCommand,
    type DaemonReadiness,
    type DaemonReason,
    type DaemonResultV1,
    type DaemonState,
    fixedStateForReason,
    preNativeState,
    probeFallbackVerdict,
    type Remediation,
    reasonPrecedence,
    remediationForReason,
} from "./contract";
import {
    LATE_START_MS,
    NativeLaunchError,
    type NativeLaunchTarget,
    type NativeLifecycleCommand,
    type NativeStartupEnvelope,
    runNativeLifecycle,
} from "./native-launcher";
import { currentManifestDigest, type PreparedManagedLaunchTarget } from "./owner";
import { type ConnectionOrigin, mayDemandStart } from "./ownership";
import {
    type AdmissionIo,
    admitLifecycleFilesystem,
    coordinationDirPath,
    type DataRootResolution,
    holdsUnfinishedCopy,
    lifecycleDirPath,
    newStoreDirectory,
    resolveLifecycleDataRoot,
    rootFaultOf,
    runtimeDirPath,
} from "./paths";
import { startingEnvironment } from "./starting-environment";
import { isBuildRefusal, STOP_THE_DAEMON, setSessionOutdated } from "./unconfirmed-daemon";

/** Managed Eidnara demand waits at most this long for storage (R11). */
export const STORAGE_HARD_BUDGET_MS = 5_000;
/** `status` and `doctor` wait at most this long for a running daemon's own report. */
export const OBSERVATION_HARD_BUDGET_MS = 5_000;
/** Fresh Linux request-to-authenticated-transport outer aggregate (hard). */
export const OUTER_AGGREGATE_MS = 60_000;
export function aggregateForTarget(_target: "linux-x64-gnu"): number {
    return OUTER_AGGREGATE_MS;
}

export type LifecycleCommand = "start" | "stop" | "restart" | "status" | "doctor";

export type StorageReadiness = "ready" | "starting" | "unavailable";

export type { CompatibilityStage } from "./compatibility";

export interface CompatibilitySnapshot {
    authenticatedPeer: AuthenticatedPeer;
    /** Compatibility alias retained for callers reading the staged snapshot. */
    authenticatedDaemonVersion?: string;
    /** Compatibility alias retained for callers fencing from the staged snapshot. */
    authenticatedDaemonId?: Uint8Array;
    /** The word of the daemon's `host.status`, with which `evaluateWire` judges its build. */
    wireDigest?: string | undefined;
    catalog: CatalogEntry[];
    epochs: ObservedEpochs;
    /** Last stage reached by the ordered authenticated compatibility probe. */
    evaluatedThrough?: CompatibilityStage;
    /** The names of the user's network settings that the daemon has, where it told them. */
    network?: NetworkReport;
    /** Where the daemon's Bedrock calls through Pi go, where it told that. */
    bedrock_endpoint?: ShownEndpoint;
    /** Where the daemon's AWS credentials are from, and how they stand, where it told that. */
    aws_credentials?: AwsCredentialsHealth;
}

export interface ObservationalHealth extends CompatibilitySnapshot {
    readiness: DaemonReadiness;
    summarizer_failures?: FailedRuns;
    open_files?: OpenFilesShortage;
    memory_capture?: CaptureQueue;
}

/** Thrown after ring attachment and authentication when a control probe fails. */
export class ReadinessProbeControlError extends Error {
    constructor(cause: unknown) {
        super("readiness control probe failed", { cause });
        this.name = "ReadinessProbeControlError";
    }
}

/**
 * Elapsed-time source for every lifecycle budget.
 *
 * `Date.now()` is a wall clock and can step in either direction: a backward
 * correction makes elapsed time negative and hands the native child more than
 * its platform's qualified aggregate, while a forward correction expires a live
 * request that has barely started. Budgets are durations, so they are measured
 * on a monotonic timeline — the same basis, and the same reason, as the client's
 * `Deadline`.
 *
 * `performance.now()` does not advance across system suspend. That is the right
 * trade here: it can never over-grant, and expiring on resume would need an
 * explicit second signal rather than a clock that also jumps for timezone and
 * NTP corrections.
 */
export function monotonicNow(): number {
    return performance.now();
}

/** `setTimeout` coerces delays above this limit to 1 ms, detaching waiters before their deadlines. */
const MAX_TIMER_DELAY_MS = 2_147_483_647;

function timerDelay(deadlineMs: number): number {
    return Math.min(deadlineMs, MAX_TIMER_DELAY_MS);
}

function nativeChildRan(error: unknown): boolean {
    return error instanceof NativeLaunchError && error.childMayHaveActed;
}

/** `lifecycle_busy`, `connections_full`, `harness_unavailable` and the three reasons of a data root that does not resolve or is refused return before the binary spawns or stops anything. */
const DAEMON_AS_FOUND_REASONS: ReadonlySet<DaemonReason> = new Set([
    "already_running",
    "already_stopped",
    "lifecycle_busy",
    "connections_full",
    "harness_unavailable",
    "no_data_dir",
    "data_dir_too_long",
    "data_dir_insecure",
]);

/** A restart that reports both effects uncommitted also left the daemon as found, whatever its reason. */
function daemonAsFound(native: DaemonResultV1): boolean {
    if (DAEMON_AS_FOUND_REASONS.has(native.reason)) return true;
    const effects = native.effects;
    return effects !== null && !effects.stop_committed && !effects.start_committed;
}

export class WaiterDetachedError extends Error {
    /**
     * `ETIMEDOUT` for a deadline detach, so callers that classify retryability on `code`
     * see a timeout. The class itself still tells the transport this was one caller's
     * deadline and must not arm the transport-wide connect backoff.
     */
    readonly code?: string;
    /** The caller waited for a managed startup. */
    readonly isOfStartup: boolean;
    /** The native start that the caller let go of. It goes on, and its end can still be heard. */
    start?: Promise<DaemonResultV1>;

    /** `message` names what the caller waited for where that is no managed startup. */
    constructor(
        readonly cause_kind: "aborted" | "deadline",
        message?: string,
    ) {
        super(message ?? `managed startup waiter detached: ${cause_kind}`);
        this.isOfStartup = message === undefined;
        this.name = "WaiterDetachedError";
        if (cause_kind === "deadline") {
            this.code = "ETIMEDOUT";
        }
    }
}

/** A retained launcher, which the disk can refuse later, or the binary of a test. */
type LaunchTarget =
    | PreparedManagedLaunchTarget
    | Extract<NativeLaunchTarget, { kind: "test-binary" }>;

export interface LifecyclePolicyOptions {
    env?: Record<string, string | undefined>;
    /** What the process was started with, asked at each start of the daemon; by default `startingEnvironment`. */
    startedEnvironment?: () => Readonly<Record<string, string | undefined>>;
    /** The managed factory's selection for this attempt, including a failed initial lookup. */
    resolvedRoot?: DataRootResolution;
    /**
     * The trusted launch target for native lifecycle commands: a retained
     * verified bootstrap descriptor in production, or the explicit test-only
     * binary injection used by this repo's dev/test path. `null` means no
     * trusted retained current-release bootstrap exists, so observational
     * commands use the no-probe classifier and mutating commands fail with
     * the package-path reason.
     */
    launchTarget?: LaunchTarget | null;
    /** Pre-resolve failure for mutating commands and `doctor`, already reduced to a closed reason. */
    bootstrapFailure?: LifecycleFailureReason;
    /** What `bootstrapFailure` knew of the directory that takes the launcher. */
    stagingFault?: StagingFault;
    platformReaders?: PlatformReaders;
    admissionIo?: AdmissionIo;
    /**
     * Post-transport storage probe used by managed Eidnara demand.
     * The default reports `ready` for explicit and test-only policy instances.
     *
     * `expectedDaemonId` is the incarnation compatibility just certified. A probe
     * that cannot observe that incarnation must reject rather than report a
     * reading from another one, because the caller fences its traffic to the
     * certified identity and would act on readiness it will never reach.
     * A probe that cannot read the storage state rejects too, and the policy then reports
     * `unavailable` with `storageReported` false.
     * U4 wires the real Eidnara status call. There is no
     * permissive default: an unset probe reports `unavailable`, because a
     * default of `ready` would authorize application bodies against a daemon
     * whose storage state was never examined. Explicit CLI flows are
     * unaffected — they never reach `demandStart`.
     *
     * `signal` is the demanding caller's own; it releases this caller's share of
     * any coalesced observation and never cancels work another caller awaits.
     */
    storageProbe?: (
        budgetMs: number,
        expectedDaemonId?: Uint8Array,
        signal?: AbortSignal,
    ) => Promise<StorageReadiness>;
    /**
     * Authenticated daemon, catalog, and Eidnara epoch snapshot for demand.
     * Managed demand fails closed with `native_probe_unavailable` when this is
     * unset: a start whose incarnation was never certified authorizes nothing.
     */
    compatibilityProbe?: (budgetMs: number, signal?: AbortSignal) => Promise<CompatibilitySnapshot>;
    /** Authenticated route-free component health for status and doctor. */
    readinessProbe?: (budgetMs: number) => Promise<ObservationalHealth>;
    /** Dev/test payload directory forwarded to native start/restart. */
    payloadDir?: string;
    /** Parent-trusted payload manifest digest paired with `payloadDir`. */
    payloadManifestDigest?: string;
    /** Deferred certified package lookup after native current validation says missing. */
    payloadDirFallback?: () => string | null;
    /** Credential-only fallback used by CLI start/restart callers. */
    defaultStartupEnvelope?: NativeStartupEnvelope;
    /** Start and restart without a caller envelope refuse with this reason. */
    startupRefusal?: DaemonReason;
    outerAggregateMs?: number;
}

/**
 * Synthesize a pre-native v1 result.
 *
 * `effectsKnown` distinguishes a failure that provably committed nothing —
 * the native binary was never invoked — from one whose native transaction was
 * killed mid-flight and whose outcome is therefore unknown. Only the former
 * may state `stop_committed`/`start_committed`; the latter reports `null`,
 * because asserting `false` for a SIGKILLed restart would tell an operator the
 * old incarnation is still serving when the stop may already have committed.
 */
function localResult(
    command: LifecycleCommand,
    ok: boolean,
    state: DaemonState,
    reason: DaemonReason,
    effectsKnown = true,
): DaemonResultV1 {
    return {
        schema: DAEMON_RESULT_SCHEMA,
        command,
        ok,
        state,
        reason,
        remediation: remediationForReason(reason),
        effects:
            command === "restart" && effectsKnown
                ? { stop_committed: false, start_committed: false }
                : null,
        readiness: null,
        checks: [],
        versions: {
            release: hostRelease.release.version,
            proof: null,
            daemon: null,
            context: null,
            local_embeddings: null,
            model_execution: null,
        },
    };
}

/**
 * Reason for a native command whose child was killed at the deadline, keyed by
 * the caller-facing command. `status` and `doctor` run no startup or shutdown:
 * the killed child was the read-only probe, so the daemon was left unobserved
 * rather than left mid-transaction.
 */
const TIMEOUT_REASON: Record<LifecycleCommand, DaemonReason> = {
    start: "startup_timeout",
    restart: "startup_timeout",
    stop: "shutdown_timeout",
    status: "native_probe_unavailable",
    doctor: "native_probe_unavailable",
};

/**
 * The verdict of a running daemon that gave no report. It rests on the lock and the lifecycle record alone, so it
 * carries the warning that `eidnara-host status` adds to its own.
 */
function withoutReport(result: DaemonResultV1): DaemonResultV1 {
    // The refusal of another build's daemon stays the one thing that is said of it.
    if (!result.ok) return result;
    const reason = "host_status_unobserved";
    const unobserved: DaemonCheck = {
        id: "readiness.transport",
        status: "warn",
        reason,
        remediation: remediationForReason(reason),
    };
    return {
        ...result,
        checks: [...result.checks, unobserved].sort((left, right) =>
            left.id.localeCompare(right.id),
        ),
    };
}

/** A synthesized `shutdown_timeout` takes `stopping`, the state that asserts no daemon observation; other timeout reasons use the root classifier's state. */
function timeoutResult(
    command: LifecycleCommand,
    root: string,
    effectsKnown: boolean,
): DaemonResultV1 {
    const reason = TIMEOUT_REASON[command];
    const state = fixedStateForReason(reason) ?? preNativeState(classifyPreNativeRoots(root));
    return localResult(command, false, state, reason, effectsKnown);
}

/** A native start without an authenticated compatibility snapshot must not authorize traffic against its daemon. */
function unprovenCompatibility(result: DaemonResultV1): DaemonResultV1 {
    return {
        ...result,
        ok: false,
        reason: "native_probe_unavailable",
        remediation: remediationForReason("native_probe_unavailable"),
        versions: { ...result.versions, proof: null },
    };
}

/**
 * JSON round-trip evaluates `toJSON` and getters once before deriving both the coalescing key and launch payload.
 * An envelope with no JSON form is passed through unchanged so the launcher reports its typed usage error, and is marked so it never shares a start.
 */
function normalizedEnvelope(envelope: NativeStartupEnvelope | undefined): {
    envelope: NativeStartupEnvelope | undefined;
    serializable: boolean;
} {
    if (envelope === undefined) return { envelope: undefined, serializable: true };
    let wire: string | undefined;
    try {
        wire = JSON.stringify(envelope);
    } catch {
        return { envelope, serializable: false };
    }
    if (wire === undefined) return { envelope, serializable: false };
    return { envelope: JSON.parse(wire) as NativeStartupEnvelope, serializable: true };
}

/**
 * Only demands with the same envelope identity may share a result. Native `start` checks the managed payload digest
 * before adding a runner: `native_payload_invalid` refuses a different running payload of the same wire. An admitted join
 * reports `already_running` even if it cannot add a missing runner or has other credentials, since the daemon retains its own.
 * Keys are normalized so wire-identical envelopes coalesce however their callers built the object.
 */
function envelopeIdentity(envelope: NativeStartupEnvelope | undefined): string {
    return envelope === undefined ? "" : stableStringify(envelope);
}

export interface DemandStartRequest {
    origin: ConnectionOrigin;
    capability: "context" | "local_embeddings";
    signal?: AbortSignal;
    deadlineMs?: number;
    /** When the caller came, by {@link monotonicNow}, where this process prepared the start ahead of the call. `deadlineMs` counts from then. */
    cameAt?: number;
    startupEnvelope?: NativeStartupEnvelope;
    /**
     * Hears the {@link HostLifecyclePolicy.newStore} of the start that this demand makes, once that start ends and also
     * where the caller has left by then. A demand that joins a start of another hears nothing.
     */
    onNewStore?: (directory: string) => void;
}

/** Said of a start that got no daemon where a copy of its files is not done. One that was cut off lies there as well. */
const UNFINISHED_COPY =
    "A copy of the daemon's files is not finished. On a slow disk that takes minutes. A start that still writes it goes on, and a later start finds the files or copies them again.";
/** The reasons that a start or a look has while such a copy is written. */
const REASONS_BESIDE_A_COPY: ReadonlySet<string> = new Set([
    "startup_timeout",
    "lifecycle_busy",
    "starting",
]);

function copyBeside(reason: string, dataRoot: string): string | undefined {
    return REASONS_BESIDE_A_COPY.has(reason) && holdsUnfinishedCopy(dataRoot)
        ? UNFINISHED_COPY
        : undefined;
}

/** Writes the failure of a start to the plugin's log. A caller that has gone hears of it nowhere else. */
function logFailedStart(reason: DaemonReason, dataRoot?: string): void {
    const copy = dataRoot === undefined ? undefined : copyBeside(reason, dataRoot);
    log.warn(
        `[managed-start] a start of the daemon failed: ${reason}${copy === undefined ? "" : `. ${copy}`}`,
    );
}

export interface DemandStartOutcome {
    result: DaemonResultV1;
    /**
     * Storage readiness at return time for `context` capability.
     * Callers must send no Rust application body unless this is `ready`.
     */
    storage: StorageReadiness | null;
    /**
     * `true` when the storage probe returned `storage`, including `unavailable`; `false` when a
     * failed storage observation made `storage` `unavailable`.
     */
    storageReported?: boolean;
    /** Authenticated incarnation that passed compatibility; bind application traffic to it. */
    authenticatedDaemonId?: Uint8Array;
    /**
     * Identity of the shared native start or compatibility probe this outcome derives from.
     * Coalesced demands return outcomes with one `attempt`, so a consumer counting failures
     * counts the attempt, not its waiters.
     */
    attempt?: object;
}

/**
 * The zone that a value of `TZ` names, or `undefined` where the daemon is to take the machine's. A leading colon and the
 * directory of a zone file say nothing of the zone. Any other path names a file that every project's daemon would read, and
 * an empty value would be read as UTC.
 */
export function zoneName(value: string | undefined): string | undefined {
    const name = value
        ?.replace(/^:/, "")
        .replace(/^\/(?:.*\/)?zoneinfo\/(?:(?:posix|right)\/)?/, "");
    return !name || name.startsWith("/") || name.includes("..") ? undefined : name;
}

/**
 * The served daemon runs with an otherwise empty environment. The two path names of `env` locate the
 * user-tier `eidnara.jsonc` and pass only when absolute. The zone, by which the guidance date is told, is
 * that of `started`: the daemon serves every project, so what one of them has set since does not count.
 */
export function configLocationEnv(
    env: Readonly<Record<string, string | undefined>>,
    started: Readonly<Record<string, string | undefined>>,
): Record<string, string> {
    const forwarded: Record<string, string> = {};
    for (const name of ["XDG_CONFIG_HOME", "HOME"] as const) {
        const value = env[name];
        if (typeof value === "string" && value.length > 0 && value.startsWith("/")) {
            forwarded[name] = value;
        }
    }
    const zone = zoneName(started.TZ);
    if (zone !== undefined) forwarded.TZ = zone;
    return forwarded;
}

/** For a status or a doctor behind an upgrade: neither puts the launcher in place that could look, and a stop does. */
const NOT_RUN_HERE = `This build of Eidnara has not started or stopped a daemon here yet, so it cannot tell whether one runs. Behind an upgrade the one from before can. ${STOP_THE_DAEMON}`;

const LINKED = "it is a symbolic link, and Eidnara needs the directory itself here.";

const OWN = hostRelease.layout.managed_subtree;
const STORES = `${OWN}/${hostRelease.layout.storage_subdirectory}`;
/** The first five of {@link OPENED_AS_OWN}, by their names below the data root: a link there is refused to a stop too. */
const REFUSED_TO_A_STOP = [
    hostRelease.coordination.directory,
    OWN,
    `${OWN}/host-bootstrap`,
    `${OWN}/host-bootstrap/${hostRelease.release.version}`,
    `${OWN}/${hostRelease.layout.runtime_directory}`,
];
/** The directories that keep the Kernel's store from opening where one is a link. The first two keep the Memory Store too. */
const OF_THE_KERNEL = [
    OWN,
    STORES,
    `${STORES}/kernel`,
    `${STORES}/kernel/artifacts`,
    `${STORES}/kernel/artifacts/objects`,
    `${STORES}/kernel/artifacts/tmp`,
    `${STORES}/kernel/leases`,
];
/** The directories below the data root that the launcher, the host or a store opens as its own and refuses as a link, each behind those above it. The last one is opened by a model's run alone. */
const OPENED_AS_OWN = [
    ...REFUSED_TO_A_STOP,
    `${OWN}/lifecycle`,
    `${OWN}/lifecycle/generations`,
    `${OWN}/harness-closures`,
    `${OWN}/model_execution`,
    `${OWN}/model_execution/runs`,
    `${OWN}/sqlite-tmp`,
    ...OF_THE_KERNEL.slice(1),
    `${OWN}/model_execution/cwd`,
];

const inStores = (name: string): string => `${STORES}/${name}`;
/** The directories that a plugin makes and uses itself, behind the two above them. A link at one leaves what it holds out, and refuses no daemon. */
const OF_A_PLUGIN = [
    OWN,
    STORES,
    ...["opened-pi", "deletions", "deletions-here", "model-context-limits", "notices"].map(
        inStores,
    ),
    inStores("rpc"),
];

/** Where a link keeps a store of a running daemon from opening, by the reason of each store that did not open. */
export const PLACES_OF: Partial<Record<DaemonReason, readonly string[]>> = {
    storage_starting: OF_THE_KERNEL.slice(0, 2),
    storage_unavailable: OF_THE_KERNEL.slice(0, 2),
    kernel_starting: OF_THE_KERNEL,
    kernel_unavailable: OF_THE_KERNEL,
};

/** The advice of the reasons that no link below the data root brings about. It stands, and a later result names the link. */
const IS_OF_ANOTHER_CAUSE: ReadonlySet<Remediation | null> = new Set([
    "set_data_directory",
    "use_supported_platform",
    "use_supported_install_layout",
    "align_versions",
    "free_storage",
    "close_a_terminal",
    "inspect_local_embeddings",
]);

/** The first of `places` that is no directory, where that is a link. One that cannot be looked at is a fault of its own. */
function linkAt(dataRoot: string, places: readonly string[]): string | undefined {
    const entryAt = (own: string) => lstatSync(join(dataRoot, own), { throwIfNoEntry: false });
    try {
        const place = places.find((own) => entryAt(own)?.isDirectory() === false);
        return place && entryAt(place)?.isSymbolicLink() ? place : undefined;
    } catch {
        return undefined;
    }
}

/**
 * A stop of the daemon of `root`, or another `command`, which meets that root from any shell. Where the root has more than
 * `most` characters or does not stand in a command as it is shown, the harness's variables are named.
 */
export const stopOf = (root: string, most = Number.POSITIVE_INFINITY, command = "daemon stop") =>
    root.length > most || DISPLAY_UNSAFE.test(root) || root.includes("'")
        ? `\`eidnara ${command}\` with its HOME and XDG_DATA_HOME`
        : `\`XDG_DATA_HOME=${shellQuote(root)} eidnara ${command}\``;

/**
 * How the daemon of `dataRoot` ends where a link keeps a stop from it, with no number where not exactly one process is it. Its
 * standard output is the log there, and no other data root's daemon has that file. A log that was moved is the same file on
 * its disk. Elsewhere the daemon holds the one that is gone, which the system shows by its name and " (deleted)"; the name
 * alone can be that of a daemon in a container. The number of the process is read as the line is printed and never kept,
 * since it can be another's later.
 */
function endOfDaemon(dataRoot: string): string {
    const log = join(coordinationDirPath(dataRoot), "eidnara.log");
    const fileAt = (at: string): string => `${statSync(at).dev}:${statSync(at).ino}`;
    const [id, ...others] = readdirSync("/proc").filter((entry) => {
        const fd = `/proc/${entry}/fd/1`;
        try {
            const isHost = /^eidnara-host\0/.test(readFileSync(`/proc/${entry}/cmdline`, "utf8"));
            return isHost && (readlinkSync(fd).startsWith(`${log} `) || fileAt(fd) === fileAt(log));
        } catch {
            return false;
        }
    });
    if (!id || others[0]) return ", make sure that no `eidnara-host` of this data home runs";
    return `, run \`kill ${id} && tail --pid=${id} -f /dev/null\`, which ends this data home's daemon and waits for its end`;
}

/**
 * Names the first of `places` below `dataRoot` that is no directory, where that is a link, for a result that is not ok: what
 * refuses the link says that it is no directory, or nothing of it. No link is followed but to tell the daemon's own log, and
 * nothing is written. Where the step that refused a start recorded a `fault` that is none of these links, that is the cause.
 * A notice that comes by itself is short, and holds no number of a process, since it can be read an hour later.
 */
export function linkObstacle(
    dataRoot: string,
    places: readonly string[] = OPENED_AS_OWN,
    isNotice = false,
    fault?: StagingFault,
): string | undefined {
    const place = linkAt(dataRoot, places);
    const refused = places.filter((own) => !fault || join(dataRoot, own) === fault.directory);
    if (place === undefined || linkAt(dataRoot, refused) === undefined) return undefined;
    const link = shellQuote(join(dataRoot, place));
    const cannot = `Eidnara cannot use ${link}: ${LINKED}`;
    const isStopped = !REFUSED_TO_A_STOP.includes(place);
    const most = isNotice ? 40 : undefined;
    if (isNotice && !isStopped)
        return `${cannot} ${stopOf(dataRoot, most, "doctor")} says how to end the daemon and put the directory back.`;
    const end = isStopped ? `, run ${stopOf(dataRoot, most)}` : endOfDaemon(dataRoot);
    const steps = `${cannot} Close every harness${end}, then remove the link, and move the directory back if you moved it.`;
    if (isNotice) return steps;
    return DISPLAY_UNSAFE.test(link)
        ? `${steps} A path in question holds characters that cannot be shown, so no command names it here.`
        : `${steps} \`namei -l ${link}\` shows the link.`;
}

/** {@link linkObstacle} of a plugin's own directories, those of its projects' port files among them, also beside a daemon that is well. */
export function pluginLink(dataRoot: string): string | undefined {
    const link = linkObstacle(dataRoot, OF_A_PLUGIN);
    // By the name that `rpcPortDir` gives a project's directory. Another entry is nobody's.
    const isProjects = (name: string): boolean => /^[0-9a-f]{16}$/.test(name);
    try {
        const projects = link
            ? []
            : readdirSync(join(dataRoot, inStores("rpc"))).filter(isProjects);
        const places = projects.map((name) => inStores(`rpc/${name}`));
        return link ?? linkObstacle(dataRoot, places);
    } catch {
        return undefined;
    }
}

/** What {@link linkObstacle} says, as it stands or escaped for a screen. A path stands between quotes, so its words match nothing here. */
const OF_A_LINK = new RegExp(`^Eidnara cannot use '(?:[^']|'\\\\+'')*': ${LINKED}`);

export const namesLink = (obstacle = ""): boolean => OF_A_LINK.test(obstacle);

/**
 * What stands in the way of a start, as the step that refused it knew it: how the directories are right, and a
 * command that shows where one is not. This function reads no file. The text holds paths as they are, so
 * whoever shows the text escapes it. For a root that was refused as its links were followed, `refusedAt` is where.
 */
export function startObstacle(
    reason: string,
    dataRoot: string,
    staging?: StagingFault,
    refusedAt?: StagingFault,
): string | undefined {
    const look = (...paths: string[]): string =>
        paths.some((at) => DISPLAY_UNSAFE.test(at))
            ? "A path in question holds characters that cannot be shown, so no command stands here."
            : `\`namei -l ${paths.map(shellQuote).join(" ")}\` shows owners, modes and links.`;
    // What the walk of a start asks of `directory` and of each one above it.
    const owned = (directory: string): string =>
        `belong to you or to root, and be writable for nobody else, unless it is sticky as /tmp is. ${
            isHeldStrictly(directory)
                ? "Above the first one named eidnara or .eidnara-coordination the"
                : "The"
        } group may write too if its id is your user id and you are not root.`;
    const cureOf = (fault: StagingFault | undefined): string =>
        fault?.cure === undefined || DISPLAY_UNSAFE.test(fault.directory)
            ? ""
            : ` \`${fault.cure} ${shellQuote(fault.directory)}\` takes that away.`;
    const cure = cureOf(staging);
    const links =
        "followed only where it belongs to you or to root and lies in a directory that only its owner can write, so not in /tmp itself, and on the way to it no group may write.";
    if (reason === "data_dir_too_long")
        return (
            `Eidnara's data root ${shellQuote(dataRoot)}, as it is behind every link, has ${Buffer.byteLength(dataRoot)} bytes, and 84 are the most: ` +
            "the path of a socket below it has no room for more. Set XDG_DATA_HOME to a shorter absolute path wherever the harness and " +
            "`eidnara` start. OpenCode keeps its own sessions and sign-in below XDG_DATA_HOME too, and looks for them there then."
        );
    if (reason === "unsupported_filesystem")
        // The path can be long, and a toast shows the beginning alone. A fault of the root itself is the mount check's.
        return staging?.directory === dataRoot
            ? `Eidnara starts no daemon on its data root: the table of mounts did not tell what file system it is on. Where this process cannot read that table, another data root does not help. Data root: ${shellQuote(dataRoot)}.`
            : `The data root's file system runs no program or is unsupported. Set XDG_DATA_HOME, for the harness and \`eidnara\`, to a directory on a local disk where programs run, by the steps in the README ("Another \`XDG_DATA_HOME\`"); without them memories and OpenCode's sessions stay behind. Data root: ${shellQuote(dataRoot)}.`;
    if (reason === "data_dir_insecure" && refusedAt !== undefined) {
        const { directory, fault } = refusedAt;
        const command = cureOf(refusedAt);
        const at = directory === dataRoot ? shellQuote(dataRoot) : `at ${shellQuote(directory)}`;
        // A path can be long, and a toast shows the beginning alone. So each stands once, the directory in its command
        // where there is one, and the command that looks comes last.
        const refusal = command
            ? `Eidnara refuses its data root: there is a directory on the way, and ${fault}.${command}`
            : `Eidnara refuses its data root ${at}: ${fault}.`;
        // A name that is wrong as it is spelled has nothing behind it to look at.
        if (dataRoot.includes("\uFFFD") || hasParentPathComponent(dataRoot)) return refusal;
        return `${refusal} A link on the way must lie in a directory that only its owner can write, so not in /tmp itself. ${look(dataRoot)}`;
    }
    if (staging !== undefined && (reason === "native_payload_invalid" || reason === "wedged")) {
        const cannot = reason === "wedged" ? "use" : "put its launcher into";
        return `Eidnara cannot ${cannot} ${shellQuote(staging.directory)}: ${staging.fault}.${cure} ${look(staging.directory)} Eidnara's directories are right where they belong to you, you can write them, and nobody else can open or write them.`;
    }
    if (reason === "data_dir_insecure" && staging !== undefined)
        return `Eidnara cannot use ${shellQuote(staging.directory)}: ${staging.fault}.${cure} ${look(staging.directory)} It and each directory above it must be a directory and no link, ${owned(staging.directory)}`;
    if (reason === "data_dir_insecure")
        return `Eidnara refuses its data root ${shellQuote(dataRoot)} or a directory above it. ${look(dataRoot)} Where a group may write one and must not, \`chmod g-w <directory>\` takes that away. You must be able to open each. Each must ${owned(dataRoot)} That does not hold for a directory with an access list of its own, which \`getfacl\` shows. A symbolic link among them is ${links}`;
    if (reason === "wedged") {
        const own = [coordinationDirPath, lifecycleDirPath, runtimeDirPath];
        const three = own.map((at) => at(dataRoot));
        // The command names them. Without it the text does, and the root once.
        const names = three.map((at) => relative(dataRoot, at)).join(", ");
        const unsafe = DISPLAY_UNSAFE.test(dataRoot);
        const below = unsafe ? ` Look at ${names} below ${shellQuote(dataRoot)}.` : "";
        return `A daemon hangs, or one of Eidnara's own directories is not as it has to be.${below} ${look(...three)} Each of the three that exists is right where it belongs to you and nobody else can open or write it.`;
    }
    return undefined;
}

/** {@link startObstacle} for a root that the environment names and that was refused before anything looked behind it. */
export function refusedRootObstacle(
    resolution: DataRootResolution | undefined,
): string | undefined {
    if (resolution === undefined || resolution.ok || !("root" in resolution)) return undefined;
    const refusedAt = rootFaultOf(resolution);
    return refusedAt && startObstacle(resolution.reason, resolution.root, undefined, refusedAt);
}

export class HostLifecyclePolicy {
    private readonly env: Record<string, string | undefined>;
    private readonly startedEnvironment: () => Readonly<Record<string, string | undefined>>;
    private readonly resolvedRoot: DataRootResolution | undefined;
    private launchTarget: LaunchTarget | null;
    private bootstrapFailure: LifecycleFailureReason | undefined;
    private stagingFault: StagingFault | undefined;
    /** The directory at which a command's look at the data root ended, under the refusal that this command answered. */
    private readonly rootFaults = new WeakMap<DaemonResultV1, StagingFault>();
    /** The directory in which a start or a restart begins a new store, under the result that it answered. */
    private readonly newStores = new WeakMap<DaemonResultV1, string>();
    private readonly platformReaders: PlatformReaders | undefined;
    private readonly admissionIo: AdmissionIo | undefined;
    private readonly storageProbe: (
        budgetMs: number,
        expectedDaemonId?: Uint8Array,
        signal?: AbortSignal,
    ) => Promise<StorageReadiness>;
    private readonly compatibilityProbe:
        | ((budgetMs: number, signal?: AbortSignal) => Promise<CompatibilitySnapshot>)
        | undefined;
    private readonly readinessProbe:
        | ((budgetMs: number) => Promise<ObservationalHealth>)
        | undefined;
    private readonly payloadDir: string | undefined;
    private readonly payloadManifestDigest: string | undefined;
    private readonly payloadDirFallback: (() => string | null) | undefined;
    private readonly defaultStartupEnvelope: NativeStartupEnvelope | undefined;
    private readonly startupRefusal: DaemonReason | undefined;
    private readonly outerAggregateMs: number | undefined;
    private readonly inflightStarts = new Map<string, Promise<DaemonResultV1>>();
    /** One in-flight compatibility probe per data root, keyed independently of capability. */
    private readonly inflightCompatibility = new Map<
        string,
        { generation: number; snapshot: Promise<CompatibilitySnapshot> }
    >();
    /** Advances after each native mutation unless the daemon is provably as the command found it; see `invokeMutation`. */
    private lifecycleGeneration = 0;
    private platformGateResult: PlatformGate | undefined;

    constructor(options: LifecyclePolicyOptions = {}) {
        this.env = options.env ?? process.env;
        this.startedEnvironment = options.startedEnvironment ?? startingEnvironment;
        this.resolvedRoot = options.resolvedRoot;
        this.launchTarget = options.launchTarget ?? null;
        this.bootstrapFailure = options.bootstrapFailure;
        this.stagingFault = options.stagingFault;
        this.platformReaders = options.platformReaders;
        this.admissionIo = options.admissionIo;
        // Fail closed: an unwired probe must not assert readiness.
        this.storageProbe =
            options.storageProbe ??
            (async () => {
                throw new Error("no storage probe is wired");
            });
        this.compatibilityProbe = options.compatibilityProbe;
        this.readinessProbe = options.readinessProbe;
        this.payloadDir = options.payloadDir;
        this.payloadManifestDigest = options.payloadManifestDigest;
        this.payloadDirFallback = options.payloadDirFallback;
        this.defaultStartupEnvelope = options.defaultStartupEnvelope;
        this.startupRefusal = options.startupRefusal;
        this.outerAggregateMs = options.outerAggregateMs;
    }

    /**
     * The target as a native call takes it, asked anew for each. Once the disk has refused the retained launcher, this
     * policy lets go of it for good, and a start needs a policy with another copy.
     */
    private currentTarget(): LaunchTarget | null {
        const target = this.launchTarget;
        if (target?.kind !== "retained-fd") return target;
        const refusal = launcherRefusal(target.retained);
        if (refusal === undefined) return target;
        this.launchTarget = null;
        this.bootstrapFailure = "native_payload_invalid";
        this.stagingFault = refusal;
        releaseRetainedBootstrap(target.retained);
        return null;
    }

    /** A retained target owns the descriptor and the coalescing state of later starts. */
    get hasLaunchTarget(): boolean {
        return this.currentTarget() !== null;
    }

    /** Count of live coalesced startups; test observability only. */
    get inflightStartCount(): number {
        return this.inflightStarts.size;
    }

    async start(
        startupEnvelope: NativeStartupEnvelope | undefined = this.defaultStartupEnvelope,
    ): Promise<DaemonResultV1> {
        if (startupEnvelope === undefined && this.startupRefusal !== undefined) {
            return localResult("start", false, "unavailable", this.startupRefusal);
        }
        return this.mutatingCommand("start", startupEnvelope);
    }

    async stop(): Promise<DaemonResultV1> {
        return this.mutatingCommand("stop");
    }

    /** One native restart transaction; never emulated as TS stop+start. */
    async restart(
        startupEnvelope: NativeStartupEnvelope | undefined = this.defaultStartupEnvelope,
    ): Promise<DaemonResultV1> {
        if (startupEnvelope === undefined && this.startupRefusal !== undefined) {
            return localResult("restart", false, "unavailable", this.startupRefusal);
        }
        return this.mutatingCommand("restart", startupEnvelope);
    }

    async status(): Promise<DaemonResultV1> {
        return this.observationalCommand("status");
    }

    async doctor(): Promise<DaemonResultV1> {
        return this.observationalCommand("doctor");
    }

    /** What the step that refused a start knew beside the reason, for the user. It can name a path, so no result carries it. */
    obstacle(result: DaemonResultV1, isNotice = false): string | undefined {
        const data = this.resolvedRoot ?? resolveLifecycleDataRoot(this.env);
        if (result.ok) return undefined;
        if (!data.ok) return refusedRootObstacle(data);
        const recorded = this.rootFaults.get(result) ?? this.stagingFault;
        const fault = startObstacle(result.reason, data.root, recorded) ? recorded : undefined;
        const isOther = IS_OF_ANOTHER_CAUSE.has(remediationForReason(result.reason));
        const places = isOther ? [] : PLACES_OF[result.reason];
        const link = linkObstacle(data.root, places, isNotice, fault);
        if (link !== undefined) return link;
        if (
            result.reason === "native_probe_unavailable" &&
            this.launchTarget === null &&
            this.bootstrapFailure === undefined
        )
            return NOT_RUN_HERE;
        const copy = copyBeside(result.reason, data.root);
        if (copy !== undefined) return copy;
        return startObstacle(
            result.reason,
            data.root,
            this.rootFaults.get(result) ?? this.stagingFault,
        );
    }

    /** The directory of the store that the start or restart of `result` begins, where none was. It names a path, so no result carries it. */
    newStore(result: DaemonResultV1): string | undefined {
        return this.newStores.get(result);
    }

    /**
     * Managed demand-start with KTD17 coalescing. Only `managed-default`
     * origin is accepted; the shared native start is keyed by data root,
     * callers race it against their own signal/deadline, and a settled promise
     * is evicted so no rejection becomes a permanent latch. For the
     * `context` capability, the outcome additionally reports storage
     * readiness after waiting at most the 5-second hard budget.
     */
    async demandStart(request: DemandStartRequest): Promise<DemandStartOutcome> {
        if (!mayDemandStart(request.origin)) {
            throw new Error(`connection origin ${request.origin} is lifecycle-neutral`);
        }
        const startedAt = monotonicNow();
        // Validated at entry, for every caller, before the shared start is even
        // looked up. A caller with no live interest must not create a start —
        // `start()`'s synchronous prefix reaches `spawn()` before any await, so
        // it would launch a mutating child nobody is waiting for. And a caller
        // *joining* an existing start must not be admitted either: `raceWaiter`
        // subtracts elapsed time and `NaN` stays `NaN`, while `setTimeout`
        // coerces both `NaN` and `Infinity` to a 1ms delay, so a non-finite
        // budget yields either a ~1ms detach or — if the shared start settles
        // within one microtask drain — a result adopted on an invalid budget.
        // Identical input would then resolve or reject depending only on whether
        // another demand happened to be in flight.
        //
        // Rejecting a caller is not cancelling: the shared promise stays in the
        // map untouched, so every other waiter is unaffected, which is the
        // detach-only guarantee this design actually requires.
        //
        // The budget is asked as the caller brought it. One whose time then went
        // into this process's own preparation (the launcher's copy and its hashes,
        // the envelope, the key below) did have a live interest, and no one else
        // may ask before the next message. So the start begins, and `raceDetached`
        // lets that caller go at once.
        if (request.signal?.aborted) throw new WaiterDetachedError("aborted");
        if (
            request.deadlineMs !== undefined &&
            (!Number.isFinite(request.deadlineMs) || request.deadlineMs <= 0)
        ) {
            throw new WaiterDetachedError("deadline");
        }
        const callerDeadlineAt =
            request.deadlineMs === undefined
                ? undefined
                : (request.cameAt ?? startedAt) + request.deadlineMs;
        const rootResolution = this.resolvedRoot ?? resolveLifecycleDataRoot(this.env);
        // The data root alone identifies the host: `start()` takes no
        // capability and one daemon serves them all, so keying on capability
        // would launch a second native start that only collides with the
        // first on the transaction lock.
        const rootKey = "root" in rootResolution ? rootResolution.root : "\u0000no-root";
        // One serialized snapshot is both the coalescing key and the native start's input, so a stateful `toJSON` cannot make coalesced demands launch with different envelopes.
        const { envelope: startupEnvelope, serializable } = normalizedEnvelope(
            request.startupEnvelope ?? this.defaultStartupEnvelope,
        );
        const key = `${rootKey}\u0000${envelopeIdentity(startupEnvelope)}`;
        // Serialization ran caller-supplied code that can exhaust the aggregate budget or abort the signal; neither may then spawn.
        if (request.signal?.aborted) throw new WaiterDetachedError("aborted");
        const aggregateMs = this.compatibilityAggregateMs();
        const aggregateDeadlineAt = startedAt + aggregateMs;
        if (rootResolution.ok && monotonicNow() >= aggregateDeadlineAt) {
            return { result: timeoutResult("start", rootResolution.root, true), storage: null };
        }
        // An envelope with no JSON form has no trustworthy identity, so its start is never shared.
        let shared = serializable ? this.inflightStarts.get(key) : undefined;
        if (!shared) {
            shared = this.start(startupEnvelope).then((settled) => {
                this.lookForUpdate(settled.reason);
                return settled;
            });
            void shared.then(
                (settled) => {
                    if (!settled.ok)
                        logFailedStart(
                            settled.reason,
                            rootResolution.ok ? rootResolution.root : undefined,
                        );
                    const store = this.newStore(settled);
                    // Nobody waits for this callback, so what it throws or rejects with is caught here.
                    if (store !== undefined)
                        void (async () => request.onNewStore?.(store))().catch(() =>
                            log.warn("[managed-start] a new store was not told"),
                        );
                },
                () => logFailedStart("internal_error"),
            );
            if (serializable) {
                this.inflightStarts.set(key, shared);
                void shared
                    .catch(() => {})
                    .finally(() => {
                        if (this.inflightStarts.get(key) === shared) {
                            this.inflightStarts.delete(key);
                        }
                    });
            }
        }
        let result: DaemonResultV1;
        if (rootResolution.ok) {
            // The shared start ran on its own full aggregate; this demand waits only for its remaining aggregate time.
            try {
                result = await this.raceWithinPolicy(
                    shared,
                    request.signal,
                    callerDeadlineAt,
                    aggregateDeadlineAt,
                );
            } catch (error) {
                if (error instanceof WaiterDetachedError) {
                    error.start = shared;
                    throw error;
                }
                // The child may still be running for other waiters, so its effects are unknown to this demand.
                return {
                    result: timeoutResult("start", rootResolution.root, false),
                    storage: null,
                    attempt: shared,
                };
            }
        } else {
            result = await this.raceDetached(shared, request.signal, callerDeadlineAt);
        }
        if (!result.ok) {
            return { result, storage: null, attempt: shared };
        }
        if (callerDeadlineAt !== undefined && monotonicNow() >= callerDeadlineAt) {
            throw new WaiterDetachedError("deadline");
        }
        // Same fail-closed rule as an unset storage probe: with no compatibility
        // probe the incarnation is never certified, and the storage probe, which
        // fences on the certified id, has nothing to fence on.
        const compatibilityProbe = this.compatibilityProbe;
        if (compatibilityProbe === undefined) {
            return { result: unprovenCompatibility(result), storage: null, attempt: shared };
        }
        // The shared start consumes part of this demand's aggregate budget. The
        // shared probe keeps the full aggregate so a late joiner is not truncated.
        if (monotonicNow() >= aggregateDeadlineAt) {
            return { result: unprovenCompatibility(result), storage: null, attempt: shared };
        }
        const probe = this.sharedCompatibility(compatibilityProbe, rootKey, aggregateMs);
        let snapshot: CompatibilitySnapshot;
        try {
            snapshot = await this.raceWithinPolicy(
                probe,
                request.signal,
                callerDeadlineAt,
                aggregateDeadlineAt,
            );
        } catch (error) {
            // Detachment is the caller's own deadline or signal and stays a
            // thrown control outcome. Any other probe failure is an unproven
            // compatibility claim, so it becomes a typed closed result rather
            // than an unclassified rejection callers cannot act on.
            if (error instanceof WaiterDetachedError) throw error;
            return { result: unprovenCompatibility(result), storage: null, attempt: probe };
        }
        const applied = this.applyCompatibility(result, snapshot);
        const compatibleResult = applied.result;
        if (!applied.verdict.ok) return { result: compatibleResult, storage: null, attempt: probe };
        const authenticatedDaemonId = Uint8Array.from(snapshot.authenticatedPeer.daemonId);
        if (callerDeadlineAt !== undefined && monotonicNow() >= callerDeadlineAt) {
            throw new WaiterDetachedError("deadline");
        }
        if (request.capability !== "context") {
            return { result: compatibleResult, storage: null, authenticatedDaemonId };
        }
        // `storageDeadlineAt` is fixed before `storageProbe` runs, so synchronous probe work consumes its hard budget and any caller deadline.
        const storageDeadlineAt = monotonicNow() + STORAGE_HARD_BUDGET_MS;
        const storageBudget =
            callerDeadlineAt === undefined
                ? STORAGE_HARD_BUDGET_MS
                : Math.min(STORAGE_HARD_BUDGET_MS, callerDeadlineAt - monotonicNow());
        let storage: StorageReadiness;
        try {
            storage = await this.raceWithinPolicy(
                this.storageProbe(storageBudget, authenticatedDaemonId, request.signal),
                request.signal,
                callerDeadlineAt,
                storageDeadlineAt,
            );
        } catch (error) {
            if (error instanceof WaiterDetachedError) throw error;
            // Compatibility is already proven. A failed storage observation
            // cannot erase that proof; it only means this demand may not publish
            // application traffic.
            return {
                result: compatibleResult,
                storage: "unavailable",
                storageReported: false,
                authenticatedDaemonId,
            };
        }
        return { result: compatibleResult, storage, storageReported: true, authenticatedDaemonId };
    }

    /**
     * Behind a start refused for the build, reads the manifest anew and sets for the whole process whether an update left it
     * behind: another digest than the one that this policy holds says so, that one takes it back, and a manifest that cannot
     * be read leaves it as it was. The work that waiters share does this, so it runs once an attempt and in their time.
     */
    private lookForUpdate(reason: DaemonReason): void {
        const { payloadDir, payloadManifestDigest: held } = this;
        if (!isBuildRefusal(reason) || payloadDir === undefined || held === undefined) return;
        const found = currentManifestDigest(payloadDir);
        if (found !== undefined) setSessionOutdated(found !== held);
    }

    /**
     * One compatibility probe per data root in flight. The snapshot describes the
     * daemon incarnation, not the requesting capability, so concurrent demands
     * share one connection and one `catalog.list`/`host.status` pair instead of
     * each opening its own. The shared probe carries no caller signal; callers
     * bound their own wait with `raceDetached`, so one detaching caller cannot
     * cancel the probe another is still awaiting.
     *
     * Its budget is the policy's own aggregate, never the creating caller's
     * remaining deadline: a nearly expired waiter arriving first would otherwise
     * mint a probe too short for the long-lived waiters that join it, and they
     * would read that truncated failure as an unproven compatibility claim while
     * still holding ample time.
     *
     * The shared promise itself settles by that aggregate even if the probe
     * ignores its budget. Eviction runs on settlement, so an unbounded promise
     * would never leave the map and every later demand for the root would join
     * a probe that can no longer answer.
     *
     * A probe outlived by a native mutation is rejected and never joined: the daemon it authenticated may no longer be the one serving.
     */
    private sharedCompatibility(
        probe: (budgetMs: number, signal?: AbortSignal) => Promise<CompatibilitySnapshot>,
        root: string,
        budgetMs: number,
    ): Promise<CompatibilitySnapshot> {
        const existing = this.inflightCompatibility.get(root);
        if (existing && existing.generation === this.lifecycleGeneration) return existing.snapshot;
        const generation = this.lifecycleGeneration;
        const deadlineAt = monotonicNow() + budgetMs;
        const snapshot = this.raceWithinPolicy(
            probe(budgetMs),
            undefined,
            undefined,
            deadlineAt,
        ).then((observed) => {
            if (this.lifecycleGeneration !== generation) {
                throw new Error("daemon incarnation changed during the compatibility probe");
            }
            const verdict = evaluateCompatibility(observed);
            if (verdict.ok) setSessionOutdated(false);
            else this.lookForUpdate(verdict.reason);
            return observed;
        });
        const entry = { generation, snapshot };
        this.inflightCompatibility.set(root, entry);
        const evict = (): void => {
            if (this.inflightCompatibility.get(root) === entry) {
                this.inflightCompatibility.delete(root);
            }
        };
        void snapshot.then(evict, evict);
        return snapshot;
    }

    /** `platformReaders` is `readonly`, so the gate runs its readers once per policy; every later caller reads the memo. */
    private platformGate(): PlatformGate {
        this.platformGateResult ??= checkPlatform(this.platformReaders);
        return this.platformGateResult;
    }

    private compatibilityAggregateMs(): number {
        if (this.outerAggregateMs !== undefined) return this.outerAggregateMs;
        const platform = this.platformGate();
        return platform.ok ? aggregateForTarget(platform.target) : OUTER_AGGREGATE_MS;
    }

    /** A policy deadline is not caller detachment, so its expiry surfaces as a plain error. */
    private raceWithinPolicy<T>(
        shared: Promise<T>,
        signal: AbortSignal | undefined,
        callerDeadlineAt: number | undefined,
        policyDeadlineAt: number,
    ): Promise<T> {
        const callerBound = callerDeadlineAt !== undefined && callerDeadlineAt <= policyDeadlineAt;
        return this.raceDetached(
            shared,
            signal,
            callerBound ? callerDeadlineAt : policyDeadlineAt,
        ).catch((error: unknown) => {
            if (
                error instanceof WaiterDetachedError &&
                error.cause_kind === "deadline" &&
                !callerBound
            ) {
                throw new Error("policy budget expired before the probe answered");
            }
            throw error;
        });
    }

    /** `deadlineAt` is absolute in the `monotonicNow()` timebase. */
    private raceDetached<T>(
        shared: Promise<T>,
        signal: AbortSignal | undefined,
        deadlineAt: number | undefined,
    ): Promise<T> {
        if (!signal && deadlineAt === undefined) return shared;
        return new Promise<T>((resolve, reject) => {
            let settled = false;
            let timer: ReturnType<typeof setTimeout> | null = null;
            const detach = (kind: "aborted" | "deadline"): void => {
                if (settled) return;
                settled = true;
                if (timer !== null) clearTimeout(timer);
                signal?.removeEventListener("abort", onAbort);
                // A detached waiter does not cancel `shared`; other waiters may still need it.
                reject(new WaiterDetachedError(kind));
            };
            const onAbort = (): void => detach("aborted");
            shared.then(
                (value) => {
                    if (settled) return;
                    // Reject values delivered at or after `deadlineAt` even if their microtask runs before the timer.
                    if (deadlineAt !== undefined && monotonicNow() >= deadlineAt) {
                        detach("deadline");
                        return;
                    }
                    settled = true;
                    if (timer !== null) clearTimeout(timer);
                    signal?.removeEventListener("abort", onAbort);
                    resolve(value);
                },
                (error: unknown) => {
                    if (settled) return;
                    // A late rejection is the deadline's outcome, not the probe's; classifying it as a probe failure would let it stand in for a detachment.
                    if (deadlineAt !== undefined && monotonicNow() >= deadlineAt) {
                        detach("deadline");
                        return;
                    }
                    settled = true;
                    if (timer !== null) clearTimeout(timer);
                    signal?.removeEventListener("abort", onAbort);
                    reject(error);
                },
            );
            if (signal) {
                if (signal.aborted) {
                    detach("aborted");
                    return;
                }
                signal.addEventListener("abort", onAbort, { once: true });
            }
            if (deadlineAt !== undefined) {
                // A timer of 0 fires in a later macrotask, so an already-settled `shared` would resolve this waiter through the microtask queue first and hand it a result it had no time left to wait for; a probe's synchronous prefix ran before this call, so its cost lands here too.
                const delayMs = deadlineAt - monotonicNow();
                if (delayMs <= 0) {
                    detach("deadline");
                    return;
                }
                timer = setTimeout(() => detach("deadline"), timerDelay(delayMs));
            }
        });
    }

    // ------------------------------------------------------------------
    // Shared preflight and native invocation.
    // ------------------------------------------------------------------

    /**
     * Root resolution, filesystem admission, and the platform gate: the
     * pre-native checks every command shares.
     *
     * Observational commands gate on the platform too. A host outside the
     * supported target table has no retained-descriptor exec path, so probing
     * it or answering with the no-probe classifier would report a daemon state
     * for a host the release cannot run on at all.
     */
    private preflight(
        command: LifecycleCommand,
    ): { ok: true; root: string; deadlineMs: number } | { ok: false; result: DaemonResultV1 } {
        // Preflight cost counts against the request-to-transport aggregate.
        const startedAt = monotonicNow();
        const rootResolution = this.resolvedRoot ?? resolveLifecycleDataRoot(this.env);
        if (!rootResolution.ok) {
            return {
                ok: false,
                result: localResult(command, false, "unavailable", rootResolution.reason),
            };
        }
        const root = rootResolution.root;
        const admission = admitLifecycleFilesystem(root, this.admissionIo);
        if (!admission.ok) {
            const state =
                fixedStateForReason(admission.reason) ??
                preNativeState(classifyPreNativeRoots(root));
            const result = localResult(command, false, state, admission.reason);
            if ("refused" in admission && admission.refused)
                this.rootFaults.set(result, admission.refused);
            return { ok: false, result };
        }
        const platform = this.platformGate();
        if (!platform.ok) {
            const state = preNativeState(classifyPreNativeRoots(root));
            return {
                ok: false,
                result: localResult(command, false, state, platform.reason),
            };
        }
        const failure = this.bootstrapFailure;
        if (failure === "wedged") {
            return { ok: false, result: localResult(command, false, "wedged", failure) };
        }
        if (failure === "data_dir_insecure" || failure === "data_dir_too_long") {
            return { ok: false, result: localResult(command, false, "unavailable", failure) };
        }
        // The gate already resolved which qualified target this host is, so the
        // aggregate comes from that rather than from a Linux-shaped default.
        const aggregate = this.outerAggregateMs ?? aggregateForTarget(platform.target);
        const deadlineMs = aggregate - (monotonicNow() - startedAt);
        if (deadlineMs <= 0) {
            // Preflight consumed the whole budget, so the operation is out of
            // time before the child exists. That is this command's timeout, not
            // an internal error: nothing was spawned, so a restart reports no
            // committed effects rather than unknown ones.
            return { ok: false, result: timeoutResult(command, root, true) };
        }
        if (this.bootstrapFailure !== undefined && command !== "status") {
            const state = preNativeState(classifyPreNativeRoots(root));
            return { ok: false, result: localResult(command, false, state, this.bootstrapFailure) };
        }
        return { ok: true, root, deadlineMs };
    }

    private async mutatingCommand(
        command: "start" | "stop" | "restart",
        startupEnvelope?: NativeStartupEnvelope,
    ): Promise<DaemonResultV1> {
        const preflight = this.preflight(command);
        if (!preflight.ok) return preflight.result;
        const admittedAt = monotonicNow();
        if (this.currentTarget() === null) {
            const state = preNativeState(classifyPreNativeRoots(preflight.root));
            const reason = this.bootstrapFailure ?? "native_payload_missing";
            return localResult(command, false, state, reason);
        }
        // Ahead of the launcher, whose daemon makes the file.
        const store = command === "stop" ? undefined : newStoreDirectory(preflight.root);
        // The two looks since the preflight spend from the command's time as well. They hold the thread as its own looks at
        // the same disk do, and nothing ends one that the disk does not answer.
        const deadlineMs = preflight.deadlineMs - (monotonicNow() - admittedAt);
        const { result, daemonMayHaveChanged } = await this.invokeMutation(
            command,
            { root: preflight.root, deadlineMs },
            startupEnvelope,
        );
        if (daemonMayHaveChanged) this.lifecycleGeneration += 1;
        if (store !== undefined && result.reason === "started") this.newStores.set(result, store);
        return result;
    }

    /** `daemonMayHaveChanged` is false only when no child ran or the child answered that it acted on nothing. */
    private async invokeMutation(
        command: "start" | "stop" | "restart",
        preflight: { root: string; deadlineMs: number },
        startupEnvelope: NativeStartupEnvelope | undefined,
    ): Promise<{ result: DaemonResultV1; daemonMayHaveChanged: boolean }> {
        try {
            // The aggregate is one request-to-transport bound for the whole
            // command, not per native invocation. The certified-package lookup
            // and a first launch that answers `native_payload_missing` both spend
            // from it, so each invocation gets the residual. Handing
            // `preflight.deadlineMs` to both would let a fallback retry run a
            // second full aggregate — twice the budget the platform was
            // qualified for.
            const startedAt = monotonicNow();
            const remaining = (): number => preflight.deadlineMs - (monotonicNow() - startedAt);
            const invoke = (payloadDir: string | undefined, deadlineMs: number) => {
                const target = this.currentTarget();
                if (target === null)
                    throw new BootstrapError(
                        "native_payload_invalid",
                        "the disk refused the launcher",
                    );
                return runNativeLifecycle(target, {
                    command: command as NativeLifecycleCommand,
                    deadlineMs,
                    ...(command === "start"
                        ? { killAfterMs: Math.max(LATE_START_MS, deadlineMs) }
                        : {}),
                    dataRoot: preflight.root,
                    env: configLocationEnv(this.env, this.startedEnvironment()),
                    ...(payloadDir !== undefined && command !== "stop" ? { payloadDir } : {}),
                    ...(command !== "stop" && this.payloadManifestDigest !== undefined
                        ? { payloadManifestDigest: this.payloadManifestDigest }
                        : {}),
                    ...(startupEnvelope === undefined || command === "stop"
                        ? {}
                        : { envelope: startupEnvelope }),
                });
            };
            let selectedPayloadDir = this.payloadDir;
            if (
                command === "restart" &&
                selectedPayloadDir === undefined &&
                this.payloadDirFallback !== undefined
            ) {
                selectedPayloadDir = this.payloadDirFallback() ?? undefined;
            }
            const firstBudget = remaining();
            if (firstBudget <= 0) {
                // The lookup consumed the command's budget before any child
                // existed, so nothing was spawned and nothing committed.
                return {
                    result: timeoutResult(command, preflight.root, true),
                    daemonMayHaveChanged: false,
                };
            }
            let native = await invoke(selectedPayloadDir, firstBudget);
            if (
                command === "start" &&
                this.payloadDir === undefined &&
                native.reason === "native_payload_missing" &&
                this.payloadDirFallback !== undefined
            ) {
                const fallback = this.payloadDirFallback();
                if (fallback !== null) {
                    const retryBudget = remaining();
                    // A found payload contradicts the first launch's answer, and with no budget left to retry the command timed out; nothing new committed.
                    if (retryBudget <= 0) {
                        return {
                            result: timeoutResult(command, preflight.root, true),
                            daemonMayHaveChanged: false,
                        };
                    }
                    native = await invoke(fallback, retryBudget);
                }
            }
            return {
                result: this.relabel(native, command, command),
                daemonMayHaveChanged: !daemonAsFound(native),
            };
        } catch (error) {
            return {
                result: this.launchFailure(command, preflight.root, error),
                daemonMayHaveChanged: nativeChildRan(error),
            };
        }
    }

    private async observationalCommand(command: "status" | "doctor"): Promise<DaemonResultV1> {
        const preflight = this.preflight(command);
        if (!preflight.ok) return preflight.result;
        const target = this.currentTarget();
        if (target === null) {
            // No trusted retained current-release bootstrap: only the bounded
            // no-follow classifier may speak, and it authorizes nothing.
            const roots = classifyPreNativeRoots(preflight.root);
            // What the look at the target has just found out, the preflight names from the next call on.
            if (command === "doctor" && this.bootstrapFailure !== undefined) {
                const state = preNativeState(roots);
                return localResult(command, false, state, this.bootstrapFailure);
            }
            const verdict = probeFallbackVerdict(roots);
            return localResult(command, false, verdict.state, verdict.reason);
        }
        try {
            const startedAt = monotonicNow();
            const native = await runNativeLifecycle(target, {
                command: "probe",
                deadlineMs: preflight.deadlineMs,
                dataRoot: preflight.root,
                env: configLocationEnv(this.env, this.startedEnvironment()),
                ...(this.payloadManifestDigest !== undefined
                    ? { payloadManifestDigest: this.payloadManifestDigest }
                    : {}),
            });
            const relabeled = this.relabel(native, "status", command);
            // A daemon of another build can still give its report.
            const isAnother = isBuildRefusal(relabeled.reason);
            if (
                !(relabeled.ok || isAnother) ||
                relabeled.state !== "running" ||
                this.readinessProbe === undefined
            ) {
                return relabeled;
            }
            // The readiness probe shares the command's aggregate with the probe
            // child that just ran, so it gets no more than that child left behind.
            // An exhausted budget means there is nothing left to observe with:
            // granting a 1ms floor would start a probe that can only fail.
            const probedAt = monotonicNow();
            const budget = Math.min(
                startedAt + preflight.deadlineMs - probedAt,
                OBSERVATION_HARD_BUDGET_MS,
            );
            if (budget <= 0) return withoutReport(relabeled);
            // A readiness failure must not erase an observation that already
            // succeeded. Letting it reach the outer `catch` would answer
            // `internal_error` for a daemon this call verifiably observed, so a
            // rejected probe leaves `relabeled` with a warning. `raceDetached` enforces `budget` when the probe ignores its argument.
            let observed: ObservationalHealth;
            try {
                observed = await this.raceDetached(
                    this.readinessProbe(budget),
                    undefined,
                    probedAt + budget,
                );
            } catch {
                return withoutReport(relabeled);
            }
            const { result: compatible } = this.applyCompatibility(relabeled, observed);
            const checksById = new Map(
                compatible.checks.map((check) => [check.id, check] as const),
            );
            const addCheck = (
                id:
                    | "readiness.transport"
                    | "readiness.storage"
                    | "readiness.local_embeddings"
                    | "readiness.kernel",
                record: NonNullable<DaemonReadiness[keyof DaemonReadiness]>,
            ): void => {
                // `healthy` pairs with `ready`, and with the `idle` of the embedding
                // lane alone. A `ready` component with another reason is degraded but
                // still serving, so it warns rather than fails.
                const idle = id === "readiness.local_embeddings" && record.state === "idle";
                const status =
                    record.reason === "healthy" && (record.state === "ready" || idle)
                        ? "pass"
                        : record.state === "ready"
                          ? "warn"
                          : record.state === "unsupported"
                            ? "skip"
                            : "fail";
                checksById.set(id, {
                    id,
                    status,
                    reason: record.reason,
                    remediation: remediationForReason(record.reason),
                });
            };
            if (observed.readiness.transport) {
                addCheck("readiness.transport", observed.readiness.transport);
            }
            if (observed.readiness.storage) {
                addCheck("readiness.storage", observed.readiness.storage);
            }
            if (observed.readiness.local_embeddings) {
                addCheck("readiness.local_embeddings", observed.readiness.local_embeddings);
            }
            if (observed.readiness.kernel) {
                addCheck("readiness.kernel", observed.readiness.kernel);
            }
            const checks = [...checksById.values()].sort((left, right) =>
                left.id.localeCompare(right.id),
            );
            checks.sort((left, right) => left.id.localeCompare(right.id));
            const failed = checks
                .filter((check) => check.status === "fail")
                .reduce<DaemonCheck | undefined>((winner, check) => {
                    if (!winner) return check;
                    const winning = reasonPrecedence(winner.reason) ?? Number.MAX_SAFE_INTEGER;
                    const candidate = reasonPrecedence(check.reason) ?? Number.MAX_SAFE_INTEGER;
                    return candidate < winning ? check : winner;
                }, undefined);
            const reason = compatible.ok ? (failed?.reason ?? "healthy") : compatible.reason;
            const remediation = compatible.ok
                ? (failed?.remediation ?? null)
                : compatible.remediation;
            const ok = compatible.ok && failed === undefined;
            const state = ok ? compatible.state : (fixedStateForReason(reason) ?? compatible.state);
            return {
                ...compatible,
                command,
                ok,
                state,
                reason,
                remediation,
                readiness: observed.readiness,
                ...(observed.aws_credentials === undefined
                    ? {}
                    : { aws_credentials: observed.aws_credentials }),
                ...(observed.summarizer_failures === undefined
                    ? {}
                    : { summarizer_failures: observed.summarizer_failures }),
                ...(observed.open_files === undefined ? {} : { open_files: observed.open_files }),
                ...(observed.memory_capture === undefined
                    ? {}
                    : { memory_capture: observed.memory_capture }),
                checks,
            };
        } catch (error) {
            return this.launchFailure(command, preflight.root, error);
        }
    }

    private applyCompatibility(
        result: DaemonResultV1,
        snapshot: CompatibilitySnapshot,
    ): { result: DaemonResultV1; verdict: CompatibilityVerdict } {
        const verdict = evaluateCompatibility(snapshot);
        const evaluatedThroughIndex = compatibilityStageIndex(
            snapshot.evaluatedThrough ?? "epochs",
        );
        const checksById = new Map(result.checks.map((check) => [check.id, check] as const));
        for (const [index, stage] of COMPATIBILITY_STAGES.entries()) {
            // Only stages the probe actually reached are reported; a check for
            // an unevaluated stage would assert an observation never made.
            if (index > evaluatedThroughIndex) continue;
            const stageVerdict = stage.evaluate(snapshot);
            const reason = stageVerdict.ok ? "healthy" : stageVerdict.reason;
            checksById.set(stage.checkId, {
                id: stage.checkId,
                status: stageVerdict.ok ? "pass" : "fail",
                reason,
                remediation: remediationForReason(reason),
            });
        }
        const moduleVersion = (moduleId: string): string | null =>
            snapshot.catalog.find((entry) => entry.module_id === moduleId)?.module_version ?? null;
        const ok = result.ok && verdict.ok;
        // Only a successful start or restart vouches for the running code; an
        // observation reports the authenticated version without claiming proof.
        const proof =
            ok && (result.command === "start" || result.command === "restart") ? "current" : null;
        return {
            verdict,
            result: {
                ...result,
                ok,
                reason: verdict.ok ? result.reason : verdict.reason,
                remediation: verdict.ok ? result.remediation : remediationForReason(verdict.reason),
                ...(snapshot.network === undefined ? {} : { network: snapshot.network }),
                ...(snapshot.bedrock_endpoint === undefined
                    ? {}
                    : { bedrock_endpoint: snapshot.bedrock_endpoint }),
                checks: [...checksById.values()].sort((left, right) =>
                    left.id.localeCompare(right.id),
                ),
                versions: {
                    ...result.versions,
                    proof,
                    daemon: snapshot.authenticatedPeer.daemonVer,
                    ...("wireDigest" in snapshot ? { wire: snapshot.wireDigest ?? null } : {}),
                    context: moduleVersion("context"),
                    local_embeddings: moduleVersion("local_embeddings"),
                    model_execution: moduleVersion("model_execution"),
                },
            },
        };
    }

    /**
     * Restamp a native result with the caller-facing command, first proving the
     * child answered the command this call is willing to accept.
     *
     * `parseDaemonResult` validates the restart-only `effects` invariant
     * against the child's own `command`, so blindly overwriting that field can
     * publish a `restart` result carrying `effects` under a `stop` or `start`
     * label. A disagreement means the child answered a different command than
     * requested, a real mismatch signal, so it becomes `internal_error`
     * rather than being silently relabeled.
     *
     * `expected` is the command the child must *report*, which is not always the
     * argv it was *sent*. Observational commands send the `probe` argv, but the
     * contract's command union is exactly start/stop/restart/status/doctor, so
     * the binary answers the read-only observation as `status` and a `probe`
     * response would be rejected by every contract-validating consumer.
     */
    private relabel(
        native: DaemonResultV1,
        expected: DaemonCommand,
        command: LifecycleCommand,
    ): DaemonResultV1 {
        if (native.command !== expected) {
            return localResult(command, false, "wedged", "internal_error", false);
        }
        return { ...native, command };
    }

    private launchFailure(command: LifecycleCommand, root: string, error: unknown): DaemonResultV1 {
        const state = preNativeState(classifyPreNativeRoots(root));
        // A launcher that already reduced the failure to a closed lifecycle
        // reason speaks for itself; re-deriving one from the error code would
        // discard the more specific classification it made.
        if (
            error !== null &&
            typeof error === "object" &&
            "reason" in error &&
            [
                "unsupported_platform",
                "unsupported_install_layout",
                "native_payload_missing",
                "native_payload_invalid",
                "insufficient_storage",
                "internal_error",
            ].includes(String((error as { reason?: unknown }).reason))
        ) {
            return localResult(
                command,
                false,
                state,
                (error as { reason: LifecycleFailureReason }).reason,
            );
        }
        if (error instanceof NativeLaunchError) {
            // If the native child ran, its effects are unknown; otherwise it committed nothing.
            const effectsKnown = !nativeChildRan(error);
            // A signal other than the launcher's own ended the start ahead of its answer, so the next demand asks for it again.
            if (command === "start" && error.code === "signal_exit")
                return timeoutResult(command, root, effectsKnown);
            switch (error.code) {
                case "timeout":
                    return timeoutResult(command, root, effectsKnown);
                case "unsupported_platform":
                    return localResult(command, false, state, "unsupported_platform");
                default: {
                    if (!["EACCES", "EPERM"].includes(error.systemCode ?? ""))
                        return localResult(command, false, state, "internal_error", effectsKnown);
                    // Another holder can have taken the copy's right to be run since the look ahead of this launch. Else the
                    // copy lies below the data root, on a file system that lets no program run.
                    const lost = this.currentTarget() === null ? this.bootstrapFailure : undefined;
                    const reason = lost ?? "unsupported_filesystem";
                    return localResult(command, false, state, reason, effectsKnown);
                }
            }
        }
        return localResult(command, false, state, "internal_error");
    }
}
