/**
 * Shared types for RPC between server and TUI plugins.
 * Both sides import these — no SQLite dependency.
 */

import type { FoldAuthorityStatus } from "./fold-authority-status";
import { leavesCanonicalRows } from "./kernel-client/state";
import type { LoggerDiagnostics } from "./logger";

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
    /** Historical history_segment rows retained while native compaction owns the window. */
    archivedHistorySegmentCount?: number;
    /** Rows the kernel serves this project on the `explicit_search` surface. */
    memoryCount: number;
    /** True when the read behind `memoryCount` was truncated by the daemon's per-read bounds, making the count a lower bound. */
    memoryTruncated?: boolean;
    /** The kernel's state key for that read, such as `available` or `unavailable:daemon_absent`. */
    memoryState: string | null;
    memoryBlockCount: number;
    pendingOpsCount: number;
    history_summarizerRunning: boolean;
    history_segmentInProgress: boolean;
    sessionNoteCount: number;
    readyConditionalNoteCount: number;
    cacheTtl: string;
    /** Persistent runtime failure shown directly in the sidebar when non-null. */
    lastTransformError: string | null;
    lastMemoryClassifierRunAt: number | null;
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
     * conversationTokens estimates user and assistant text, reasoning, and image content excluding injected session-history, project-docs, and user-profile blocks.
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
    /**
     * The session reports live recomp or session-upgrade progress; otherwise it reports null.
     */
    recompProgress?: {
        /* */
        kind?: "recomp" | "upgrade" | "embed" | "wrapup";
        phase: "recomp" | "migration" | "done" | "failed" | "skipped";
        processedMessages: number;
        totalMessages: number;
        passCount: number;
        history_segmentsCreated: number;
        message?: string;
        note?: string;
    } | null;
    memory_classifierProgress?: { task: string; processed: number; total: number } | null;
    memory_classifierBacklog?: Record<string, { pending: number; total: number }>;
}

/** A `+` suffix marks a truncated read; the count is a lower bound. */
export function formatMemoryCount(
    snapshot: Pick<SidebarSnapshot, "memoryCount" | "memoryTruncated">,
): string {
    return `${snapshot.memoryCount}${snapshot.memoryTruncated ? "+" : ""}`;
}

/** When a state prevents reading canonical rows, displaying the state alone distinguishes a missing count from a measured zero. */
export function formatMemoryStatus(
    snapshot: Pick<SidebarSnapshot, "memoryCount" | "memoryTruncated" | "memoryState">,
): string {
    const state = snapshot.memoryState;
    if (!state || state === "available") return formatMemoryCount(snapshot);
    return leavesCanonicalRows(state) ? `${formatMemoryCount(snapshot)} (${state})` : state;
}

export interface StatusDetail extends SidebarSnapshot {
    tagCounter: number;
    activeTags: number;
    droppedTags: number;
    totalTags: number;
    activeBytes: number;
    lastResponseTime: number;
    lastNudgeTokens: number;
    lastTransformError: string | null;
    isSubagent: boolean;
    pendingOps: Array<{ tagId: number; operation: string }>;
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
    awsCredentials: string;
    /** The daemon's search admission line; absent when the status carries no search admission block. */
    searchAdmission?: string;
    memoryNotice?: string;
    capturePausedLine?: string;
}

export interface RpcNotificationMessage {
    id: number;
    type: string;
    payload: Record<string, unknown>;
    sessionId?: string;
}
