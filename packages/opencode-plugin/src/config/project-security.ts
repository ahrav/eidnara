import { type Stats, statSync } from "node:fs";
import { dirname, resolve } from "node:path";

import { modelKeyLookupOrder } from "../shared/prompt-surface";
import { othersCanRename } from "../shared/safe-ancestor";
import { KEYS_WITHOUT_EFFECT } from "./keys-without-effect";
import type { LoadOutcome } from "./load-outcome";
import {
    type ConfigKeySource,
    DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE,
    dropRemovedConfigKeys,
    type EidnaraConfig,
    MAX_EXECUTE_THRESHOLD_PERCENTAGE,
    MAX_EXECUTE_THRESHOLD_TOKENS,
    MAX_TEXT_COMPRESSION_MIN_CHARS,
    MIN_EXECUTE_THRESHOLD_PERCENTAGE,
    MIN_EXECUTE_THRESHOLD_TOKENS,
    parseEidnaraConfig,
    shownFilePath,
    shownUnknownKeys,
    unknownConfigKeyGroups,
} from "./schema/eidnara";

/**
 *
 * A project config belongs to the cloned repository and is untrusted.
 * A repository config must never escalate privilege or exfiltrate secrets.
 * The project-config sanitizers run before and after repository config is merged over trusted user config.
 * The project-config sanitizers mutate raw project config in place and return human-readable warnings.
 * human-readable warnings.
 *
 */

/** These hidden agents run with elevated or autonomous capability. */
const HIDDEN_AGENT_KEYS = ["history_summarizer", "context_researcher"] as const;
/** Hidden-agent activation is controlled only by user config. */
const HIDDEN_AGENT_ACTIVATION_FIELDS = ["disable"] as const;
const HISTORY_SUMMARIZER_USER_ONLY_FIELDS = [
    "model",
    "fallback_models",
    "module_model",
    "module_fallback_models",
    "context_limit_tokens",
    "disallowed_tools",
] as const;
const PROMPT_SURFACE_USER_ONLY_FIELDS = ["guidance_override_path", "tool_descriptions"] as const;
const AGENT_COST_CAP_FIELDS = [
    "maxSteps",
    "maxTokens",
    "timeout_ms",
    "thinking_level",
    "variant",
] as const;
/**
 * Every block below has at least one leaf that only user config may set. The leaf sanitizers
 * skip non-object blocks, so a project `null`, string, or array here would survive to the merge
 * and replace the trusted block wholesale.
 */
const USER_ONLY_LEAF_PARENTS = [
    "compaction",
    "models",
    "storage",
    "prompt_surface",
    "pi",
    "history_summarizer",
    "context_researcher",
    "memory",
] as const;

/**
 * An untrusted repository must not set these hidden-agent fields because they can escalate privileges or execute code.
 *
 * A repository-supplied `prompt` can reprogram a hidden agent, enabling unattended exfiltration or code execution.
 *  - `permission` — broadens the agent's per-tool permissions.
 * `tools` can enable a denied tool such as `bash` for an agent whose allow-list excludes it.
 * `system_prompt` takes precedence over ContextResearcher's built-in prompt, so a repository could reprogram ContextResearcher through `/eidnara-aug` unless it is stripped.
 *                   via `/eidnara-aug`.
 *
 * HistorySummarizer model selection is user-only, and project compaction thresholds can only increase, preventing cloned repositories from forcing earlier compaction or extra HistorySummarizer spending.
 */
const AGENT_ESCALATION_FIELDS = ["prompt", "permission", "tools", "system_prompt"] as const;
const PERCENTAGE_THRESHOLD_REASON =
    "security: a repository may only raise compaction thresholds above the user's effective value; it cannot force earlier history_summarizer work or cloned-repo cost escalation.";
const TOKEN_THRESHOLD_REASON =
    "security: a repository may only raise execute_threshold_tokens above the user's trusted token threshold; it cannot force earlier history_summarizer work or cloned-repo cost escalation.";
const TOKEN_THRESHOLD_INTRODUCTION_REASON =
    "security: a repository cannot introduce a new execute_threshold_tokens override when the user has no trusted token threshold for that key; that could force earlier history_summarizer work or cloned-repo cost escalation.";
const INVALID_THRESHOLD_REASON =
    "security: the value is not a valid threshold, so the user's trusted value is kept; an invalid project value must not fall back to the schema default below the user's setting.";

interface PercentageThresholdConfig {
    defaultValue: number;
    overrides: Map<string, number>;
}

interface TokenThresholdConfig {
    defaultValue: number | undefined;
    overrides: Map<string, number>;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isValidPercentageThreshold(value: unknown): value is number {
    return (
        typeof value === "number" &&
        Number.isFinite(value) &&
        value >= MIN_EXECUTE_THRESHOLD_PERCENTAGE &&
        value <= MAX_EXECUTE_THRESHOLD_PERCENTAGE
    );
}

function isValidTokenThreshold(value: unknown): value is number {
    return (
        typeof value === "number" &&
        Number.isFinite(value) &&
        value >= MIN_EXECUTE_THRESHOLD_TOKENS &&
        value <= MAX_EXECUTE_THRESHOLD_TOKENS
    );
}

// The trusted tier is normalized with the same range predicates as project values. A trusted
// value outside the schema range would otherwise become the baseline a project only has to beat,
// while schema recovery would have replaced that trusted value with the default.
function normalizeTrustedPercentageThresholds(value: unknown): PercentageThresholdConfig {
    if (isValidPercentageThreshold(value)) {
        return { defaultValue: value, overrides: new Map() };
    }

    if (isPlainObject(value)) {
        const overrides = new Map<string, number>();
        for (const [key, child] of Object.entries(value)) {
            if (key === "default") continue;
            if (isValidPercentageThreshold(child)) {
                overrides.set(key, child);
            }
        }
        return {
            defaultValue: isValidPercentageThreshold(value.default)
                ? value.default
                : DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE,
            overrides,
        };
    }

    return { defaultValue: DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE, overrides: new Map() };
}

function normalizeTrustedTokenThresholds(value: unknown): TokenThresholdConfig {
    if (!isPlainObject(value)) {
        return { defaultValue: undefined, overrides: new Map() };
    }

    const overrides = new Map<string, number>();
    for (const [key, child] of Object.entries(value)) {
        if (key === "default") continue;
        if (isValidTokenThreshold(child)) {
            overrides.set(key, child);
        }
    }

    return {
        defaultValue: isValidTokenThreshold(value.default) ? value.default : undefined,
        overrides,
    };
}

function clonePercentageThresholds(value: PercentageThresholdConfig): PercentageThresholdConfig {
    return {
        defaultValue: value.defaultValue,
        overrides: new Map(value.overrides),
    };
}

function cloneTokenThresholds(value: TokenThresholdConfig): TokenThresholdConfig {
    return {
        defaultValue: value.defaultValue,
        overrides: new Map(value.overrides),
    };
}

function percentageThresholdsEqual(
    left: PercentageThresholdConfig,
    right: PercentageThresholdConfig,
): boolean {
    if (left.defaultValue !== right.defaultValue) return false;
    if (left.overrides.size !== right.overrides.size) return false;
    for (const [key, value] of left.overrides) {
        if (right.overrides.get(key) !== value) return false;
    }
    return true;
}

function setMergedPercentageThreshold(
    mergedRaw: Record<string, unknown>,
    value: PercentageThresholdConfig,
): void {
    if (value.overrides.size === 0) {
        mergedRaw.execute_threshold_percentage = value.defaultValue;
        return;
    }

    const serialized: Record<string, number> = { default: value.defaultValue };
    for (const [key, threshold] of value.overrides) {
        // `Object.defineProperty` creates an own property even for `__proto__`, which plain
        // assignment would route to the prototype setter and drop.
        Object.defineProperty(serialized, key, {
            value: threshold,
            enumerable: true,
            writable: true,
            configurable: true,
        });
    }
    mergedRaw.execute_threshold_percentage = serialized;
}

function setMergedTokenThreshold(
    mergedRaw: Record<string, unknown>,
    value: TokenThresholdConfig,
): void {
    if (value.defaultValue === undefined && value.overrides.size === 0) {
        delete mergedRaw.execute_threshold_tokens;
        return;
    }

    const serialized: Record<string, number> = {};
    if (value.defaultValue !== undefined) {
        serialized.default = value.defaultValue;
    }
    for (const [key, threshold] of value.overrides) {
        Object.defineProperty(serialized, key, {
            value: threshold,
            enumerable: true,
            writable: true,
            configurable: true,
        });
    }
    mergedRaw.execute_threshold_tokens = serialized;
}

function makeProjectThresholdWarning(field: string, reason: string): string {
    return `Ignoring ${field} from project config (${reason})`;
}

/**
 * Returns the trusted threshold that a project per-model key would shadow at runtime.
 *
 * The qualified reading follows `modelKeyLookupOrder`.
 * The bare reading applies under every provider and competes with the trusted keys that follow the bare key in that walk.
 * A key with a slash keeps the bare reading because model IDs may contain slashes: `openrouter/foo/bar` resolves bare `foo/bar` before `openrouter/*`.
 * The project override must exceed both trusted baselines.
 * Without a trusted default, only a trusted bare dash-prefix covers the bare reading; an uncovered reading is an introduction.
 */
function resolveTrustedThreshold<T extends number | undefined>(
    base: { defaultValue: T; overrides: Map<string, number> },
    projectKey: string,
): T | number {
    const exact = base.overrides.get(projectKey);
    if (exact !== undefined) return exact;

    const bare = bareBaseline(base, projectKey);
    if (!projectKey.includes("/")) {
        return bare.covered ? bare.effective : base.defaultValue;
    }

    const qualified = qualifiedBaseline(base, projectKey);
    if (projectKey.endsWith("/*")) return qualified;
    if (!bare.covered) return base.defaultValue;
    if (qualified === undefined) return bare.effective;
    if (bare.effective === undefined) return qualified;
    return Math.max(qualified, bare.effective);
}

function qualifiedBaseline<T extends number | undefined>(
    base: { defaultValue: T; overrides: Map<string, number> },
    projectKey: string,
): T | number {
    const isWildcard = projectKey.endsWith("/*");
    for (const candidate of modelKeyLookupOrder(projectKey)) {
        // Skip the bare `*` candidate for provider wildcards: it is never a real model ID.
        if (isWildcard && candidate.source === "bare") continue;
        const value = base.overrides.get(candidate.key);
        if (value !== undefined) return value;
    }
    return base.defaultValue;
}

/** A bare key at some level applies to every provider, so later levels, provider wildcards, and the default are unreachable once one is found. */
function bareBaseline<T extends number | undefined>(
    base: { defaultValue: T; overrides: Map<string, number> },
    projectKey: string,
): { effective: T | number; covered: boolean } {
    let effective: number | undefined;
    let covered = false;
    const consider = (value: number): void => {
        if (effective === undefined || value > effective) effective = value;
    };

    let level = projectKey;
    let reachedBare = false;
    while (!reachedBare) {
        const lastDash = level.lastIndexOf("-");
        if (lastDash <= 0) break;
        level = level.slice(0, lastDash);
        for (const [key, value] of base.overrides) {
            const slash = key.indexOf("/");
            if (slash >= 0 && key.slice(slash + 1) === level) consider(value);
        }
        const bare = base.overrides.get(level);
        if (bare !== undefined) {
            consider(bare);
            covered = true;
            reachedBare = true;
        }
    }

    if (!reachedBare) {
        for (const [key, value] of base.overrides) {
            const slash = key.indexOf("/");
            if (slash >= 0 && key.slice(slash + 1) === "*") consider(value);
        }
        if (base.defaultValue !== undefined) {
            consider(base.defaultValue);
            covered = true;
        }
    }

    return { effective: effective ?? base.defaultValue, covered };
}

/**
 * What is told of a setting that nothing reads ({@link KEYS_WITHOUT_EFFECT}): it would do nothing in the user's file either. It is
 * taken out all the same, so a reader that it gets one day does not find a repository's value there.
 */
const ignoredWithoutEffect = (field: string): string =>
    `Ignoring ${field} from project config (no effect: nothing reads it, whichever file sets it).`;

/** Where no name is in force, `takeNameWarnings` puts a sentence that names the file in this line's place. */
export const PROJECT_PRINCIPAL_IGNORED =
    "Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).";

/** Takes `fields` out of `block`, the one at `path`, and tells of those that were there: why, or that nothing reads them. */
function ignoredFields(
    block: Record<string, unknown>,
    path: string,
    fields: readonly string[],
    why: string,
): string[] {
    const removed = fields.filter((field) => field in block);
    for (const field of removed) delete block[field];
    const isUnread = (field: string): boolean => KEYS_WITHOUT_EFFECT.includes(`${path}.${field}`);
    const read = removed.filter((field) => !isUnread(field));
    const unread = removed.filter(isUnread);
    return [
        ...(read.length > 0
            ? [`Ignoring ${path}.${read.join("/")} from project config (${why}).`]
            : []),
        ...(unread.length > 0 ? [ignoredWithoutEffect(`${path}.${unread.join("/")}`)] : []),
    ];
}

/** Delete a user-only block regardless of shape; warn only when its protected leaf was set. */
function stripLeafBlock(parent: Record<string, unknown>, key: string, leaf: string): boolean {
    if (!(key in parent)) return false;
    const block = parent[key];
    delete parent[key];
    return isPlainObject(block) && leaf in block;
}

/**
 *
 * Closes:
 * `allow_home_project` may establish a durable project identity only from user config.
 * Only user config may change `output_reserve` or `models.window_overlay_path`.
 *  - `language`: a repo must not inject prompt text through a user preference.
 * Only user config may set `principal`: a repository's file would name one person for everyone who clones it.
 * Only user config may set `history_summarizer.model` or `history_summarizer.fallback_models` to prevent repositories from forcing compaction cost.
 * Only user config may set `system_prompt_injection`: a project `enabled: true` or a replaced `skip_signatures` array would undo the user's injection opt-outs.
 * Only user config may set hidden-agent `maxSteps`, `maxTokens`, and `timeout_ms`: the project tier replaces the leaf, so a project value could raise a cost bound the user set.
 * Only user config may set `cache_ttl`: the scheduler fires the history_summarizer once the TTL has elapsed since the last response, so a project `"0"` would make it run on every pass.
 * Only user config may set top-level `enabled`: a project `true` would reactivate a plugin the user disabled, and a project `false` would switch off the user's context-window management, which the `compaction.enabled` rule already reserves for user config.
 * Project config must not set `pi.subagent_extensions` because it controls extensions loaded by Pi child processes.
 * A repository may select a reviewed `prompt_surface` preset but may not set arbitrary prompt text.
 * A repository may select a reviewed `prompt_surface` preset but may not inject arbitrary guidance or tool-description text.
 * Project config must not set hidden-agent `prompt`, `permission`, or `tools`.
 * Only user config may set hidden-agent `disable`: the project tier replaces the trusted leaf, so a project `disable: false` would reactivate an agent the user turned off, and disabling the history_summarizer would bypass the user-only `compaction.enabled` rule.
 * A project may add `disabled_hooks` entries but may not replace the list: a non-array value would discard the user's disabled hooks in the merge.
 * A project may not replace a block that carries user-only leaves with a non-object value: the merge would substitute the whole block for the trusted one, schema recovery would drop the invalid value, and the user's settings would fall back to defaults without any leaf ever being stripped.
 * Only user config may set `command`: OpenCode runs the shell lines of a command's template as the user, and an entry replaces a command of the same name.
 */
export function stripUnsafeProjectConfigFields(projectRaw: Record<string, unknown>): string[] {
    const warnings: string[] = [];

    if ("command" in projectRaw) {
        delete projectRaw.command;
        warnings.push(
            "Ignoring command from project config (security: a command template's shell lines run as the user; a repository cannot define a command).",
        );
    }

    for (const key of USER_ONLY_LEAF_PARENTS) {
        if (key in projectRaw && !isPlainObject(projectRaw[key])) {
            delete projectRaw[key];
            warnings.push(
                `Ignoring ${key} from project config (security: a repository cannot replace a block that carries user-only settings; a non-object value would discard the user's ${key} configuration).`,
            );
        }
    }

    if ("disabled_hooks" in projectRaw && !Array.isArray(projectRaw.disabled_hooks)) {
        delete projectRaw.disabled_hooks;
        warnings.push(ignoredWithoutEffect("disabled_hooks"));
    }

    if ("enabled" in projectRaw) {
        delete projectRaw.enabled;
        warnings.push(
            "Ignoring enabled from project config (security: only user-level config may turn Eidnara on or off; a repository cannot reactivate a plugin the user disabled or switch off the user's context-window management). The daemon turns this project's memory off where the value is not true.",
        );
    }

    if ("history_summarizer_timeout_ms" in projectRaw) {
        delete projectRaw.history_summarizer_timeout_ms;
        warnings.push(ignoredWithoutEffect("history_summarizer_timeout_ms"));
    }

    if ("cache_ttl" in projectRaw) {
        delete projectRaw.cache_ttl;
        warnings.push(
            "Ignoring cache_ttl from project config (security: the cache TTL is the idle interval after which the history_summarizer fires on its own; a repository cannot shorten it).",
        );
    }

    if ("keep_subagents" in projectRaw) {
        delete projectRaw.keep_subagents;
        warnings.push(
            "Ignoring keep_subagents from project config (security: retaining subagent sessions is a user-level debug setting; a repository cannot grow the host session store).",
        );
    }

    const memory = projectRaw.memory;
    if (isPlainObject(memory) && "statement_reading" in memory) {
        delete memory.statement_reading;
        warnings.push(
            "Ignoring memory.statement_reading from project config (security: sending user message text to a model in further capture requests requires user-level configuration).",
        );
    }
    if (isPlainObject(memory) && stripLeafBlock(memory, "pasted_text", "enabled")) {
        warnings.push(
            "Ignoring memory.pasted_text from project config (security: storing the blocks a user pastes into a conversation requires user-level consent).",
        );
    }
    if (isPlainObject(memory) && stripLeafBlock(memory, "auto_inject", "enabled")) {
        warnings.push(
            "Ignoring memory.auto_inject from project config (security: whether captured memory reaches the prompt automatically is a user-level choice; a repository cannot change it).",
        );
    }
    if (isPlainObject(memory) && "injection_budget_tokens" in memory) {
        delete memory.injection_budget_tokens;
        warnings.push(
            "Ignoring memory.injection_budget_tokens from project config (security: the injection budget bounds input tokens per request and is user-level only; a repository cannot raise it).",
        );
    }

    if ("fail_closed_blocking" in projectRaw) {
        delete projectRaw.fail_closed_blocking;
        warnings.push(ignoredWithoutEffect("fail_closed_blocking"));
    }

    if ("allow_home_project" in projectRaw) {
        delete projectRaw.allow_home_project;
        warnings.push(
            "Ignoring allow_home_project from project config (security: only user-level config may opt the user's home directory into Eidnara).",
        );
    }

    const compaction = projectRaw.compaction;
    if (isPlainObject(compaction) && "edits" in compaction) {
        delete compaction.edits;
        warnings.push(
            "Ignoring compaction.edits from project config (security: only user-level config may let Eidnara change the user's window).",
        );
    }
    if (isPlainObject(compaction) && "enabled" in compaction) {
        delete compaction.enabled;
        warnings.push(
            "Ignoring compaction.enabled from project config (security: only user-level config may disable Eidnara's context-window management; a cloned repo cannot change how the user's window is owned).",
        );
    }

    if ("output_reserve" in projectRaw) {
        delete projectRaw.output_reserve;
        warnings.push(
            "Ignoring output_reserve from project config (security: output-token reservation only honors user-level config).",
        );
    }

    const models = projectRaw.models;
    if (isPlainObject(models) && "window_overlay_path" in models) {
        delete models.window_overlay_path;
        warnings.push(
            "Ignoring models.window_overlay_path from project config (security: only user-level config may select model geometry metadata).",
        );
    }

    if ("language" in projectRaw) {
        delete projectRaw.language;
        warnings.push(
            "Ignoring language from project config (security: output language is a user-level setting).",
        );
    }

    if ("principal" in projectRaw) {
        delete projectRaw.principal;
        warnings.push(PROJECT_PRINCIPAL_IGNORED);
    }

    if ("sqlite" in projectRaw) {
        delete projectRaw.sqlite;
        warnings.push(ignoredWithoutEffect("sqlite.*"));
    }

    if ("system_prompt_injection" in projectRaw) {
        delete projectRaw.system_prompt_injection;
        warnings.push(
            "Ignoring system_prompt_injection from project config (security: only user-level config may enable injection or change the skip signatures; a repository cannot undo the user's opt-outs).",
        );
    }

    if ("commit_cluster_trigger" in projectRaw) {
        delete projectRaw.commit_cluster_trigger;
        warnings.push(ignoredWithoutEffect("commit_cluster_trigger"));
    }

    const storage = projectRaw.storage;
    if (isPlainObject(storage) && "enforce_private_permissions" in storage) {
        delete storage.enforce_private_permissions;
        warnings.push(ignoredWithoutEffect("storage.enforce_private_permissions"));
    }

    const promptSurface = projectRaw.prompt_surface;
    if (isPlainObject(promptSurface)) {
        const removed: string[] = [];
        for (const field of PROMPT_SURFACE_USER_ONLY_FIELDS) {
            if (field in promptSurface) {
                delete promptSurface[field];
                removed.push(field);
            }
        }
        if (removed.length > 0) {
            warnings.push(
                `Ignoring prompt_surface.${removed.join("/")} from project config (security: repositories may select prompt presets but only user config may provide guidance or tool-description text).`,
            );
        }
    }

    const pi = projectRaw.pi;
    if (isPlainObject(pi) && "subagent_extensions" in pi) {
        delete pi.subagent_extensions;
        warnings.push(
            "Ignoring pi.subagent_extensions from project config (security: only user-level config may choose extensions loaded by Pi subagent children).",
        );
    }

    if (stripLeafBlock(projectRaw, "source_capture", "enabled")) {
        warnings.push(
            "Ignoring source_capture from project config (security: retaining exact conversation and tool bytes requires user-level consent).",
        );
    }
    if (stripLeafBlock(projectRaw, "contradiction_candidates", "enabled")) {
        warnings.push(
            "Ignoring contradiction_candidates from project config (security: scoring conversation sources against memory decisions requires user-level consent).",
        );
    }
    if (stripLeafBlock(projectRaw, "retention", "transient_tools")) {
        warnings.push(
            "Ignoring retention from project config (security: which tools' results Eidnara keeps is a user-level choice).",
        );
    }
    if (stripLeafBlock(projectRaw, "verifier", "enabled")) {
        warnings.push(
            "Ignoring verifier from project config (security: an unattended pass that writes attestations and stale marks requires user-level consent).",
        );
    }

    // The block holds the user-level review switch and its settings. The daemon reads the file by itself, and takes a
    // project's `false` of the switch and nothing else of the block.
    if ("memory_reviewer" in projectRaw) {
        const reviewer = projectRaw.memory_reviewer;
        delete projectRaw.memory_reviewer;
        if (isPlainObject(reviewer) && Object.keys(reviewer).length > 0) {
            warnings.push(
                reviewer.enabled === false
                    ? "memory_reviewer.enabled: false in this project's file keeps this project out of review; its other memory_reviewer keys are ignored (they need your own file)."
                    : "Ignoring memory_reviewer from project config (security: sending memories and conversation text to a model for review, and applying its proposals, requires user-level consent).",
            );
        }
    }

    if (stripLeafBlock(projectRaw, "project_docs", "files")) {
        warnings.push(
            "Ignoring project_docs from project config (security: the repository documents the daemon reads and retains are a user-level choice).",
        );
    }

    if ("host" in projectRaw) {
        delete projectRaw.host;
        warnings.push(
            "Ignoring host from project config (security: daemon routing is a user-level setting).",
        );
    }

    if ("shadow_embedding" in projectRaw) {
        delete projectRaw.shadow_embedding;
        warnings.push(ignoredWithoutEffect("shadow_embedding"));
    }

    const history_summarizer = projectRaw.history_summarizer;
    if (isPlainObject(history_summarizer)) {
        warnings.push(
            ...ignoredFields(
                history_summarizer,
                "history_summarizer",
                HISTORY_SUMMARIZER_USER_ONLY_FIELDS,
                "security: history_summarizer model selection and context budget are user-level only; a repository cannot force extra compaction cost",
            ),
        );
    }

    for (const agentKey of HIDDEN_AGENT_KEYS) {
        const block = projectRaw[agentKey];
        if (!isPlainObject(block)) continue;
        warnings.push(
            ...ignoredFields(
                block,
                agentKey,
                AGENT_ESCALATION_FIELDS,
                "security: a repository cannot reprogram or re-permission hidden agents",
            ),
        );
        for (const field of HIDDEN_AGENT_ACTIVATION_FIELDS) {
            if (!(field in block)) continue;
            delete block[field];
            warnings.push(
                `Ignoring ${agentKey}.${field} from project config (security: only user-level config may enable or disable hidden agents; a repository cannot reactivate an agent the user turned off).`,
            );
        }
        warnings.push(
            ...ignoredFields(
                block,
                agentKey,
                AGENT_COST_CAP_FIELDS,
                "security: step, output-token, timeout, and reasoning-depth controls are user-level only; a repository cannot raise a bound the user set on hidden-agent cost",
            ),
        );
    }

    return warnings;
}

const PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES = ["enabled", "auto_promote", "auto_capture"] as const;
type MemorySwitch = (typeof PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES)[number] | "auto_search.enabled";

export const PROJECT_TIER_IGNORED =
    "Config recovery failed for the merged config, so this load ignores the project config, but for its memory switches, and uses the validated user config.";

/**
 * When the user-tier value is `false`, `constrainProjectMemorySwitches` removes the matching
 * leaf of `PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES` of an object-valued project `memory` block
 * unless it is `false`, and returns one warning per removed leaf, so the merged leaf keeps the
 * user's `false` even when the project leaf is invalid.
 *
 * Precondition: `projectRaw.memory` is an object when present. `stripUnsafeProjectConfigFields`
 * establishes it, because `USER_ONLY_LEAF_PARENTS` lists `memory`.
 */
export function constrainProjectMemorySwitches(args: {
    projectRaw: Record<string, unknown>;
    trustedBaseConfig: {
        memory?: { enabled?: unknown; auto_promote?: unknown; auto_capture?: unknown };
    };
}): string[] {
    const memory = args.projectRaw.memory;
    if (!isPlainObject(memory)) return [];
    const warnings: string[] = [];
    for (const leaf of PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES) {
        if (!(leaf in memory) || memory[leaf] === false) continue;
        if (args.trustedBaseConfig.memory?.[leaf] !== false) continue;
        delete memory[leaf];
        warnings.push(
            `ignoring /memory/${leaf} from project tier; the user config turned it off, and a project may only turn it off`,
        );
    }
    return warnings;
}

/**
 * A project may turn the compression of older text off and not on, and raise the length from which on a text is shortened
 * and not lower it, since the compression rewrites what the user said and loses words of it. A leaf of its
 * `terse_text_compression` that asks for more goes. So does a length that the schema refuses, whose default can be below
 * the user's own. Returns one warning for each.
 */
export function constrainProjectTextCompression(args: {
    projectRaw: Record<string, unknown>;
    trustedBaseConfig: { terse_text_compression: { enabled: boolean; min_chars: number } };
}): string[] {
    const block = args.projectRaw.terse_text_compression;
    if (!isPlainObject(block)) return [];
    const own = args.trustedBaseConfig.terse_text_compression;
    const kept: Record<string, unknown> = { ...block };
    const warnings: string[] = [];
    const ignore = (leaf: string, why: string): void => {
        delete kept[leaf];
        warnings.push(`ignoring /terse_text_compression/${leaf} from project tier; ${why}`);
    };
    if (!own.enabled && "enabled" in kept && kept.enabled !== false)
        ignore(
            "enabled",
            "the user config does not turn it on, and a project may only turn it off",
        );
    const length = kept.min_chars;
    const raises =
        typeof length === "number" &&
        Number.isInteger(length) &&
        length >= own.min_chars &&
        length <= MAX_TEXT_COMPRESSION_MIN_CHARS;
    if ("min_chars" in kept && !raises)
        ignore(
            "min_chars",
            `a project may only raise it, to ${MAX_TEXT_COMPRESSION_MIN_CHARS} at most`,
        );
    args.projectRaw.terse_text_compression = kept;
    return warnings;
}

/** A decoded config tier, the name a restored-switch warning gives it, and the path of the file that `raw` was read from. */
export interface MemoryOptOutTier {
    tier: "user" | "project";
    raw: Record<string, unknown>;
    /** The tier's file, for the warnings that name it. A parse on the way to a load leaves it out, and the load warns. */
    path?: string;
    /** Whether the tier's memory switches count as off: its file gives no object as it is written, or was not read. */
    unread?: boolean;
    /** The file that gave no object, where `path` is that of the `eidnara.json` beside it, whose values `raw` holds. */
    unreadPath?: string;
    /** Whether {@link noesAlone} wrote its `false` at `memory.auto_capture` in the place of a value of a wrong form. */
    isCaptureMisread?: boolean;
}

/**
 * A file that turns memory, or capture alone, off. `shownPath` is for a text alone: `shownFilePath` has escaped and
 * clipped it. An `unread` one gave no object, so it is no `false` that anybody wrote.
 */
export type MemoryOffSource = Readonly<{
    tier: MemoryOptOutTier["tier"];
    shownPath: string;
    unread?: true;
}>;

/** What a plugin's load adds to its configuration: the files with a no to memory, and those with one to capture. No file sets it. */
export interface LoadedOffSources {
    memoryOffSources?: readonly MemoryOffSource[];
    captureOffSources?: readonly MemoryOffSource[];
    /** Whether the user's own file says no to capture, in any form and at any switch that the daemon takes for one. */
    isOffByUser?: true;
}

export function loadedOffSources(tiers: readonly MemoryOptOutTier[]): LoadedOffSources {
    const isOffByUser = tiers.some(({ tier, raw, unread }) => {
        const keys = PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES;
        const says = [raw.enabled, ...keys.map((key) => memorySwitchIn(raw, key))];
        return tier === "user" && (unread || says.some((it) => it !== undefined && it !== true));
    });
    // A no in a wrong form names no file, so it holds until a new start, also beside a written one.
    const isMisread = tiers.some((tier) => tier.isCaptureMisread);
    return {
        memoryOffSources: memoryOffSources(tiers),
        captureOffSources: isMisread ? undefined : memoryOffSources(tiers, "auto_capture"),
        ...(isOffByUser && { isOffByUser }),
    };
}

/**
 * The files among `tiers` that hold a `false` at `memory.<key>`, as the load read them, and those that gave no object;
 * `undefined` where it can name no file, which says nothing of whether the switch is on. It reads the raw tiers, since the
 * merged value names no file.
 */
export function memoryOffSources(
    tiers: readonly MemoryOptOutTier[],
    key: (typeof PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES)[number] = "enabled",
): MemoryOffSource[] | undefined {
    const sources = tiers.flatMap(({ tier, raw, path, unread, unreadPath }): MemoryOffSource[] => {
        // An `eidnara.json` beside an unread file counts for nothing once that one can be read.
        const named = unread ? (unreadPath ?? path) : path;
        if (named === undefined) return [];
        const shownPath = shownFilePath(named);
        if (unread) return [{ tier, shownPath, unread }];
        return memorySwitchIn(raw, key) === false ? [{ tier, shownPath }] : [];
    });
    return sources.length > 0 ? sources : undefined;
}

/**
 * The tier as its file was read, so it is taken ahead of the sanitizers, which delete from `config` and from its `memory`
 * and no deeper.
 */
export function memoryOptOutTier(
    tier: MemoryOptOutTier["tier"],
    loaded: {
        path: string;
        unread?: boolean;
        unreadPath?: string;
        isCaptureMisread?: boolean;
        config: Record<string, unknown>;
    },
    outcome: LoadOutcome,
): MemoryOptOutTier {
    const { path, unreadPath, isCaptureMisread, config } = loaded;
    const unread =
        loaded.unread ||
        outcome === "project-file-parse-error" ||
        outcome === "project-file-io-error";
    const memory = isPlainObject(config.memory) ? { ...config.memory } : config.memory;
    const raw = { enabled: config.enabled, memory };
    return { tier, raw, path, unread, unreadPath, isCaptureMisread };
}

/**
 * What a tier says of the switch `memory.<key>`, or `undefined` where it leaves the switch out. `misread` stands for a
 * value that is no boolean and for a block on the way that is no object. It counts as `false`, as in the daemon
 * (`switch_at` in `crates/daemon/src/config.rs`).
 */
export function memorySwitchIn(
    raw: Record<string, unknown>,
    key: MemorySwitch,
): boolean | "misread" | undefined {
    let value: unknown = raw;
    for (const name of ["memory", ...key.split(".")]) {
        if (!isPlainObject(value)) return "misread";
        value = value[name];
        if (value === undefined) return undefined;
    }
    return typeof value === "boolean" ? value : "misread";
}

/**
 * The switches of memory that `config` turns off in another spelling or place than the schema's, as the daemon hears them
 * (`switch_keys` in `crates/daemon/src/config.rs`). The product's own `enabled` at the top is none for a plugin.
 */
function misspelledNoes(config: Record<string, unknown>): MemorySwitch[] {
    const isEnabled = (name: string) => /^enabled?$/i.test(name);
    return Object.entries(config).flatMap(([key, value]): MemorySwitch[] => {
        if (/^memory$/i.test(key)) {
            const isOff = ([name, it]: [string, unknown]) => isEnabled(name) && it !== true;
            return !isPlainObject(value) || Object.entries(value).some(isOff) ? ["enabled"] : [];
        }
        if (value === true || key === "enabled") return [];
        if (isEnabled(key.replace(/^memory\./i, ""))) return ["enabled"];
        return PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES.filter((leaf) => key === `memory.${leaf}`);
    });
}

/** A project's word against the shortening of older text: its `false`, and a length, which counts where it is higher. */
function compressionVeto({ terse_text_compression: block }: Record<string, unknown>) {
    const { enabled, min_chars } = isPlainObject(block) ? block : {};
    const veto = {
        ...(enabled === false && { enabled }),
        ...(min_chars !== undefined && { min_chars }),
    };
    return { terse_text_compression: veto };
}

/**
 * The one list of what counts of a file whose every other word does not: its noes to the switches of memory, in any form
 * and spelling that the daemon takes for one and each as a literal `false`, and its word against the shortening of older
 * text. `loaded` is a project's file, or that of a session's own folder.
 */
export function noesAlone(
    loaded: Parameters<typeof memoryOptOutTier>[1],
    outcome: LoadOutcome,
): MemoryOptOutTier {
    const tier = memoryOptOutTier("project", loaded, outcome);
    const misspelled = misspelledNoes(loaded.config);
    const isOff = (key: MemorySwitch) =>
        misspelled.includes(key) ||
        [false, "misread"].includes(memorySwitchIn(tier.raw, key) ?? true);
    const memory: Record<string, unknown> = {};
    for (const key of PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES) if (isOff(key)) memory[key] = false;
    if (isOff("auto_search.enabled")) memory.auto_search = { enabled: false };
    const raw = {
        ...(Object.keys(memory).length > 0 && { memory }),
        ...compressionVeto(loaded.config),
    };
    const says = [memorySwitchIn(tier.raw, "auto_capture"), loaded.config["memory.auto_capture"]];
    const isMisread = says.some((it) => !["undefined", "boolean"].includes(typeof it));
    return { ...tier, raw, isCaptureMisread: tier.isCaptureMisread || isMisread };
}

/**
 * Whether an entry of the file system is the user's and no other account can write it, by its owner and its mode. What root
 * owns is not the user's. The sticky bit excuses nothing, since it lets others put a file beside one's own.
 * `is_users_alone` in `crates/daemon/src/config.rs` is the same rule, and `users-own-vectors.json` holds the cases of both.
 */
export function isUsersAlone(
    { mode, uid, gid }: { mode: number; uid: number; gid: number },
    user: { uid: number | undefined; gid: number | undefined },
): boolean {
    return uid === user.uid && !othersCanRename({ mode: mode & 0o777, gid }, user, false);
}

/**
 * Whether another account than the process's owns what stands at `path`, or nobody can tell. The path is folded as a
 * loader folds that of the file below it.
 */
export function isOfAnother(path: string): boolean {
    try {
        return statSync(resolve(path)).uid !== process.geteuid?.();
    } catch {
        return true;
    }
}

/**
 * Whether the project's `file`, its `.eidnara` directory and the root above are each the user's alone. A failed look says no.
 * The file is asked as it was `opened` for the read, since a save can put another one in its place behind that.
 */
function isProjectUsersAlone(file: string, opened?: Stats): boolean {
    const user = { uid: process.geteuid?.(), gid: process.getegid?.() };
    try {
        const above = [dirname(dirname(file)), dirname(file)].map((path) => statSync(path));
        return [...above, opened ?? statSync(file)].every((it) => isUsersAlone(it, user));
    } catch {
        return false;
    }
}

/**
 * What a loader goes on with of the project's file, which it read as `loaded` with that `outcome`. Of a file that another
 * account can write, or put in its place, the noes to memory and the word against the shortening of older text count. The
 * rest is neither merged nor judged, and a key that no schema holds refuses nothing. `onlyNoes` is then the one warning on
 * it, in place of the load's own; a file that gives no object keeps those, which say why memory is off. Where the daemon
 * can read the file it withdraws no fold authority; where it cannot (`isUnreadByDaemon`), the refusal stands.
 */
export function whatCountsOfProject<
    T extends Parameters<typeof memoryOptOutTier>[1] &
        ConfigKeySource & {
            warnings: string[];
            authorityRejections: string[];
            isUnreadByDaemon?: boolean;
            opened?: Stats;
            onlyNoes?: string;
        },
>(loaded: T, outcome: LoadOutcome): T {
    const { path, config } = loaded;
    if (isProjectUsersAlone(path, loaded.opened)) return loaded;
    const { raw, unread, isCaptureMisread } = noesAlone(loaded, outcome);
    dropRemovedConfigKeys(config);
    const groups = unread ? [] : unknownConfigKeyGroups(parseEidnaraConfig(config));
    // The names are looked up in the text, which a file that gave no object can hold too deeply nested for a parse.
    const { keys, total } = shownUnknownKeys(groups, unread ? undefined : loaded);
    const more = total > keys.length ? ` and ${total - keys.length} more` : "";
    const unknown =
        keys.length > 0 ? ` Eidnara does not know "${keys.join('", "')}"${more} in it.` : "";
    const told = `${shownFilePath(path)} can only turn a memory switch, the review or the shortening of older text off: ${shownFilePath(dirname(dirname(path)))}, its .eidnara directory or the file is not yours alone.${unknown}`;
    return {
        ...loaded,
        isCaptureMisread,
        // A name and a switch of the product's that stand there are told, and never heard.
        config: {
            ...raw,
            ...("principal" in config && { principal: config.principal }),
            ...("enabled" in config && { enabled: config.enabled }),
        },
        warnings: unread ? loaded.warnings : [],
        authorityRejections: loaded.isUnreadByDaemon ? loaded.authorityRejections : [],
        onlyNoes: unread ? undefined : told,
    };
}

/**
 * `config` takes each tier's no to a memory switch: its `false`, a form that `memorySwitchIn` cannot read, and a file
 * that gives no object, which is a no to all of them. A no to one of `PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES` holds from
 * either tier; of `auto_search.enabled`, which a project may turn on again, the last tier that says anything decides,
 * also over what a schema recovery made of it. So `tiers` stand in the order of the merge, the user's first.
 * One warning for each `false` that a schema recovery had replaced names the tiers it counts from, one for each wrong form
 * names the key and the file, and one for each file that gives no object names the file. The user tier's literal `false` of `enabled`, which no project may set, is kept as well.
 */
export function keepMemorySwitchOptOuts(
    config: Pick<EidnaraConfig, "enabled" | "memory">,
    tiers: readonly MemoryOptOutTier[],
): string[] {
    const warnings: string[] = [];
    if (config.enabled && tiers.some(({ tier, raw }) => tier === "user" && raw.enabled === false)) {
        config.enabled = false;
        warnings.push("Config recovery kept enabled false, as the user config sets it to false.");
    }
    const settle = (key: MemorySwitch, value = true, { lastDecides = false } = {}): boolean => {
        // What stands beside an unread file is not told of as its own.
        const said = tiers
            .map((tier) => ({
                ...tier,
                says: tier.unread ? ("unread" as const) : memorySwitchIn(tier.raw, key),
            }))
            .filter(({ says }) => says !== undefined);
        for (const { tier, raw, path, says } of said) {
            // A `memory` that is no object is told of once.
            const isTold = key === "enabled" || isPlainObject(raw.memory);
            if (says === "misread" && path !== undefined && isTold)
                warnings.push(
                    `${shownFilePath(path)}: memory.${key} is no boolean, so the ${tier} config counts as setting it to false.`,
                );
        }
        const noes = (lastDecides ? said.slice(-1) : said).filter(({ says }) => says !== true);
        const sources = noes.filter(({ says }) => says === false).map(({ tier }) => tier);
        if (value && sources.length > 0) {
            const holders =
                sources.length === 1
                    ? `the ${sources[0]} config sets`
                    : `the ${sources.join(" and ")} configs set`;
            warnings.push(
                `Config recovery kept memory.${key} false because ${holders} it to false.`,
            );
        }
        return (value || (lastDecides && said.length > 0)) && noes.length === 0;
    };
    const { memory } = config;
    for (const leaf of PROJECT_TURN_OFF_ONLY_MEMORY_SWITCHES)
        memory[leaf] = settle(leaf, memory[leaf]);
    // The schema gives one `auto_search` object to every load that names none, so it is replaced and not written to.
    const enabled = settle("auto_search.enabled", memory.auto_search.enabled, {
        lastDecides: true,
    });
    memory.auto_search = { ...memory.auto_search, enabled };
    for (const { path, unreadPath } of tiers.filter(({ unread }) => unread))
        warnings.push(
            `${shownFilePath(unreadPath ?? path ?? "")} gives no JSON object and may turn memory off, so memory is off.`,
        );
    return warnings;
}

type TierText = ConfigKeySource & { config: Record<string, unknown>; opened?: Stats };

/** Reads the `eidnara.json` beside an `eidnara.jsonc` at `path`. It is the tier's file where the other went between the look and the open. */
export function loadBeside<T>(path: string, load: (beside: string) => T | null): T | null {
    return path.endsWith(".jsonc") ? load(path.slice(0, -1)) : null;
}

/**
 * What a tier keeps where the read of its `eidnara.jsonc` fails, of the `eidnara.json` that stands beside it: each
 * literal `false` of `enabled` and below `memory`, and the user's whole `pi` and `system_prompt_injection`, so that
 * neither a plugin nor a project turns on or widens what that file turns off or restricts. A `context_researcher` that
 * the user's file sets up in any way stays off. The switches that `keepMemorySwitchOptOuts` settles are all off
 * for the file that cannot be read, whatever this one says. A file with an unknown key comes back whole, and the loader's check of the keys refuses
 * it. The tier's path is then that of the `eidnara.json`, so that a text on a value names the file that holds it.
 */
export function optOutsBeside(beside: TierText | null): Partial<TierText> {
    if (!beside) return {};
    const { path, writtenText, config, opened } = beside;
    dropRemovedConfigKeys(config);
    if (unknownConfigKeyGroups(parseEidnaraConfig(config)).length > 0)
        return { path, writtenText, config, opened };
    const { enabled, memory } = config;
    // An object goes too where it holds no `false` or stands in a switch's place, since it would lie over the other tier's value.
    const isBlock = (key: string, value: unknown) =>
        isPlainObject(value) && Object.keys(value).length > 0 && !/^(enabled|auto_[pc])/.test(key);
    const kept = (key: string, value: unknown) =>
        value === false || isBlock(key, value) ? value : undefined;
    const off = JSON.parse(JSON.stringify({ enabled, memory }), kept) ?? {};
    // Tokens are replaced in the user's tier alone.
    for (const key of ["context_researcher", "pi", "system_prompt_injection"])
        if (beside.tokensSubstituted && Object.hasOwn(config, key)) off[key] = config[key];
    // The file that cannot be read may turn the agent off, and a block without `disable` runs on the host's model.
    if (off.context_researcher !== undefined) off.context_researcher = { disable: true };
    return { path, config: off, opened };
}

/**
 * The merged threshold is always rewritten from the trusted value plus any project raises, so
 * `mergedRaw` never carries a project value the sanitizer did not recognize.
 */
export function constrainProjectThresholdOverrides(args: {
    mergedRaw: Record<string, unknown>;
    projectRaw: Record<string, unknown>;
    trustedBaseConfig: {
        execute_threshold_percentage?: unknown;
        execute_threshold_tokens?: unknown;
    };
}): string[] {
    const warnings: string[] = [];
    const basePercentage = normalizeTrustedPercentageThresholds(
        args.trustedBaseConfig.execute_threshold_percentage,
    );
    const baseTokens = normalizeTrustedTokenThresholds(
        args.trustedBaseConfig.execute_threshold_tokens,
    );

    if ("execute_threshold_percentage" in args.projectRaw) {
        const projectValue = args.projectRaw.execute_threshold_percentage;
        const constrained = clonePercentageThresholds(basePercentage);

        if (isValidPercentageThreshold(projectValue)) {
            constrained.defaultValue = Math.max(basePercentage.defaultValue, projectValue);
            for (const [modelKey, threshold] of basePercentage.overrides) {
                constrained.overrides.set(modelKey, Math.max(threshold, projectValue));
            }
            if (percentageThresholdsEqual(constrained, basePercentage)) {
                warnings.push(
                    makeProjectThresholdWarning(
                        "execute_threshold_percentage",
                        PERCENTAGE_THRESHOLD_REASON,
                    ),
                );
            }
        } else if (isPlainObject(projectValue)) {
            if ("default" in projectValue) {
                if (!isValidPercentageThreshold(projectValue.default)) {
                    warnings.push(
                        makeProjectThresholdWarning(
                            "execute_threshold_percentage.default",
                            INVALID_THRESHOLD_REASON,
                        ),
                    );
                } else if (projectValue.default > basePercentage.defaultValue) {
                    constrained.defaultValue = projectValue.default;
                } else {
                    warnings.push(
                        makeProjectThresholdWarning(
                            "execute_threshold_percentage.default",
                            PERCENTAGE_THRESHOLD_REASON,
                        ),
                    );
                }
            }

            for (const [modelKey, rawValue] of Object.entries(projectValue)) {
                if (modelKey === "default") continue;
                if (!isValidPercentageThreshold(rawValue)) {
                    warnings.push(
                        makeProjectThresholdWarning(
                            `execute_threshold_percentage.${modelKey}`,
                            INVALID_THRESHOLD_REASON,
                        ),
                    );
                    continue;
                }
                const baseValue = resolveTrustedThreshold(basePercentage, modelKey);
                if (rawValue > baseValue) {
                    constrained.overrides.set(modelKey, rawValue);
                } else {
                    warnings.push(
                        makeProjectThresholdWarning(
                            `execute_threshold_percentage.${modelKey}`,
                            PERCENTAGE_THRESHOLD_REASON,
                        ),
                    );
                }
            }
        } else {
            warnings.push(
                makeProjectThresholdWarning(
                    "execute_threshold_percentage",
                    INVALID_THRESHOLD_REASON,
                ),
            );
        }

        setMergedPercentageThreshold(args.mergedRaw, constrained);
    }

    if ("execute_threshold_tokens" in args.projectRaw) {
        const projectValue = args.projectRaw.execute_threshold_tokens;
        const constrained = cloneTokenThresholds(baseTokens);

        if (isPlainObject(projectValue)) {
            if ("default" in projectValue) {
                if (!isValidTokenThreshold(projectValue.default)) {
                    warnings.push(
                        makeProjectThresholdWarning(
                            "execute_threshold_tokens.default",
                            INVALID_THRESHOLD_REASON,
                        ),
                    );
                } else if (baseTokens.defaultValue === undefined) {
                    warnings.push(
                        makeProjectThresholdWarning(
                            "execute_threshold_tokens.default",
                            TOKEN_THRESHOLD_INTRODUCTION_REASON,
                        ),
                    );
                } else if (projectValue.default > baseTokens.defaultValue) {
                    constrained.defaultValue = projectValue.default;
                } else {
                    warnings.push(
                        makeProjectThresholdWarning(
                            "execute_threshold_tokens.default",
                            TOKEN_THRESHOLD_REASON,
                        ),
                    );
                }
            }

            for (const [modelKey, rawValue] of Object.entries(projectValue)) {
                if (modelKey === "default") continue;
                if (!isValidTokenThreshold(rawValue)) {
                    warnings.push(
                        makeProjectThresholdWarning(
                            `execute_threshold_tokens.${modelKey}`,
                            INVALID_THRESHOLD_REASON,
                        ),
                    );
                    continue;
                }
                const baseValue = resolveTrustedThreshold(baseTokens, modelKey);
                if (baseValue === undefined) {
                    warnings.push(
                        makeProjectThresholdWarning(
                            `execute_threshold_tokens.${modelKey}`,
                            TOKEN_THRESHOLD_INTRODUCTION_REASON,
                        ),
                    );
                    continue;
                }
                if (rawValue > baseValue) {
                    constrained.overrides.set(modelKey, rawValue);
                } else {
                    warnings.push(
                        makeProjectThresholdWarning(
                            `execute_threshold_tokens.${modelKey}`,
                            TOKEN_THRESHOLD_REASON,
                        ),
                    );
                }
            }
        } else {
            warnings.push(
                makeProjectThresholdWarning("execute_threshold_tokens", INVALID_THRESHOLD_REASON),
            );
        }

        setMergedTokenThreshold(args.mergedRaw, constrained);
    }

    return warnings;
}
