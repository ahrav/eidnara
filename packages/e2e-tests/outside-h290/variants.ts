/**
 * Outside seat h290: the variants of the day. Each lays its keys over the file of a person who changed nothing
 * (`host.connection_file` and the summarizer's model, which `eidnara setup` writes), in the plugin's file and in the
 * daemon's, as one configuration directory gives both.
 */
import type { Means } from "../src/ab-eval/compare";

export interface Variant {
    /** Keys laid over both files. */
    over?: Record<string, unknown>;
    /** Keys of the plugin's file alone, in place of `over`. */
    user?: Record<string, unknown>;
    /** Keys of the daemon's file alone, in place of `over`. */
    daemon?: Record<string, unknown>;
    /** The driver's own spelled-out file, as the tree's test runs it. */
    spelled?: true;
    /** The capture queue is not waited for: capture is off, or nothing reads it. */
    noCaptureWait?: true;
    means?: Means;
    /** What the variant turns off or halves, for the table. */
    note: string;
}

export const VARIANTS: Record<string, Variant> = {
    base: { note: "the defaults: a file with the daemon's place and the summarizer's model alone" },
    spelled: { spelled: true, note: "control: the driver's own file, which spells eight defaults out" },
    "harness-alone": { means: "none", note: "control: the harness without Eidnara (means none)" },
    "memory-off": { means: "eidnara_off", noCaptureWait: true, note: "memory.enabled false (means eidnara_off)" },
    "capture-off": { over: { memory: { auto_capture: false } }, noCaptureWait: true, note: "memory.auto_capture false" },
    "promote-off": { over: { memory: { auto_promote: false } }, noCaptureWait: true, note: "memory.auto_promote false" },
    "inject-off": { over: { memory: { auto_inject: { enabled: false } } }, note: "memory.auto_inject.enabled false" },
    "budget-half": { over: { memory: { injection_budget_tokens: 2000 } }, note: "memory.injection_budget_tokens 4000 -> 2000" },
    "budget-least": { over: { memory: { injection_budget_tokens: 500 } }, note: "memory.injection_budget_tokens 4000 -> 500, the least" },
    "hint-off": { over: { memory: { auto_search: { enabled: false } } }, note: "memory.auto_search.enabled false" },
    "hint-score-half": { over: { memory: { auto_search: { score_threshold: 0.3 } } }, note: "memory.auto_search.score_threshold 0.6 -> 0.3" },
    "hint-chars-half": { over: { memory: { auto_search: { min_prompt_chars: 10 } } }, note: "memory.auto_search.min_prompt_chars 20 -> 10" },
    "compaction-off": { over: { compaction: { enabled: false } }, note: "compaction.enabled false" },
    "threshold-half": { over: { execute_threshold_percentage: 32.5 }, note: "execute_threshold_percentage 65 -> 32.5" },
    "history-half": { over: { history_budget_percentage: 0.075 }, note: "history_budget_percentage 0.15 -> 0.075" },
    "protected-half": { over: { protected_tags: 10 }, note: "protected_tags 20 -> 10" },
    "reasoning-half": { over: { clear_reasoning_age: 25 }, note: "clear_reasoning_age 50 -> 25" },
    "guidance-off": { over: { system_prompt_injection: { enabled: false } }, note: "system_prompt_injection.enabled false" },
    "temporal-off": { over: { temporal_awareness: false }, note: "temporal_awareness false" },
    "docs-off": { over: { project_docs: { files: [] } }, note: "project_docs.files [ARCHITECTURE.md, STRUCTURE.md] -> []" },
    "surface-light": { over: { prompt_surface: { default: "light" } }, note: "prompt_surface.default full -> light" },
    "ttl-half": { over: { cache_ttl: "150s" }, note: "cache_ttl 5m -> 150s" },
    "todowrite-off": { over: { todowrite: { enabled: false } }, note: "todowrite.enabled false (Pi alone)" },
    "overlay-off": { over: { todowrite: { overlay: false } }, note: "todowrite.overlay false (Pi alone)" },
    "window-half": { over: { history_summarizer: { context_limit_tokens: 64000 } }, note: "history_summarizer.context_limit_tokens 128000 -> 64000" },
    "researcher-half": { over: { context_researcher: { timeout_ms: 15000 } }, note: "context_researcher.timeout_ms 30000 -> 15000" },
    "toast-half": { over: { toast_duration_ms: 2500 }, note: "toast_duration_ms 5000 -> 2500" },
    inert: {
        over: {
            commit_cluster_trigger: { enabled: false, min_clusters: 1 },
            fail_closed_blocking: false,
            storage: { enforce_private_permissions: false },
            sqlite: { cache_size_mb: 32, mmap_size_mb: 0 },
            history_summarizer_timeout_ms: 150000,
            memory: { retrieval_count_promotion_threshold: 1, git_commit_indexing: { enabled: true, since_days: 182, max_commits: 1000 } },
        },
        note: "every key that the schema calls accepted without effect, turned off or halved at once",
    },
    "no-summarizer": {
        user: { history_summarizer: { model: null } },
        daemon: { history_summarizer: { module_model: null } },
        noCaptureWait: true,
        note: "no summarizer model named: the file of a person who skipped the question of `eidnara setup`",
    },
};

/** A variant of the environment: the level of the plugin's log, which no file sets. */
export const LOG_LEVELS: Record<string, string> = { "log-warn": "warn", "log-off": "off" };
VARIANTS["log-warn"] = { note: "EIDNARA_LOG_LEVEL unset (debug) -> warn, in the harness's environment" };
VARIANTS["log-off"] = { note: "EIDNARA_LOG_LEVEL unset (debug) -> off, in the harness's environment" };
VARIANTS["ttl-long"] = { over: { cache_ttl: "1h" }, note: "cache_ttl 5m -> 1h, for the run with a wait" };
VARIANTS["budget-double"] = { over: { memory: { injection_budget_tokens: 8000 } }, note: "memory.injection_budget_tokens 4000 -> 8000, for the day that fills the block" };
VARIANTS["budget-most"] = { over: { memory: { injection_budget_tokens: 20000 } }, note: "memory.injection_budget_tokens 4000 -> 20000, the most, for the day that fills the block" };
VARIANTS["threshold-50"] = { over: { execute_threshold_percentage: 50 }, note: "execute_threshold_percentage 65 -> 50" };
VARIANTS["threshold-80"] = { over: { execute_threshold_percentage: 80 }, note: "execute_threshold_percentage 65 -> 80" };
VARIANTS["threshold-90"] = { over: { execute_threshold_percentage: 90 }, note: "execute_threshold_percentage 65 -> 90, the most" };
VARIANTS["half-hint-off"] = { over: { execute_threshold_percentage: 32.5, memory: { auto_search: { enabled: false } } }, note: "execute_threshold_percentage 32.5 and memory.auto_search.enabled false, for the day whose note leaves the request" };
