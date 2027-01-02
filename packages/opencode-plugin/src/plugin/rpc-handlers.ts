import { realpathSync } from "node:fs";
import { resolve } from "node:path";
import { isCompactionEnabled } from "../config/agent-disable";
import { type ConfigAdmission, compactionOffText } from "../config/fold-authority";
import type { LoadedOffSources } from "../config/project-security";
import type { EidnaraConfig } from "../config/schema/eidnara";
import {
    readGitEntry,
    resolveProjectIdentity,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import {
    computeOpenCodeWorkMetricsIncremental,
    emptyWorkMetricsCarry,
    type WorkMetricsCarry,
} from "../features/context/work-metrics";
import type { ContextUsageEntry } from "../hooks/context/event-handler";
import {
    DEFAULT_CACHE_TTL_MS,
    parseCacheTtlMs,
    resolveCacheTtl,
    resolveContextLimit,
    resolveContextWindowGeometry,
    resolveExecuteThresholdDetail,
    shareOfWindow,
} from "../hooks/context/event-resolvers";
import { kernelClientResolver } from "../hooks/context/kernel-transport";
import type { LiveSessionState } from "../hooks/context/live-session-state";
import { markAhead } from "../hooks/context/not-up";
import {
    findLastAssistantModelFromOpenCodeDb,
    findLastAssistantUsageFromOpenCodeDb,
    refreshOpenCodeDbPresence,
    sessionHasCompactionSummaryInOpenCodeDb,
    withReadOnlySessionDb,
} from "../hooks/context/read-session-db";
import {
    answeredSessionRoot,
    askRootAgain,
    FOLDER_ASK_BRIEFLY_MS,
    folderUse,
    resolveSessionDirectory,
    type SessionDirectoryDeps,
} from "../hooks/context/session-directory";
import { calibrateBuckets, resolveModelCalibration } from "../hooks/context/tokenizer-calibration";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { formatSearchAdmission } from "../shared/admission-status";
import { cancelAugmentation } from "../shared/augmentation-wait";
import { BoundedSessionMap } from "../shared/bounded-session-map";
import type { CaptureQueue } from "../shared/capture-queue";
import { newNameLine } from "../shared/changed-name";
import {
    formatCompactionTimingLines,
    summarizeCompactionTiming,
    summarizerRunning,
} from "../shared/compaction-timing";
import { projectConfigDisabled } from "../shared/conflict-detector";
import {
    type FoldAuthorityStatus,
    foldAuthorityStatus,
    formatFoldAuthorityLines,
    type PluginFoldAuthority,
    parseDaemonFoldAuthority,
    reportFoldAuthority,
    withDiskAuthority,
} from "../shared/fold-authority-status";
import { SESSION_OUTDATED, unconfirmedDaemonOf } from "../shared/host-lifecycle/unconfirmed-daemon";
import {
    disabled,
    type KernelClient,
    type KernelMemorySnapshot,
    leavesCanonicalRows,
    readSearchMemorySnapshot,
    stateKey,
} from "../shared/kernel-client";
import { getLoggerDiagnostics, sessionLog } from "../shared/logger";
import {
    captureNoStands,
    captureStatusText,
    currentExtractionNotice,
    isOfLoadedProject,
    memoryOffBeside,
    memoryStatusText,
    projectCaptureOffText,
    sessionMemoryOff,
    statusOfRoot,
    unreadCommandLinesText,
} from "../shared/memory-capture";
import { beginsWithMemories, blockMemoryCount, countMemories } from "../shared/memory-list";
import {
    folderNotice,
    memoryRoots,
    shownRootEnd,
    youngCheckoutNotice,
} from "../shared/memory-project";
import { modelUsageLines } from "../shared/model-usage";
import { getSdkWindowUnderFloor } from "../shared/models-dev-cache";
import { type NamedPerson, sessionNameLines } from "../shared/named-person";
import type { EidnaraRpcServer } from "../shared/rpc-server";
import type { SidebarSnapshot, StatusDetail } from "../shared/rpc-types";
import { awsCredentialsHealth, formatAwsCredentialsHealth } from "../shared/source-health";
import { summarizerNotice } from "../shared/summarizer-failure";
import { switchedOff } from "../shared/switched-off";
import {
    resolveTailHygieneStatus,
    type WireTailHygieneBaseline,
} from "../shared/tail-hygiene-status";
import { withTimeout } from "../shared/with-timeout";
import { applyStickySnapshotCache } from "./sidebar-snapshot-cache";
import type { PluginContext } from "./types";

/** Sessions whose work-metrics carry stays resident. Matches the sticky sidebar cache's session cap, since both hold one entry per polled session. */
const WORK_METRICS_CARRY_MAX_SESSIONS = 100;
// Each poll processes only assistant rows newer than its watermark because the long-lived RPC server retains each session's carry across polls.
// Losing a carry is safe: a restart, an LRU eviction, and `session.deleted` all make the next poll re-read that session's assistant rows from the start.
const workMetricsCarryBySession = new BoundedSessionMap<WorkMetricsCarry>(
    WORK_METRICS_CARRY_MAX_SESSIONS,
);
const RUST_STATUS_CACHE_TTL_MS = 2_000;
/**
 * Where the status and the memories take longer than this, the detail asks for no capture queue, and what it reads of them
 * again behind the queue has what is left of this. The terminal waits five seconds for all of it: OpenCode's record of the
 * session can take two of them, and the queue half of one.
 */
const QUEUE_DEADLINE_MS = 2_000;
/** Live entries per poll cache. Each open sidebar pane polls one `(session, directory)` pair, so the cap covers concurrent panes while bounding growth across sessions and projects. */
const POLL_CACHE_MAX_ENTRIES = 32;

export function clearWorkMetricsCarry(sessionId: string): void {
    workMetricsCarryBySession.delete(sessionId);
}

/** A row at or below the watermark is already folded in, and the incremental read never revisits it. OpenCode message ids are time-ordered, so id order tracks the `(time_created, id)` fold order. */
export function clearWorkMetricsCarryIfFolded(sessionId: string, messageId: string): void {
    const carry = workMetricsCarryBySession.peek(sessionId);
    if (carry && carry.lastId !== "" && messageId <= carry.lastId) {
        workMetricsCarryBySession.delete(sessionId);
    }
}

/**
 * The module transport routes by `(sessionId, projectRoot)`, so every per-poll cache keys by both:
 * one session id polled under two project roots must not share a daemon answer. `owner` numbers the
 * registration that polls: one whose instance has ended reads no daemon, and no other may show that.
 */
function pollCacheKey(sessionId: string, directory: string, owner: number): string {
    return `${sessionId}\u001f${directory}\u001f${owner}`;
}

let registrations = 0;

interface DaemonAnswers {
    moduleStatus?: RustSessionStatus;
    /** The root that the session is held to: that of its block, capture and list. The memory below can be of the root around it. */
    root: string;
    memory: KernelMemorySnapshot;
    queue?: CaptureQueue | undefined;
    /** The person whose name the session's route was opened with, for a user who asks. */
    person: NamedPerson | undefined;
    /** What the session's memory commands go over where this instance runs it, for a user who asks. They read under the root that the session is held to, which is its folder where that is in use, and the agent's memory tools under the root of its checkout. */
    memoryClient: KernelClient | undefined;
}

/**
 * What a poll needs of the instance that runs a session, all of it from one instance. OpenCode runs a session in
 * the instance of the session's own directory, while a terminal polls the instance of the directory in which it
 * was started, and each directory can have other settings and other limits for the same model.
 */
interface SessionOwner {
    liveSessionState: LiveSessionState;
    /** The loaded settings, read by key. */
    config: Record<string, unknown>;
    memoryNotice: string | undefined;
    /** What the status says while capture is off, where the project's file alone turned it off. */
    projectCaptureOff: string | undefined;
    /** That memory is off, by the user's own file and the project's. */
    memoryOff: ReturnType<typeof sessionMemoryOff>;
    /** Whether this instance hands in what is said in a session that it runs, its subagents aside, as the files stand now.
     * `route` is the folder under which the session's text goes to the daemon. */
    offersCapture: (route: string) => boolean;
    ownership: CompactionOwnership;
    foldAuthority?: PluginFoldAuthority;
    /**
     * What the daemon of this instance says of the session; it throws where the daemon does not answer. `looks` is for a user
     * who asks: with it the daemon looks at the user's file, and is asked for its capture queue as well.
     */
    ask: (sessionId: string, directory: string, looks: boolean) => Promise<DaemonAnswers>;
}

/** The instances of this process that answer polls, each by the real path of its directory. */
const ownersByDirectory = new Map<string, SessionOwner>();

/** One spelling for each directory, so that a link and a trailing separator name the instance behind them. */
function realDirectory(directory: string): string {
    try {
        return realpathSync.native(directory);
    } catch {
        return resolve(directory);
    }
}

/** Every `get` and `set` sweeps expired entries, and a full cache evicts its oldest entry before inserting, so a long-lived RPC server polling many sessions never accumulates dead snapshots. */
export class BoundedTtlCache<V> {
    private readonly entries = new Map<string, { value: V; cachedAt: number }>();

    constructor(
        private readonly ttlMs: number,
        private readonly maxEntries: number,
    ) {}

    private sweep(nowMs: number): void {
        for (const [key, entry] of this.entries) {
            if (nowMs - entry.cachedAt >= this.ttlMs) this.entries.delete(key);
        }
    }

    get(key: string, nowMs = Date.now()): V | undefined {
        this.sweep(nowMs);
        return this.entries.get(key)?.value;
    }

    set(key: string, value: V, nowMs = Date.now()): void {
        this.sweep(nowMs);
        this.entries.delete(key);
        if (this.entries.size >= this.maxEntries) {
            let oldestKey: string | undefined;
            let oldestAt = Number.POSITIVE_INFINITY;
            for (const [candidate, entry] of this.entries) {
                if (entry.cachedAt < oldestAt) {
                    oldestAt = entry.cachedAt;
                    oldestKey = candidate;
                }
            }
            if (oldestKey !== undefined) this.entries.delete(oldestKey);
        }
        this.entries.set(key, { value, cachedAt: nowMs });
    }

    deleteWhere(predicate: (key: string) => boolean): void {
        for (const key of this.entries.keys()) {
            if (predicate(key)) this.entries.delete(key);
        }
    }

    get size(): number {
        return this.entries.size;
    }
}

/**
 * A `BoundedTtlCache` whose concurrent misses for one key share one in-flight load. `invalidate`
 * drops cached values and in-flight slots for a key prefix; a load whose slot is gone when it
 * settles rejects, so neither the cache nor the waiting caller sees an answer for an invalidated key.
 */
export class CoalescedTtlCache<V> {
    private readonly values: BoundedTtlCache<V>;
    private readonly inFlight = new Map<string, Promise<V>>();

    constructor(ttlMs: number, maxEntries: number) {
        this.values = new BoundedTtlCache<V>(ttlMs, maxEntries);
    }

    async getOrLoad(key: string, load: () => Promise<V>): Promise<V> {
        const cached = this.values.get(key);
        if (cached !== undefined) return cached;
        const inFlight = this.inFlight.get(key);
        if (inFlight) return inFlight;
        const request: Promise<V> = load().then((value) => {
            if (this.inFlight.get(key) !== request) {
                throw new Error(`load for ${key} discarded: key invalidated`);
            }
            this.values.set(key, value);
            return value;
        });
        this.inFlight.set(key, request);
        const releaseSlot = () => {
            if (this.inFlight.get(key) === request) this.inFlight.delete(key);
        };
        request.then(releaseSlot, releaseSlot);
        return request;
    }

    invalidate(keyPrefix: string): void {
        this.values.deleteWhere((key) => key.startsWith(keyPrefix));
        for (const key of this.inFlight.keys()) {
            if (key.startsWith(keyPrefix)) this.inFlight.delete(key);
        }
    }
}

export interface RustSessionStatus {
    usage?: { current_total_input_tokens?: number; context_limit_tokens?: number };
    tail_hygiene?: WireTailHygieneBaseline | null;
    boundary_present?: boolean;
    coverage_ordinal?: number | null;
    history_segment_count?: number;
    history_segment_tokens?: number;
    pending_drop_count?: number;
    tag_count?: number;
    pending_m1_delta?: boolean;
    pending_m1_age_ms?: number | null;
    wrapup_active?: boolean;
    wrapup_rounds?: number | null;
    pass_trace?: { last_reject_error?: string | null; scheduler_history?: unknown } | null;
    history_summarizer?: Record<string, unknown>;
    aws_credentials?: unknown;
    waiting_messages?: unknown;
    waiting_under_no_name?: unknown;
    capture?: unknown;
    refused_models?: unknown;
    search_admission?: unknown;
    summary?: string;
}
const rustStatusCache = new CoalescedTtlCache<RustSessionStatus>(
    RUST_STATUS_CACHE_TTL_MS,
    POLL_CACHE_MAX_ENTRIES,
);
const memorySnapshotCache = new CoalescedTtlCache<KernelMemorySnapshot>(
    RUST_STATUS_CACHE_TTL_MS,
    POLL_CACHE_MAX_ENTRIES,
);

/**
 * Forgets a session's cached and in-flight daemon status and memory snapshot under every root. After
 * a deletion a late answer cannot resurrect the session; after a turn the next poll reads state the
 * turn's transform and tool calls changed.
 */
export function clearSessionPollCaches(sessionId: string): void {
    const prefix = `${sessionId}\u001f`;
    rustStatusCache.invalidate(prefix);
    memorySnapshotCache.invalidate(prefix);
}

/**
 * When OpenCode's DB is unavailable or unreadable, the sidebar reports zero work metrics.
 */
function resolveSidebarWorkMetrics(sessionId: string): {
    newWorkTokens: number;
    totalInputTokens: number;
} {
    if (!refreshOpenCodeDbPresence()) {
        return { newWorkTokens: 0, totalInputTokens: 0 };
    }
    try {
        const carry = workMetricsCarryBySession.get(sessionId) ?? emptyWorkMetricsCarry();
        const { carry: nextCarry, metrics } = withReadOnlySessionDb((openCodeDb) =>
            computeOpenCodeWorkMetricsIncremental(openCodeDb, sessionId, carry),
        );
        workMetricsCarryBySession.set(sessionId, nextCarry);
        return metrics;
    } catch {
        return { newWorkTokens: 0, totalInputTokens: 0 };
    }
}

/** Resolves to `undefined` only when no module client exists; transport failures and daemon error responses throw, so callers cannot mistake an unreachable daemon for a session with no state. */
async function loadRustSessionStatus(
    client: RustModeModuleClient | undefined,
    sessionId: string,
    directory: string,
    owner: number,
    /** What tells the answer of a look at the user's file from another one; none for a poll, for which the daemon takes no look. */
    look?: string,
): Promise<RustSessionStatus | undefined> {
    if (!client) return undefined;
    const key = pollCacheKey(sessionId, directory, owner);
    return rustStatusCache.getOrLoad(look ? `${key}\u001f${look}` : key, () =>
        fetchRustSessionStatus(client, sessionId, directory, look !== undefined),
    );
}

async function fetchRustSessionStatus(
    client: RustModeModuleClient,
    sessionId: string,
    directory: string,
    looks: boolean,
): Promise<RustSessionStatus> {
    const response = await client.call({
        sessionId,
        projectRoot: directory,
        method: "session.status",
        body: { method: "session.status", session_id: sessionId, ...(looks ? { looks } : {}) },
    });
    const raw =
        response && typeof response === "object" ? (response as Record<string, unknown>) : {};
    const value =
        raw.result && typeof raw.result === "object"
            ? (raw.result as Record<string, unknown>)
            : raw;
    if (value.error || value.ok === false) {
        const detail =
            value.error && typeof value.error === "object"
                ? (value.error as Record<string, unknown>)
                : undefined;
        throw new Error(
            `session.status returned ${String(detail?.code ?? detail?.message ?? value.error ?? "ok=false")}`,
        );
    }
    return value as RustSessionStatus;
}

function resolveConfiguredCacheTtl(
    config: Record<string, unknown> | undefined,
    modelKey: string | undefined,
): string {
    const cacheTtlConfig = config?.cache_ttl;
    return typeof cacheTtlConfig === "string" ||
        (cacheTtlConfig !== null && typeof cacheTtlConfig === "object")
        ? resolveCacheTtl(cacheTtlConfig as EidnaraConfig["cache_ttl"], modelKey)
        : "5m";
}

function resolveToastDurationMs(config: Record<string, unknown>): number {
    const value = config.toast_duration_ms;
    return typeof value === "number" && Number.isFinite(value) ? value : 5000;
}

interface ActiveModel {
    providerID: string;
    modelID: string;
}

function parseModelKey(modelKey: string | undefined): ActiveModel | undefined {
    const slash = modelKey?.indexOf("/") ?? -1;
    if (!modelKey || slash <= 0 || slash === modelKey.length - 1) return undefined;
    return { providerID: modelKey.slice(0, slash), modelID: modelKey.slice(slash + 1) };
}

function modelKeyOf(model: ActiveModel | undefined): string | undefined {
    return model ? `${model.providerID}/${model.modelID}` : undefined;
}

/**
 * The usage of the session's newest answer. Without the state of the instance that runs the session it comes from
 * OpenCode's database at each poll and is kept nowhere, since no event would replace it here.
 */
function liveUsageEntryFor(
    liveSessionState: LiveSessionState | undefined,
    sessionId: string,
): ContextUsageEntry | undefined {
    let entry = liveSessionState?.contextUsageBySession.get(sessionId);
    if (!entry) {
        // A restart or the idle sweep empties the map while the session's last response is still in OpenCode's database. Recovering it here keeps later polls off the database until the next response overwrites it.
        const persisted = findLastAssistantUsageFromOpenCodeDb(sessionId);
        if (persisted) {
            const model = { providerID: persisted.providerID, modelID: persisted.modelID };
            entry = {
                usage: {
                    percentage: shareOfWindow(
                        persisted.inputTokens,
                        model,
                        liveSessionState?.modelLimits,
                    ),
                    inputTokens: persisted.inputTokens,
                },
                updatedAt: Date.now(),
                lastResponseTime: persisted.respondedAt,
                hasUsageTokens: true,
                model,
                messageID: persisted.messageID,
            };
            liveSessionState?.contextUsageBySession.set(sessionId, entry);
        }
    }
    return entry;
}

/** `usage` was measured against `entry.model`'s window, so it pairs only with that model's limit. */
function usageForModel(
    entry: ContextUsageEntry | undefined,
    modelKey: string | undefined,
): ContextUsageEntry | undefined {
    return entry?.model && modelKeyOf(entry.model) === modelKey ? entry : undefined;
}

/**
 * A model named by the request wins over live state. The live lookup still runs so a missing model or
 * agent is recovered from OpenCode's SQLite database and cached for later polls and hooks, where there is a
 * live state to keep it.
 */
function resolveActiveModel(
    sessionId: string,
    liveSessionState: LiveSessionState | undefined,
    requestedModelKey: string | undefined,
): ActiveModel | undefined {
    let model = liveSessionState?.liveModelBySession.get(sessionId);
    const agent = liveSessionState?.agentBySession.get(sessionId);
    if (!model || (liveSessionState && !agent)) {
        const recovered = findLastAssistantModelFromOpenCodeDb(sessionId);
        if (recovered && !model) {
            model = { providerID: recovered.providerID, modelID: recovered.modelID };
            liveSessionState?.liveModelBySession.set(sessionId, model);
        }
        if (recovered?.agent && !agent)
            liveSessionState?.agentBySession.set(sessionId, recovered.agent);
    }
    return parseModelKey(requestedModelKey) ?? model;
}

/**
 * Resolved at boot. `nativeActive` is whether OpenCode's own `compaction.auto` owns the window when
 * Eidnara does not; pruning alone does not fold. `undefined` when the host's setting could not be read.
 */
export interface CompactionOwnership {
    enabled: boolean;
    nativeActive?: boolean;
    foldAuthority?: FoldAuthorityStatus;
}

const EIDNARA_COMPACTION: CompactionOwnership = { enabled: true };

/** OpenCode gives our slot 37 of the 42 columns of its sidebar, and our box pads one on each side. */
const SIDEBAR_ROW_COLUMNS = 35;
const ROOT_COLUMNS = SIDEBAR_ROW_COLUMNS - "Count of  ".length;

function shownMemoryRoots(
    directory: string,
    memory: KernelMemorySnapshot,
): Pick<SidebarSnapshot, "memoryRoot" | "blockRoot"> {
    const { session, checkout } = memoryRoots(directory, memory.projectRoot);
    const end = (root: string) => shownRootEnd(root, ROOT_COLUMNS, Bun.stringWidth);
    const namesBlock = checkout !== undefined && !memory.blockRootUnknown;
    return { memoryRoot: end(checkout ?? session), ...(namesBlock && { blockRoot: end(session) }) };
}

export function buildSidebarSnapshot(
    sessionId: string,
    directory: string,
    liveSessionState?: LiveSessionState,
    memory?: KernelMemorySnapshot,
    // The optional execute-threshold config lets the sidebar display the effective threshold with usagePercentage.
    // If the execute-threshold config is omitted, the snapshot uses the 65% runtime default.
    config?: Record<string, unknown>,
    moduleStatus?: RustSessionStatus,
    ownership: CompactionOwnership = EIDNARA_COMPACTION,
    requestedModelKey?: string,
): SidebarSnapshot {
    try {
        const projectIdentity = resolveProjectIdentity(directory);

        const activeModel = resolveActiveModel(sessionId, liveSessionState, requestedModelKey);
        const activeProviderID = activeModel?.providerID;
        const activeModelID = activeModel?.modelID;
        const modelKey = modelKeyOf(activeModel);

        const moduleUsage = moduleStatus?.usage;
        const moduleInputTokens = moduleUsage?.current_total_input_tokens;
        const moduleContextLimit = moduleUsage?.context_limit_tokens;
        // The live entry is the newest measured sample; the daemon's is the copy a transform forwarded earlier, so it fills in only when no live or persisted sample exists. A compacted session with no later response is zero, not the daemon's pre-compaction copy.
        const usageEntry = liveUsageEntryFor(liveSessionState, sessionId);
        const liveUsage = usageForModel(usageEntry, modelKey)?.usage;
        const compactedWithoutResponse =
            usageEntry === undefined && sessionHasCompactionSummaryInOpenCodeDb(sessionId);
        const liveInputTokens = liveUsage && liveUsage.inputTokens > 0 ? liveUsage.inputTokens : 0;
        const effectiveInputTokens =
            liveInputTokens > 0
                ? liveInputTokens
                : !compactedWithoutResponse &&
                    typeof moduleInputTokens === "number" &&
                    moduleInputTokens > 0
                  ? moduleInputTokens
                  : 0;
        // The sidebar computes work metrics lazily and incrementally to keep computation off the transform hot path.
        const { newWorkTokens, totalInputTokens } = resolveSidebarWorkMetrics(sessionId);

        const history_segmentCount =
            typeof moduleStatus?.history_segment_count === "number"
                ? moduleStatus.history_segment_count
                : 0;
        const history_segmentTokensLocal =
            typeof moduleStatus?.history_segment_tokens === "number"
                ? moduleStatus.history_segment_tokens
                : 0;
        const pendingOpsCount =
            typeof moduleStatus?.pending_drop_count === "number"
                ? moduleStatus.pending_drop_count
                : 0;
        const summarizing = summarizerRunning(moduleStatus);

        const begins = beginsWithMemories(config);
        const memoryCounts = countMemories(memory ?? { rows: [] }, Date.now(), begins);
        const memoryTruncated = memory?.truncated === true;
        const memoryState = memory ? stateKey(memory.state) : null;

        // Without the limits of the session's own directory its window is what the daemon was told, and no default.
        const modelLimits = liveSessionState?.modelLimits;
        const modelContextLimit =
            activeProviderID && activeModelID && modelLimits
                ? resolveContextLimit(activeProviderID, activeModelID, modelLimits)
                : 0;
        const daemonContextLimit =
            typeof moduleContextLimit === "number" && moduleContextLimit > 0
                ? moduleContextLimit
                : 0;
        // Each sample divides by the limit it was measured against: the live entry by the model's window, the daemon's copy by the limit sent with it; either falls back to the other when its own is unknown.
        const contextLimit =
            liveInputTokens > 0
                ? modelContextLimit > 0
                    ? modelContextLimit
                    : daemonContextLimit
                : daemonContextLimit > 0
                  ? daemonContextLimit
                  : modelContextLimit;
        // Usage divides by the same limit the snapshot reports, so a daemon that sent tokens without a limit still yields a percentage once the model supplies one.
        const effectiveUsagePercentage =
            contextLimit > 0 ? (effectiveInputTokens / contextLimit) * 100 : 0;

        // The sidebar uses the configured default threshold when no live model is known.
        let executeThreshold = 65;
        let executeThresholdClamped = false;
        if (config) {
            const pctCfg = config.execute_threshold_percentage as
                | number
                | { default: number; [k: string]: number }
                | undefined;
            const tokensCfg = config.execute_threshold_tokens as
                | { default?: number; [k: string]: number | undefined }
                | undefined;
            const thresholdDetail = resolveExecuteThresholdDetail(pctCfg ?? 65, modelKey, 65, {
                tokensConfig: tokensCfg,
                contextLimit: contextLimit || undefined,
                sessionId,
            });
            executeThreshold = thresholdDetail.percentage;
            executeThresholdClamped = thresholdDetail.clamped === true;
        }

        const cacheTtl = resolveConfiguredCacheTtl(config, modelKey);

        // Native compaction uses the model's unreserved context window. The daemon reports the reserved limit, so native usage remains unset without a resolved model.
        const nativeContextLimit =
            activeProviderID && activeModelID && modelLimits
                ? resolveContextLimit(activeProviderID, activeModelID, modelLimits, {
                      reservation: "none",
                  })
                : 0;
        const nativeContextUsagePercentage =
            nativeContextLimit > 0 ? (effectiveInputTokens / nativeContextLimit) * 100 : undefined;

        const calibration = resolveModelCalibration(activeProviderID, activeModelID);
        const tailHygiene = resolveTailHygieneStatus(moduleStatus?.tail_hygiene);
        const notice = summarizerNotice(
            moduleStatus?.history_summarizer,
            "OpenCode",
            undefined,
            liveSessionState?.unservedAddresses?.(),
            liveSessionState?.isNamedDaemon,
        );
        const lastRejectError = moduleStatus?.pass_trace?.last_reject_error;
        const lastTransformError =
            typeof lastRejectError === "string" && lastRejectError !== "" ? lastRejectError : null;

        // Display-layer attribution.
        //
        // tokenizer-calibration.ts captures empirically measured per-model tokenizer drift.
        // HistorySegments carry the daemon's measured count; every other local bucket is zero, so the
        // conversation bucket absorbs the remainder and the buckets sum to exactly inputTokens.
        const calibrated = calibrateBuckets({
            inputTokens: effectiveInputTokens,
            systemLocal: 0,
            toolDefsLocal: 0,
            history_segmentsLocal: history_segmentTokensLocal,
            factsLocal: 0,
            memoriesLocal: 0,
            docsLocal: 0,
            profileLocal: 0,
            conversationLocal: 0,
            toolCallsLocal: 0,
            calibration,
        });

        const fresh: SidebarSnapshot = {
            sessionId,
            usagePercentage: effectiveUsagePercentage,
            inputTokens: effectiveInputTokens,
            contextLimit,
            native_context_usage_percentage: nativeContextUsagePercentage,
            compaction_enabled: ownership.enabled,
            ...(ownership.enabled || ownership.nativeActive === undefined
                ? {}
                : { native_compaction_active: ownership.nativeActive }),
            ...(ownership.foldAuthority === undefined
                ? {}
                : { fold_authority: ownership.foldAuthority }),
            systemPromptTokens: calibrated.systemTokens,
            history_segmentCount,
            ...memoryCounts,
            ...(memoryTruncated ? { memoryTruncated } : {}),
            memoryState,
            ...(memory && memory.state.kind !== "disabled"
                ? shownMemoryRoots(directory, memory)
                : {}),
            pendingOpsCount,
            history_summarizerRunning: summarizing,
            ...(notice === undefined ? {} : { summarizerNotice: notice }),
            history_segmentInProgress: summarizing,
            cacheTtl,
            lastTransformError,
            projectIdentity,
            history_segmentTokens: calibrated.history_segmentTokens,
            factTokens: calibrated.factTokens,
            memoryTokens: calibrated.memoryTokens,
            docsTokens: calibrated.docsTokens,
            profileTokens: calibrated.profileTokens,
            conversationTokens: calibrated.conversationTokens,
            toolCallTokens: calibrated.toolCallTokens,
            toolDefinitionTokens: calibrated.toolDefinitionTokens,
            ...(tailHygiene === undefined ? {} : { tailHygiene }),
            executeThreshold,
            executeThresholdClamped,
            boundaryPresent: moduleStatus?.boundary_present,
            coverageOrdinal: moduleStatus?.coverage_ordinal,
            newWorkTokens,
            totalInputTokens,
        };
        // The breakdown retains its last nonzero value when inputTokens is 0 to prevent bar flicker.
        return applyStickySnapshotCache({ sessionId, directory, modelKey }, fresh);
    } catch (err) {
        sessionLog(sessionId, "[rpc] sidebar-snapshot error:", err);
        throw err;
    }
}

/** Snapshot-build failures return a transport-failure envelope.
 * zero snapshot remains a successful value so deleted sessions stay deleted. */
export function buildSidebarSnapshotRpcResponse(
    sessionId: string,
    directory: string,
    liveSessionState?: LiveSessionState,
    memory?: KernelMemorySnapshot,
    config?: Record<string, unknown>,
    moduleStatus?: RustSessionStatus,
    ownership: CompactionOwnership = EIDNARA_COMPACTION,
): Record<string, unknown> {
    try {
        // SAFETY: RPC results serialize to JSON; the handler map's value type is the JSON-object envelope.
        return buildSidebarSnapshot(
            sessionId,
            directory,
            liveSessionState,
            memory,
            config,
            moduleStatus,
            ownership,
        ) as unknown as Record<string, unknown>;
    } catch {
        return { error: "sidebar snapshot unavailable" };
    }
}

export function buildStatusDetail(
    sessionId: string,
    directory: string,
    modelKey?: string,
    config?: Record<string, unknown>,
    liveSessionState?: LiveSessionState,
    memory?: KernelMemorySnapshot,
    moduleStatus?: RustSessionStatus,
    ownership: CompactionOwnership = EIDNARA_COMPACTION,
): StatusDetail {
    const base = buildSidebarSnapshot(
        sessionId,
        directory,
        liveSessionState,
        memory,
        config,
        moduleStatus,
        ownership,
        modelKey,
    );
    const activeModel = resolveActiveModel(sessionId, liveSessionState, modelKey);
    const effectiveModelKey = modelKeyOf(activeModel);
    // The daemon counts every minted tag and publishes no per-tag state, so only the total is known here.
    const totalTags = typeof moduleStatus?.tag_count === "number" ? moduleStatus.tag_count : 0;
    const lastResponseTime =
        usageForModel(liveUsageEntryFor(liveSessionState, sessionId), effectiveModelKey)
            ?.lastResponseTime ?? 0;
    const detail: StatusDetail = {
        ...base,
        totalTags,
        lastResponseTime,
        isSubagent: liveSessionState?.subagentSessions.has(sessionId) ?? false,
        contextLimit: 0,
        cacheTtlMs: 0,
        cacheRemainingMs: 0,
        cacheExpired: false,
        cacheNeverExpires: false,
        executeThreshold: 65,
        executeThresholdMode: "percentage",
        protectedTagCount: 20,
        historyBudgetPercentage: 0.15,
        historyBlockTokens: 0,
        compressionBudget: null,
        compressionUsage: null,
        toastDurationMs: 5000,
        loggerDiagnostics: getLoggerDiagnostics(),
        awsCredentials: formatAwsCredentialsHealth(
            awsCredentialsHealth(moduleStatus?.aws_credentials),
        ),
    };
    const compactionTiming = formatCompactionTimingLines(
        summarizeCompactionTiming(sessionId, directory, moduleStatus),
    );
    if (compactionTiming.length > 0) detail.compactionTiming = compactionTiming;
    const isRootKnown = memory !== undefined && !memory.blockRootUnknown;
    const modelUsage = modelUsageLines(moduleStatus, isRootKnown);
    if (modelUsage.length > 0) detail.modelUsage = modelUsage;
    if (ownership.foldAuthority) {
        detail.foldAuthorityLines = formatFoldAuthorityLines(ownership.foldAuthority);
    }
    const searchAdmission = formatSearchAdmission(moduleStatus?.search_admission);
    if (searchAdmission !== null) detail.searchAdmission = searchAdmission;
    // The notice points at the list, which goes by the session's directory. With two roots the rows read are of the other one,
    // and where OpenCode has not named the directory the root of the list is not known.
    const oneRoot = memory?.blockRootUnknown || base.blockRoot ? undefined : memory?.projectRoot;
    const blockMemories = blockMemoryCount(memory?.rows ?? []);
    if (oneRoot !== undefined && blockMemories > 0) {
        const createdAtMs = readGitEntry(oneRoot)?.createdAtMs;
        detail.checkoutNotice = youngCheckoutNotice(createdAtMs, Date.now(), blockMemories);
    }

    try {
        if (activeModel && liveSessionState) {
            detail.windowGeometry = resolveContextWindowGeometry(
                activeModel.providerID,
                activeModel.modelID,
                liveSessionState.modelLimits,
            );
            detail.windowUnderFloor = getSdkWindowUnderFloor(
                liveSessionState.modelLimits,
                activeModel,
            );
        }

        const contextLimitForTokens =
            base.contextLimit > 0
                ? base.contextLimit
                : base.usagePercentage > 0
                  ? Math.round(base.inputTokens / (base.usagePercentage / 100))
                  : 0;

        if (config) {
            const pctCfg = config.execute_threshold_percentage as
                | number
                | { default: number; [k: string]: number }
                | undefined;
            const tokensCfg = config.execute_threshold_tokens as
                | { default?: number; [k: string]: number | undefined }
                | undefined;
            // The RPC uses resolveExecuteThresholdDetail to return the threshold mode and absolute-token threshold.
            const thresholdDetail = resolveExecuteThresholdDetail(
                pctCfg ?? 65,
                effectiveModelKey,
                65,
                {
                    tokensConfig: tokensCfg,
                    contextLimit: contextLimitForTokens || undefined,
                    sessionId,
                },
            );
            detail.executeThreshold = thresholdDetail.percentage;
            detail.executeThresholdMode = thresholdDetail.mode;
            detail.executeThresholdClamped = thresholdDetail.clamped;
            if (thresholdDetail.absoluteTokens !== undefined) {
                detail.executeThresholdTokens = thresholdDetail.absoluteTokens;
            }

            detail.cacheTtl = resolveConfiguredCacheTtl(config, effectiveModelKey);

            if (typeof config.protected_tags === "number") {
                detail.protectedTagCount = config.protected_tags;
            }
            if (typeof config.history_budget_percentage === "number") {
                detail.historyBudgetPercentage = config.history_budget_percentage;
            }
            detail.toastDurationMs = resolveToastDurationMs(config);
        }

        // `cacheRemainingMs` is set only after a response has been seen.
        const cacheTtlMs = parseCacheTtlMs(detail.cacheTtl) ?? DEFAULT_CACHE_TTL_MS;
        if (cacheTtlMs === Number.POSITIVE_INFINITY) {
            detail.cacheTtlMs = -1;
            detail.cacheRemainingMs = -1;
            detail.cacheNeverExpires = true;
        } else {
            detail.cacheTtlMs = cacheTtlMs;
            if (lastResponseTime > 0) {
                detail.cacheRemainingMs = Math.max(0, lastResponseTime + cacheTtlMs - Date.now());
                detail.cacheExpired = detail.cacheRemainingMs === 0;
            }
        }

        // Derived values
        if (base.contextLimit > 0) {
            detail.contextLimit = base.contextLimit;
        } else if (base.usagePercentage > 0) {
            detail.contextLimit = Math.round(base.inputTokens / (base.usagePercentage / 100));
        }

        // History compression
        try {
            const histTokens = base.history_segmentTokens + base.factTokens;
            detail.historyBlockTokens = histTokens;

            if (detail.contextLimit > 0) {
                // Mirrors `resolveHistoryBudgetTokens`: the runtime budget applies the effective threshold with no extra cap.
                const budget = Math.floor(
                    detail.contextLimit *
                        (detail.executeThreshold / 100) *
                        detail.historyBudgetPercentage,
                );
                detail.compressionBudget = budget;
                detail.compressionUsage = `${((histTokens / budget) * 100).toFixed(0)}%`;
            }
        } catch {
            // A malformed status block leaves the compression fields unset; the surface still renders.
        }
    } catch (err) {
        sessionLog(sessionId, "[rpc] status-detail error:", err);
    }

    return detail;
}

export function registerRpcHandlers(
    rpcServer: EidnaraRpcServer,
    args: {
        directory: string;
        config: EidnaraConfig & LoadedOffSources;
        /** The loader's word on the files that `config` came from. */
        admission: ConfigAdmission;
        client: PluginContext["client"] | null;
        liveSessionState: LiveSessionState;
        rustModeModuleClient?: RustModeModuleClient;
        /** Aborted when the instance ends; a sidebar read begins no daemon call behind that. */
        lifetime?: AbortSignal;
        /** OpenCode's resolved compaction settings from boot conflict detection. */
        nativeCompaction?: { auto: boolean; prune: boolean };
        foldAuthority?: PluginFoldAuthority;
    },
): void {
    const { directory, config, liveSessionState, rustModeModuleClient } = args;
    registrations += 1;
    const registration = registrations;
    /**
     * Reads the daemon with this instance's clients. `memoryOff` is the switch of the session's own directory. With `looks`
     * the daemon looks at the user's settings file for its answer, as for a user who asks, and its capture queue is asked for
     * behind that answer. The queue stays out where nobody tells it in time.
     */
    const askWith =
        (kernelClient: ReturnType<typeof kernelClientResolver>, memoryOff: boolean) =>
        async (sessionId: string, dir: string, looks: boolean): Promise<DaemonAnswers> => {
            // The status surface reports what an explicit search would see, lag included,
            // so the sidebar shows `stale` when the projector is behind.
            // Another instance can ask ahead of the session's own hooks, and which root it has takes a question.
            await resolveSessionDirectory(sessionDirectoryDeps, sessionId, dir);
            const root = answeredSessionRoot(sessionDirectoryDeps, sessionId, dir);
            const projectRoot = resolveProjectRootDirectory(root);
            const readMemory = async (): Promise<KernelMemorySnapshot> => {
                if (memoryOff) return { state: disabled(), rows: [], knownAsOf: null };
                return memorySnapshotCache.getOrLoad(
                    pollCacheKey(sessionId, projectRoot, registration),
                    async () =>
                        readSearchMemorySnapshot(
                            kernelClient({
                                sessionId,
                                projectRoot,
                            }),
                        ),
                );
            };
            // The daemon's look goes by the user's file, so an answer of before an edit is none for a user who asks behind it.
            // Both reads of one question go by one mark. A load that is discarded logs it, so no path stands in it.
            const client = looks ? rustModeModuleClient : undefined;
            const look = client && `looks ${markAhead(client, sessionId)?.split(" ").slice(-4)}`;
            const readStatus = () =>
                loadRustSessionStatus(rustModeModuleClient, sessionId, root, registration, look);
            const load = () => Promise.all([readStatus(), readMemory()]);
            const latest = performance.now() + QUEUE_DEADLINE_MS;
            const first = await load();
            const asks = looks && performance.now() < latest;
            const queue = asks ? await rustModeModuleClient?.captureQueue?.() : undefined;
            // An event of the session empties the caches, and each of them holds an answer for 2,000 ms from when it came. So
            // behind a long question for the queue the second read can go to the daemon with no event of the session. It has
            // what is left of the first read's two seconds. The first answer stands for each part that this read does not
            // bring whole: for both where it is late or rejects, and for the memories where their read, which rejects
            // nothing, answers with a state and no rows.
            const again = () => withTimeout(load(), latest - performance.now(), "a late status");
            const [moduleStatus, second] = asks ? await again().catch(() => first) : first;
            const isWhole = second.state.kind === "available" || leavesCanonicalRows(second.state);
            const memory = isWhole ? second : first[1];
            // The sidebar shows no name.
            const person = looks ? rustModeModuleClient?.personOf?.(sessionId, root) : undefined;
            const memoryClient = looks ? kernelClient({ sessionId, projectRoot: root }) : undefined;
            return {
                moduleStatus,
                root,
                memory: { ...memory, projectRoot },
                person,
                memoryClient,
                queue,
            };
        };
    // RPC results serialize to JSON, so handler-map values use the JSON-object envelope.
    // SAFETY: the loaded config is a plain data object; the RPC layer reads it by key for the sidebar.
    const rawConfig = config as unknown as Record<string, unknown>;
    const own: SessionOwner = {
        liveSessionState,
        config: rawConfig,
        get memoryNotice() {
            const waits = currentExtractionNotice(config, args.admission, directory);
            return waits ?? liveSessionState.unlistedReader;
        },
        projectCaptureOff: projectCaptureOffText(config),
        memoryOff: sessionMemoryOff(config, true),
        // A session has this owner only where OpenCode named this very directory for it. Its text can still go under another
        // folder's route, where the read of the session had failed.
        offersCapture: (route) =>
            !projectConfigDisabled() && !captureNoStands(config, directory, directory, route),
        ownership: {
            enabled: isCompactionEnabled(config),
            nativeActive: args.nativeCompaction?.auto,
        },
        foldAuthority: args.foldAuthority,
        ask: askWith(kernelClientResolver(config, args.lifetime), config.memory?.enabled === false),
    };
    // For a session of no instance here: the daemon that this instance speaks with, and not its memory switch.
    const askWithoutOwner = askWith(
        kernelClientResolver({ host: config.host }, args.lifetime),
        false,
    );
    // Of a session that no instance here runs the user's own file is all that this one has read, unless it is of this project.
    const offByUser = { memoryOff: sessionMemoryOff(config, false), projectCaptureOff: undefined };
    const home = realDirectory(directory);
    ownersByDirectory.set(home, own);
    args.lifetime?.addEventListener("abort", () => {
        // An instance that has replaced this one in the same directory stays.
        if (ownersByDirectory.get(home) === own) ownersByDirectory.delete(home);
    });
    // The same maps the hooks share, so a metadata read here pins the route root and records child classification for them too.
    const sessionDirectoryDeps: Omit<SessionDirectoryDeps, "directory"> = {
        client: args.client ?? undefined,
        sessionDirectoryBySession: liveSessionState.sessionDirectoryBySession,
        projectRootBySession: liveSessionState.projectRootBySession,
        withHome: config.allow_home_project,
        isFolderUsed: rustModeModuleClient && folderUse(rustModeModuleClient),
        // A poll waits a second for the question, in each of its resolutions.
        waitsFor: FOLDER_ASK_BRIEFLY_MS,
        namedDirectoryBySession: liveSessionState.namedDirectoryBySession,
        sessionMetadataReadStateBySession: liveSessionState.sessionMetadataReadStateBySession,
        subagentSessions: liveSessionState.subagentSessions,
        internalChildSessions: liveSessionState.internalChildSessions,
        sessionOrigins: liveSessionState.sessionOrigins,
        deletedSessions: liveSessionState.deletedSessions,
    };
    /**
     * Who runs the session, and its directory, from which the root follows that its hooks write to the daemon under, which
     * keys its state by session and root. Only a directory that OpenCode named picks an owner. Without one the poll shows
     * what the daemon and OpenCode's database know, and none of this terminal's own settings but the no of the files that
     * count for it. Whether a summary can come goes by the daemon that this instance speaks with, which answers for the
     * session.
     */
    const locate = async (
        sessionId: string,
        requested: unknown,
    ): Promise<{ dir: string; owner: SessionOwner | undefined; named?: string }> => {
        askRootAgain(sessionDirectoryDeps, sessionId, FOLDER_ASK_BRIEFLY_MS);
        const pinned = await resolveSessionDirectory(
            {
                ...sessionDirectoryDeps,
                // The TUI sends "" when it has no directory; an empty fallback would pin an empty root for the session.
                directory:
                    typeof requested === "string" && requested.length > 0 ? requested : directory,
            },
            sessionId,
        );
        // The read can have failed here, while the instance that runs the session knows its own directory.
        const named = [own, ...ownersByDirectory.values()]
            .map((known) => known.liveSessionState.namedDirectoryBySession.get(sessionId))
            .find((known) => known !== undefined);
        if (named === undefined) return { dir: pinned, owner: undefined };
        const at = realDirectory(named);
        const owner = at === home ? own : ownersByDirectory.get(at);
        if (!owner) return { dir: pinned, owner, named };
        // The question that failed in the session's own instance is asked again there too, as this one's was above.
        if (owner !== own) askRootAgain(owner.liveSessionState, sessionId, FOLDER_ASK_BRIEFLY_MS);
        return {
            dir: owner.liveSessionState.sessionDirectoryBySession.get(sessionId) ?? named,
            owner,
            named,
        };
    };

    // An unreachable daemon fails the poll rather than yielding zero counts, because `applyStickySnapshotCache` treats zero counts as lost state and blanks the sidebar.
    // `publish` lets a poll raise or clear the warning row of the session. A status that the user asks for writes none, and
    // it alone asks for the capture queue.
    const loadPollInputs = async (
        sessionId: string,
        dir: string,
        owner: SessionOwner | undefined,
        publish: boolean,
    ): Promise<(DaemonAnswers & { ownership: CompactionOwnership }) | string> => {
        try {
            const answers = await (owner?.ask ?? askWithoutOwner)(sessionId, dir, !publish);
            const summary = answers.moduleStatus?.summary;
            if (!owner) {
                const enabled = parseDaemonFoldAuthority(summary).applied !== "native";
                const blockRootUnknown =
                    liveSessionState.namedDirectoryBySession.get(sessionId) !== dir;
                const memory = { ...answers.memory, blockRootUnknown };
                return { ...answers, memory, ownership: { enabled } };
            }
            if (!owner.foldAuthority) return { ...answers, ownership: owner.ownership };
            const foldAuthority = publish
                ? reportFoldAuthority(owner.foldAuthority, summary, sessionId)
                : foldAuthorityStatus(owner.foldAuthority, summary);
            return { ...answers, ownership: { ...owner.ownership, foldAuthority } };
        } catch (error) {
            sessionLog(sessionId, "[rpc] session.status unavailable:", error);
            return unconfirmedDaemonOf(error) ?? "";
        }
    };

    rpcServer.handle("sidebar-snapshot", async (params) => {
        const sessionId = String(params.sessionId ?? "");
        if (!sessionId) return { error: "unavailable" };
        const { dir, owner } = await locate(sessionId, params.directory);
        const inputs = await loadPollInputs(sessionId, dir, owner, true);
        if (inputs === SESSION_OUTDATED) return { error: inputs };
        if (typeof inputs === "string") return { error: "sidebar snapshot unavailable" };
        return buildSidebarSnapshotRpcResponse(
            sessionId,
            inputs.root,
            owner?.liveSessionState,
            inputs.memory,
            owner?.config,
            inputs.moduleStatus,
            inputs.ownership,
        );
    });

    rpcServer.handle("status-detail", async (params) => {
        const sessionId = String(params.sessionId ?? "");
        const modelKey = params.modelKey ? String(params.modelKey) : undefined;
        if (!sessionId) return { error: "unavailable" };
        const { dir, owner, named: namedDir } = await locate(sessionId, params.directory);
        const inputs = await loadPollInputs(sessionId, dir, owner, false);
        const standing = owner?.liveSessionState.standingNotices.get(sessionId);
        const unreadLines = unreadCommandLinesText(
            owner?.liveSessionState.unreadCommandLines.get(sessionId)?.size,
        );
        const cause = owner?.foldAuthority && compactionOffText(owner.foldAuthority.startup);
        const compactionOff = cause && `Compaction is disabled: ${cause}`;
        const named = liveSessionState.namedDirectoryBySession.get(sessionId);
        const files = owner ?? (isOfLoadedProject(named, directory) ? own : offByUser);
        // Where no instance here runs the session, the daemon's "on" or "refused" goes before what this one read as it
        // started: the daemon says "refused" only of a session whose memory and capture were on at the bind.
        const answered = typeof inputs !== "string" && inputs.moduleStatus?.capture;
        const isOn = answered === "on" || answered === "refused";
        const { unread, written } = owner || !isOn ? files.memoryOff : {};
        const summary = typeof inputs === "string" ? undefined : inputs.moduleStatus?.summary;
        const loaded: LoadedOffSources =
            "config" in files ? files.config : { startMark: config.startMark };
        const off = switchedOff(loaded, summary);
        if (typeof inputs === "string") {
            const stillHolds = [off.text, unread ?? written, standing, unreadLines, compactionOff]
                .filter(Boolean)
                .join("\n\n");
            const error = inputs || "status detail unavailable";
            return stillHolds ? { error, stillHolds } : { error };
        }
        const { foldAuthority } = inputs.ownership;
        const ownership =
            foldAuthority && owner?.foldAuthority
                ? {
                      ...owner.ownership,
                      foldAuthority: withDiskAuthority(foldAuthority, owner.foldAuthority),
                  }
                : inputs.ownership;
        const detail = buildStatusDetail(
            sessionId,
            inputs.root,
            modelKey,
            owner?.config,
            owner?.liveSessionState,
            inputs.memory,
            inputs.moduleStatus,
            ownership,
        );
        // The read that named the directory also recorded, for this instance, whether the session is a child.
        detail.isSubagent ||= liveSessionState.subagentSessions.has(sessionId);
        if (compactionOff && foldAuthority?.edits_alone === undefined)
            detail.foldAuthorityLines?.push(`- ${compactionOff}`);
        const folder = inputs.memory.blockRootUnknown ? undefined : folderNotice(dir, inputs.root);
        if (folder) detail.checkoutNotice = [folder, detail.checkoutNotice ?? []].flat().join("\n");
        // What is said in a subagent's session is never taken, whatever a file says. Nor is what is said in a session
        // that its own instance has seen deleted, while that instance still remembers the deletion.
        const offersNothing =
            detail.isSubagent || owner?.liveSessionState.deletedSessions.has(sessionId);
        const projectOff = offersNothing || !off.tellsLater ? undefined : files.projectCaptureOff;
        const { foldsNothing } = (owner ?? own).liveSessionState;
        const isUntold = detail.isSubagent || !off.tellsSummaries;
        const noFold = isUntold || Boolean(compactionOff) || foldsNothing?.();
        const offers = offersNothing ? undefined : owner?.offersCapture(dir);
        const memory = [
            off.text || undefined,
            unread ?? memoryOffBeside(inputs.moduleStatus, written, projectOff),
            standing,
            unreadLines,
            memoryStatusText(
                statusOfRoot(inputs.moduleStatus, namedDir === dir),
                owner?.memoryNotice,
                projectOff,
                offers,
                noFold,
                inputs.queue,
            ),
        ].filter((text) => text !== undefined);
        if (memory.length > 0) detail.memoryNotice = memory.join(" ");
        const changed = newNameLine(inputs.person);
        const isUnnamed = !inputs.person && !changed;
        const capture = captureStatusText(inputs.moduleStatus, offers === true, isUnnamed);
        if (capture !== undefined) detail.captureStatus = capture;
        // The memory commands refuse a session whose directory is a fallback in the owner's own instance, which can have looked
        // for none yet. Without an owner nobody here knows whether they refuse it.
        const live = owner?.liveSessionState;
        const isPinned = live?.sessionDirectoryBySession.has(sessionId);
        const isFallback = isPinned && live?.namedDirectoryBySession.get(sessionId) !== dir;
        const memoryClient = owner && !isFallback ? inputs.memoryClient : undefined;
        detail.personLine = sessionNameLines(inputs.person, memoryClient) + changed;
        // SAFETY: same JSON-serializable status-detail record as the snapshot above.
        return detail as unknown as Record<string, unknown>;
    });

    rpcServer.handle("cancel-augmentation", async ({ id }) => ({ ended: cancelAugmentation(id) }));

    rpcServer.handle("toast-duration", async () => ({
        toastDurationMs: resolveToastDurationMs(rawConfig),
    }));
}
