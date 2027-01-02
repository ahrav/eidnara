/**
 * Shared types for RPC between server and TUI plugins.
 * Both sides import these — no SQLite dependency.
 */

import type { FoldAuthorityStatus } from "./fold-authority-status";
import { leavesCanonicalRows } from "./kernel-client/state";
import type { LoggerDiagnostics } from "./logger";
import type { SummarizerNotice } from "./summarizer-failure";

export interface TailHygieneStatus {
    /** Tokens in active, non-protected tail content that the agent can reclaim. */
    u: number;
    /** Tokens in rendered-tail content eligible for hygiene accounting in the same scan. */
    t: number;
    /** Reclaimable-to-eligible token ratio, clamped to 0–1 and shared by both nudge mechanisms. */
    severity: number;
    /** False until a fresh scan runs after existing tail content changes, preventing stale measurements. */
    evaluable: boolean;
    generationInvalidated: boolean;
    baselineGeneration: number;
    computedAt: number;
}

export interface SidebarSnapshot {
    sessionId: string;
    usagePercentage: number;
    inputTokens: number;
    contextLimit: number;
    /**
     * native_context_usage_percentage measures raw wire-input pressure against the resolved model window, independent of Eidnara's execute threshold.
     */
    native_context_usage_percentage?: number;
    /**
     * compaction_enabled is resolved at startup and sent in the status-detail wire payload.
     * The status-detail payload uses snake_case field names.
     */
    compaction_enabled?: boolean;
    /**
     * native_compaction_active is set when compaction_enabled is false: whether OpenCode's own
     * compaction.auto owns the window. Absent when the host's setting is unknown.
     */
    native_compaction_active?: boolean;
    fold_authority?: FoldAuthorityStatus;
    systemPromptTokens: number;
    history_segmentCount: number;
    /** Rows the kernel serves this project on the `explicit_search` surface. */
    memoryCount: number;
    /** True when the read behind `memoryCount` was truncated by the daemon's per-read bounds, making the count a lower bound. */
    memoryTruncated?: boolean;
    /** How many of `memoryCount` cannot enter a block and are not known to be marked stale: the agent finds them by a search. The room of a block can leave out more. */
    memoryBySearchAlone?: number;
    /** How many of `memoryCount` the user marked stale, `atLeast` where the daemon was not asked about every row that can be. `null` where it did not say; absent where no row can be. */
    memoryMarkedStale?: { count: number; atLeast: boolean } | null;
    /** The kernel's state key for that read, such as `available` or `unavailable:daemon_absent`. */
    memoryState: string | null;
    /** The end of the root that the read behind `memoryCount` goes by, as a row shows it; absent where memory is off. */
    memoryRoot?: string;
    /** When `memoryRoots` returns a checkout and the block root is known, `blockRoot` shows the session path suffix and `memoryRoot` shows the checkout path suffix. */
    blockRoot?: string;
    pendingOpsCount: number;
    /** Every answer of the server says it. It is absent where the terminal shows an earlier answer in place of a failed read. */
    history_summarizerRunning?: boolean;
    /** Why the summarizer's last run gave the session nothing; absent where it works, waits for its turn, or is off. */
    summarizerNotice?: SummarizerNotice;
    history_segmentInProgress: boolean;
    cacheTtl: string;
    /** Persistent runtime failure shown directly in the sidebar when non-null. */
    lastTransformError: string | null;
    projectIdentity: string | null;
    history_segmentTokens: number;
    factTokens: number;
    memoryTokens: number;
    /**
     * docsTokens estimates the injected <project-docs> block from root ARCHITECTURE.md and STRUCTURE.md in m[0].
     */
    docsTokens: number;
    /**
     * profileTokens estimates injected promoted user memories in the <user-profile> block in m[0].
     */
    profileTokens: number;
    /**
     * conversationTokens is what the other counts leave of the input. The plugin measures the history alone, so the system prompt, tools, and injected blocks are in it.
     */
    conversationTokens: number;
    /**
     * toolCallTokens estimates tool call I/O in tool_use, tool_result, tool, and tool-invocation parts.
     */
    toolCallTokens: number;
    /**
     * toolDefinitionTokens measures request `tools` schema tokens keyed by `{providerID, modelID, agentName}` and remains zero until the first measured turn.
     */
    toolDefinitionTokens: number;
    /** Persisted reclaimable (U) and eligible (T) token counts used by both nudge mechanisms. */
    tailHygiene?: TailHygieneStatus;
    /**
     * `executeThreshold` is the effective execute-threshold percentage for the active model.
     * `execute_threshold_tokens` is converted to a percentage after per-model resolution.
     * `executeThreshold` appears beside `usagePercentage` in the sidebar and status dialog.
     * `executeThreshold` lets users compare usage with the compaction threshold.
     * `executeThreshold` defaults to `65` when no live model is known.
     * The scheduler and transform paths default `executeThreshold` to `65` when no live model is known.
     */
    executeThreshold: number;
    /**
     * The clamp flag is true when `executeThreshold` is reduced to the 90% cap.
     * The clamp applies above 90% of `contextLimit`, whether configured in tokens or as a percentage.
     * The sidebar and status dialog mark values clamped below the configured threshold.
     * The marker is absent when no clamp occurred.
     */
    executeThresholdClamped?: boolean;
    /** The session exposes Rust module cache boundary state only in Rust authority mode. */
    boundaryPresent?: boolean;
    coverageOrdinal?: number | null;
    newWorkTokens?: number | null;
    totalInputTokens?: number | null;
}

/** A `+` suffix marks a truncated read; the count is a lower bound. */
export function formatMemoryCount(
    snapshot: Pick<SidebarSnapshot, "memoryCount" | "memoryTruncated">,
): string {
    return `${snapshot.memoryCount}${snapshot.memoryTruncated ? "+" : ""}`;
}

/**
 * A state that keeps the canonical rows back stands alone, and a snapshot without one says `unknown`: a zero means that a
 * read counted none. A rule that came as a list or as a question is stored for the search alone. The user who sees the
 * number go up would take it for one that each new session begins with. A rule marked stale is counted apart from those, since
 * the ranked search does not find it. Where not every rule that can be stale was asked about, those for the search alone
 * are not counted: some of them can be stale. Of a truncated read each count is a lower bound. `no_required_consumer` says
 * that ranked search is not set up, as on a standard installation: the rules are served, so the count stands by itself.
 */
export function formatMemoryStatus(
    snapshot: Pick<
        SidebarSnapshot,
        | "memoryCount"
        | "memoryBySearchAlone"
        | "memoryMarkedStale"
        | "memoryTruncated"
        | "memoryState"
    >,
): string {
    const { memoryState: state, memoryCount, memoryMarkedStale, memoryTruncated } = snapshot;
    if (!state) return "unknown";
    const count = formatMemoryCount(snapshot);
    const isUnsettled = memoryMarkedStale === null || memoryMarkedStale?.atLeast === true;
    const memoryBySearchAlone = isUnsettled ? 0 : (snapshot.memoryBySearchAlone ?? 0);
    // The room of a block, which no status asks for, can leave more of the rest to the search.
    const canBeMore = memoryBySearchAlone < memoryCount - (memoryMarkedStale?.count ?? 0);
    const part =
        memoryBySearchAlone < memoryCount
            ? `${count}, ${memoryBySearchAlone}${memoryTruncated || canBeMore ? "+" : ""}`
            : count;
    const served = memoryBySearchAlone > 0 ? `${part} by search alone` : count;
    const counted = `${served}${markedStale(snapshot)}`;
    if (state === "available" || state === "unavailable:no_required_consumer") return counted;
    return leavesCanonicalRows(state) ? `${counted} (${state})` : state;
}

function markedStale(
    snapshot: Pick<SidebarSnapshot, "memoryMarkedStale" | "memoryTruncated">,
): string {
    const { memoryMarkedStale: marked, memoryTruncated } = snapshot;
    if (marked === undefined) return "";
    if (marked === null) return " (marked stale unknown)";
    const { count, atLeast } = marked;
    if (count === 0 && !atLeast) return "";
    return ` (${atLeast || memoryTruncated ? "at least " : ""}${count} marked stale)`;
}

export interface StatusDetail extends SidebarSnapshot {
    totalTags: number;
    lastResponseTime: number;
    lastTransformError: string | null;
    isSubagent: boolean;
    contextLimit: number;
    windowGeometry?: {
        usableSoft: number;
        usableHard: number;
        geometry: "shared_upfront" | "shared_truncating" | "separate";
        derivation: {
            window: number;
            reserve: number;
            reserveSource:
                | "output_catalog"
                | "output_config"
                | "input_cap"
                | "wall_margin"
                | "none";
            geometry: "shared_upfront" | "shared_truncating" | "separate";
        };
    };
    /** What the harness states for a model whose window is under the floor. `windowGeometry` is absent then. */
    windowUnderFloor?: number;
    /**
     * cacheTtlMs uses -1 for cacheTtl "never".
     * JSON-RPC cannot represent Infinity, and 0 means unset.
     * -1 represents never expiration without relying on `cacheNeverExpires`.
     */
    cacheTtlMs: number;
    /** cacheRemainingMs is the remaining idle-TTL duration: -1 means never expires and 0 means expired.
     * A value of 0 means expired only when lastResponseTime > 0; positive values count down. */
    cacheRemainingMs: number;
    cacheExpired: boolean;
    /** cacheNeverExpires is true when cacheTtl is "never" and disables the idle-TTL heuristic.
     * cacheNeverExpires duplicates `cacheTtlMs === -1` for readability. */
    cacheNeverExpires?: boolean;
    executeThreshold: number;
    /**
     * executeThresholdMode identifies the config source that produced executeThreshold.
     * Tokens mode applies when execute_threshold_tokens matches the session model.
     * Tokens mode converts execute_threshold_tokens to a percentage; percentage mode uses percentage config.
     */
    executeThresholdMode: "percentage" | "tokens";
    /**
     * `executeThresholdTokens` is the token threshold (≤ 80% × `contextLimit`) that triggers execution; it is undefined in percentage mode.
     */
    executeThresholdTokens?: number;
    protectedTagCount: number;
    historyBudgetPercentage: number;
    historyBlockTokens: number;
    compressionBudget: number | null;
    compressionUsage: string | null;
    /** toastDurationMs is the effective configured toast duration in ms after config resolution. */
    toastDurationMs: number;
    /** loggerDiagnostics records runtime logger write failures observed by this plugin process. */
    loggerDiagnostics: LoggerDiagnostics;
    /** The compaction-timing lines `/eidnara-status` prints, heading first; absent when the daemon reported no summarizer timeline. */
    compactionTiming?: string[];
    foldAuthorityLines?: string[];
    /** What the model calls of Eidnara took, as `/eidnara-status` prints it, heading first; absent where it says nothing. */
    modelUsage?: string[];
    awsCredentials: string;
    /** The daemon's search admission line; absent when the status carries no search admission block. */
    searchAdmission?: string;
    memoryNotice?: string;
    /** That capture is on or refused for the session, or that nobody could tell; {@link memoryNotice} says where it is off. Where it is on, the route names nobody and {@link personLine} tells of no other name, it says too whom the captures are kept for. */
    captureStatus?: string;
    /** What `sessionNameLines` says of the persons whose names the session's routes were opened with; one that does not stand yet counts with the name that it would be opened with now. Behind it `newNameLine`, where the user's file tells another name than the route's, or none, and not where the file cannot tell. That name is for display alone: nothing logs or stores it. */
    personLine?: string;
    /** What `folderNotice` says of the session's directory, and behind it what `youngCheckoutNotice` says of its checkout, which it does not of a session of two roots. Absent where neither says anything, and where OpenCode has not named the directory. */
    checkoutNotice?: string;
}

export interface RpcNotificationMessage {
    id: number;
    type: string;
    payload: Record<string, unknown>;
    sessionId?: string;
}
