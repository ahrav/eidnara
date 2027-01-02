import { homedir } from "node:os";
import { z } from "zod";
import { isValidLanguageCode } from "../../agents/language-directive";
import { DEFAULT_PROTECTED_TAGS } from "../../features/context/defaults";
import { parseConfigJsonc } from "../../shared/jsonc-parser";
import { PROMPT_SURFACE_MODEL_KEY_PATTERN } from "../../shared/prompt-surface";
import { isRecord } from "../../shared/record-type-guard";
import { DISPLAY_UNSAFE } from "../../shared/shell-quote";
import { modelName } from "../model-name";
import type { SubstituteFailure } from "../variable";
import { AgentOverrideConfigSchema } from "./agent-overrides";

export const DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE = 65;
/** The project-config sanitizer shares these bounds so schema-valid project values cannot bypass its raise-only rule. */
export const MIN_EXECUTE_THRESHOLD_PERCENTAGE = 20;
export const MAX_EXECUTE_THRESHOLD_PERCENTAGE = 90;
export const MIN_EXECUTE_THRESHOLD_TOKENS = 5_000;
export const MAX_EXECUTE_THRESHOLD_TOKENS = 2_000_000;
/** The bounds of `retention.transient_tools`, for the schema and for the loaders' own reading of the list. */
export const MAX_TRANSIENT_TOOLS = 64;
export const MAX_TRANSIENT_TOOL_BYTES = 256;
/** The daemon counts a transient tool's name in bytes. Zod's `max` counts code points and stays for the generated schema. */
const fitsToolBytes = (name: string) => Buffer.byteLength(name) <= MAX_TRANSIENT_TOOL_BYTES;
/** The largest `terse_text_compression.min_chars`, for the schema and for what a project may raise it to. */
export const MAX_TEXT_COMPRESSION_MIN_CHARS = 10_000;
// The 95% emergency wall remains above the 90% execute-threshold cap.
export const EXECUTE_THRESHOLD_CAP_MESSAGE = `execute_threshold is capped at ${MAX_EXECUTE_THRESHOLD_PERCENTAGE}% for cache safety: output capacity is reserved from the usable context window, and the remaining ${100 - MAX_EXECUTE_THRESHOLD_PERCENTAGE}% absorbs mid-turn growth before the absolute 95% emergency wall. Use a value between ${MIN_EXECUTE_THRESHOLD_PERCENTAGE} and ${MAX_EXECUTE_THRESHOLD_PERCENTAGE}.`;
export const DEFAULT_HISTORY_SUMMARIZER_TIMEOUT_MS = 300_000;
/** Upper bound a session may configure for `memory.injection_budget_tokens`. */
export const MAX_MEMORY_INJECTION_BUDGET_TOKENS = 20_000;
export const DEFAULT_HISTORY_BUDGET_PERCENTAGE = 0.15;
const LANGUAGE_CODE_MESSAGE = 'language must be a 2-letter ISO 639-1 code (e.g. "tr", "es", "de")';
// `.regex(/\S/)` publishes as a JSON Schema `pattern`. `.trim().min(1)` publishes only
// `minLength: 1`, and a `.refine` on `trim().length` publishes nothing, so both let editors
// accept whitespace-only values the loader rejects.
const NON_BLANK_PATTERN = /\S/;
/**
 * What the daemon's `parse_cache_ttl` reads, but for a number alone below ten seconds: that is milliseconds there, and
 * whoever writes 5 or 300 has minutes or seconds in mind. A 0 is the same in each unit.
 */
const CACHE_TTL_PATTERN = /^\s*(?:\d+[smh]|0+|\d{5,}|[Nn][Ee][Vv][Ee][Rr])\s*$/;
/** The schema generator matches it by identity, since a file can hold a reference in the place of the time. */
export const CacheTtlSchema = z.string().regex(CACHE_TTL_PATTERN);
/** A toast that stands for less is one that nobody reads, and it counts as shown. */
const MIN_TOAST_DURATION_MS = 500;

// `model_reference` in `crates/daemon/src/config.rs` reads the same user-tier keys.
// `__fixtures__/memory-reviewer-model-parity.json` contains the parity cases.
const MEMORY_REVIEWER_MODEL_PATTERN =
    /^(?![\s\S]*\{(?:env|file):)\s*(?:[^\s/][^/]*\/[\s\S]*\S)?\s*$/;
const MemoryReviewerModelSchema = z.string().regex(MEMORY_REVIEWER_MODEL_PATTERN, {
    message:
        "Use a literal provider/model reference; {env:} and {file:} references are not supported.",
});

/** A reading work item names this model, so it meets the bounds the daemon applies to every
 * model a capture work item names: at most 512 UTF-8 bytes and no control character, read
 * without the whitespace around it and around its provider. */
export const StatementReadingModelSchema = MemoryReviewerModelSchema.refine(
    (value) => {
        const model = modelName(value);
        return Buffer.byteLength(model, "utf8") <= 512 && !/\p{Cc}/u.test(model);
    },
    { message: "Use a provider/model reference of at most 512 bytes without control characters." },
);

/** The schema generator matches `LanguageCodeSchema` by identity and publishes the codes `isValidLanguageCode` accepts as a `pattern`. */
export const LanguageCodeSchema = z
    .string()
    .regex(/^\s*[A-Za-z]{2}\s*$/, { message: LANGUAGE_CODE_MESSAGE, abort: true })
    .trim()
    .toLowerCase()
    .refine((s) => isValidLanguageCode(s), LANGUAGE_CODE_MESSAGE);

/** A name that `identity.principal` of `route.open` takes. The daemon counts its bytes. A token that nothing closes stands for no name. */
const PrincipalSchema = z
    .string()
    .min(1)
    .max(256)
    .regex(/^[^\0]*$/)
    .refine(
        (name) => Buffer.byteLength(name) <= 256 && !/\0|\{(?:env|file):/.test(name),
        "principal must be 1 to 256 bytes with no NUL",
    );

/** PiThinkingLevelSchema maps to Pi's `--thinking` CLI flag.
 * `off` disables reasoning; `minimal` through `max` increase reasoning depth.
 *  Pi-only — OpenCode uses `variant` in agent config instead. */
export const PiThinkingLevelSchema = z
    .enum(["off", "minimal", "low", "medium", "high", "xhigh", "max"])
    .optional();
export type PiThinkingLevel = z.infer<typeof PiThinkingLevelSchema>;

/** An absent allowlist preserves Pi's normal extension discovery behavior.
 * */
export const PiConfigSchema = z
    .strictObject({
        subagent_extensions: z
            .array(z.string().trim().regex(NON_BLANK_PATTERN))
            .optional()
            .describe(
                "User-only allowlist of Pi extensions for Eidnara subagent children. When set, children use --no-extensions and load only these entries (plus Eidnara's scoped child extension where applicable). Relative paths resolve from ~/.pi/agent, matching Pi's settings.json package location. Unset preserves normal Pi extension discovery.",
            ),
    })
    .optional();
export type PiConfig = NonNullable<z.infer<typeof PiConfigSchema>>;

/**
 * PromptSurfacePresetSchema routes the built-in prompt surface without changing guidance or tool registration.
 * Project config can choose preset routing; only user config can provide override text.
 */
export const PromptSurfacePresetSchema = z.enum(["full", "light"]);
export type { PromptSurfacePreset } from "../../shared/prompt-surface";

const PromptSurfaceModelKeySchema = z.string().regex(PROMPT_SURFACE_MODEL_KEY_PATTERN, {
    message:
        "Use a non-empty bare model key, provider/model key, or the literal provider/* wildcard; model IDs may contain additional slashes and matching is case-sensitive.",
});
// Harness-specific known-tool validation runs when a user override is applied.
const PromptSurfaceToolKeySchema = z.string().regex(NON_BLANK_PATTERN, {
    message: "tool description keys must not be empty or whitespace-only",
});

export const PromptSurfaceConfigSchema = z
    .strictObject({
        default: PromptSurfacePresetSchema.default("full").describe(
            'Fallback prompt-surface preset ("full" or "light").',
        ),
        models: z
            .record(PromptSurfaceModelKeySchema, PromptSurfacePresetSchema)
            .optional()
            .describe(
                "Literal per-model routing. Keys are bare model IDs, provider/model, or provider/*; matching is case-sensitive and preserves additional slashes in model IDs.",
            ),
        guidance_override_path: z
            .string()
            .regex(NON_BLANK_PATTERN, {
                message: "guidance_override_path must not be empty or whitespace-only",
            })
            .optional()
            .describe(
                "USER-LEVEL ONLY path to a complete primary guidance section. Relative paths resolve from the user config file.",
            ),
        tool_descriptions: z
            .record(
                PromptSurfaceToolKeySchema,
                z.string().regex(NON_BLANK_PATTERN, {
                    message: "tool description values must not be empty or whitespace-only",
                }),
            )
            .optional()
            .describe(
                "USER-LEVEL ONLY top-level description overrides keyed by eidnara_* tool ID; parameter schemas and descriptions are unchanged.",
            ),
    })
    .describe(
        "Prompt-surface preset routing. Project config may select default/models, while guidance_override_path and tool_descriptions are user-level only.",
    );
export type PromptSurfaceConfig = z.infer<typeof PromptSurfaceConfigSchema>;

export const ContextResearcherConfigSchema = AgentOverrideConfigSchema.extend({
    timeout_ms: z
        .union([z.literal(0), z.number().min(1_000)])
        .default(30000)
        .describe(
            "Timeout for context_researcher calls in milliseconds (0 for no limit, or 1000 and more, default: 30000)",
        ),
    system_prompt: z.string().optional().describe("Custom system prompt for context_researcher"),
    thinking_level: PiThinkingLevelSchema.describe(
        "Pi only: explicit thinking level passed as --thinking <level> to Pi context_researcher subagent invocations. A reasoning model can need one (e.g. github-copilot/gpt-5.4), because Pi's default thinking-level resolution can pick a value the provider rejects. Valid: off | minimal | low | medium | high | xhigh | max",
    ),
    maxTokens: AgentOverrideConfigSchema.shape.maxTokens.describe(
        "Pi's context_researcher does not read it, and OpenCode is handed it as an agent setting.",
    ),
}).optional();
export type ContextResearcherConfig = NonNullable<z.infer<typeof ContextResearcherConfigSchema>>;

/** How the schema names a setting that is accepted so that a file with it still loads, and that nothing reads. `keys-without-effect.ts` lists them. */
export const WITHOUT_EFFECT = "Accepted without effect";

/** The daemon runs the history summarizer, so none of these settings of an OpenCode agent reaches it. */
const unreadAgentSetting = `${WITHOUT_EFFECT}: the Eidnara daemon runs the history summarizer and reads no such setting of an agent.`;
const agentSettings = AgentOverrideConfigSchema.shape;
const unreadDatabaseSetting = `${WITHOUT_EFFECT}: the Eidnara daemon sets up its databases itself.`;
const unreadStorageSetting = `${WITHOUT_EFFECT}: Eidnara keeps its directories and files private to their owner, and false loosens nothing.`;
const unreadCommitSetting = `${WITHOUT_EFFECT}: commits are not indexed, and eidnara_search finds none.`;

export const HistorySummarizerConfigSchema = AgentOverrideConfigSchema.extend({
    temperature: agentSettings.temperature.describe(
        `${WITHOUT_EFFECT}: the Eidnara daemon asks the summarizer's model for no temperature.`,
    ),
    top_p: agentSettings.top_p.describe(unreadAgentSetting),
    prompt: agentSettings.prompt.describe(unreadAgentSetting),
    tools: agentSettings.tools.describe(unreadAgentSetting),
    disable: agentSettings.disable.describe(
        "USER-LEVEL ONLY. true turns the history summarizer off, whatever models the other keys name: no history is folded, no memory is taken from new messages, and no memory is reviewed, also not by a model that memory.statement_reading or memory_reviewer names. To have the review alone, take the summarizer's models out in place of this key. The harness's own compaction may be off as well. Takes a literal true or false.",
    ),
    description: agentSettings.description.describe(unreadAgentSetting),
    mode: agentSettings.mode.describe(unreadAgentSetting),
    color: agentSettings.color.describe(unreadAgentSetting),
    maxSteps: agentSettings.maxSteps.describe(unreadAgentSetting),
    permission: agentSettings.permission.describe(unreadAgentSetting),
    maxTokens: agentSettings.maxTokens.describe(unreadAgentSetting),
    variant: agentSettings.variant.describe(unreadAgentSetting),
    module_model: z
        .string()
        .optional()
        .describe(
            "USER-LEVEL ONLY. Model the Eidnara daemon runs the history_summarizer with. When set to a non-blank literal model id, it and module_fallback_models replace model and fallback_models as the summarizer chain. {env:} and {file:} references are not supported in chain keys.",
        ),
    module_fallback_models: z
        .union([z.string(), z.array(z.string())])
        .optional()
        .describe(
            "USER-LEVEL ONLY. Fallback models for module_model, used only when module_model is set.",
        ),
    context_limit_tokens: z
        .number()
        .int()
        .positive()
        .optional()
        .describe(
            "USER-LEVEL ONLY. Context window, in tokens, the Eidnara daemon assumes for the history_summarizer model when sizing its chunks (default 128000).",
        ),
    thinking_level: PiThinkingLevelSchema.describe(unreadAgentSetting),
    disallowed_tools: z
        .array(z.enum(["*", "read", "aft_outline", "aft_zoom", "aft_search"]))
        .default([])
        .describe(unreadAgentSetting),
}).optional();
export type HistorySummarizerConfig = NonNullable<z.infer<typeof HistorySummarizerConfigSchema>>;

/** A path of a configuration file, with the home in the place of its `~`. */
export function expandConfigPath(value: string): string {
    const trimmed = value.trim();
    if (trimmed === "~") return homedir();
    if (trimmed.startsWith("~/")) return `${homedir()}/${trimmed.slice(2)}`;
    return trimmed;
}

export interface HostConnectionConfig {
    connection_file: string;
}

export interface ShadowEmbeddingConfig {
    enabled: boolean;
}

export interface EidnaraConfig {
    enabled: boolean;
    /** User-level setting that lets a session started exactly in the canonical home directory use a deterministic directory identity. */
    allow_home_project: boolean;
    /** Only user config can set the output language for generated Eidnara prose. */
    language?: string;
    /** Only user config can name the person whose sessions these are. */
    principal?: string;
    history_summarizer?: HistorySummarizerConfig;
    cache_ttl: string | { default: string; [modelKey: string]: string };
    /** The preset routes guidance and provider-visible prompt surfaces. */
    prompt_surface: PromptSurfaceConfig;
    /** Only user config can override output-token reservation; 0 disables reservation. */
    output_reserve?: number | { default: number; [modelKey: string]: number };
    /** Only user config can provide model metadata. */
    models?: { window_overlay_path?: string };
    /* */
    toast_duration_ms?: number;
    execute_threshold_percentage: number | { default: number; [modelKey: string]: number };
    /**
     * `execute_threshold_tokens` overrides `execute_threshold_percentage` for models with a model-specific or default token threshold.
     * These thresholds support hard caps matching provider input limits; Eidnara clamps values above 90% × `context_limit` and warns. */
    execute_threshold_tokens?: { default?: number; [modelKey: string]: number | undefined };
    protected_tags: number;
    clear_reasoning_age: number;
    history_budget_percentage: number;
    history_summarizer_timeout_ms: number;
    commit_cluster_trigger: {
        enabled: boolean;
        min_clusters: number;
    };
    /** These settings have no effect; see `keys-without-effect.ts`. */
    sqlite: {
        cache_size_mb: number;
        mmap_size_mb: number;
    };
    /** This setting has no effect; see `keys-without-effect.ts`. */
    storage: {
        enforce_private_permissions: boolean;
    };
    /**
     * These opt-outs apply to the `experimental.chat.system.transform` hook, not to blocks in messages.
     * OpenCode's hidden title and summary agents get no guidance by a separate code path. The compaction agent of
     * OpenCode 1.19.6 gets none in a session that is known as a subagent's; the user's own compaction has it.
     */
    system_prompt_injection: {
        /** When false, Eidnara adds no guidance to any system prompt. */
        enabled: boolean;
        /** A nonempty signature in this call's own system prompt suppresses its guidance. */
        skip_signatures: string[];
    };
    /** Eidnara injects elapsed-time markers between user messages and date ranges on history_segments.
     * Default: true. */
    temporal_awareness: boolean;
    /** When true, Eidnara retains child sessions spawned for history_summarizer, memory_classifier, context_researcher, and memory migration; retained sessions accumulate until manually cleared. Default: false.
     * */
    keep_subagents: boolean;
    /** This setting has no effect; see `keys-without-effect.ts`. */
    fail_closed_blocking: boolean;
    /**
     * When `compaction.enabled` is false, Eidnara stops managing the context window.
     * When `compaction.enabled` is false, Eidnara retains only its knowledge layer.
     * When `compaction.enabled` is false, the harness's native compaction, or no compaction, manages the context window.
     * Only user configuration can set `compaction.enabled`; Eidnara strips project-tier values.
     * `compaction.enabled` resolves at boot; changing it requires a process restart.
     */
    compaction: {
        enabled: boolean;
        /** Whether the agent keeps `eidnara_reduce` where Eidnara makes no summary. Only user configuration can set it. */
        edits: boolean;
    };
    /** Eidnara exposes its OpenCode-parity `todowrite` surface only on Pi. */
    todowrite: {
        enabled: boolean;
        overlay: boolean;
    };
    /** Only Pi exposes child-process extension controls. */
    pi?: PiConfig;
    /** `smart_drops` reclaims tool output that later calls supersede in addition to normal age-based auto-drop.
     * `smart_drops` drops superseded `todowrite`, `eidnara_reduce`, and `meta` outputs.
     * `smart_drops` replaces older edits to the same file with a marker.
     * The replacement marker retains only `filePath`; `smart_drops` runs only during a message-rewriting transform pass.
     * Because `smart_drops` runs only during a message-rewriting transform pass, it never independently causes a prompt-cache miss.
     * When `smart_drops` is false, the messages sent to the model are byte-identical.
     * `smart_drops` is disabled by default.
     * */
    smart_drops: boolean;
    /**
     * `terse_text_compression` applies age-tier compression to long user and assistant text parts.
     * `terse_text_compression` is opt-in and disabled by default.
     *
     * `terse_text_compression` runs only for primary sessions and never for subagents.
     * `terse_text_compression` groups eligible messages outside the protected tail into four age tiers by tag position.
     * The oldest eligible 20% uses `ultra` compression, and the next 20% uses `full` compression.
     * The next eligible 20% uses `lite` compression; the newest 40% remains untouched.
     * `terse_text_compression` rewrites the eligible text part in place.
     * `terse_text_compression` always compresses from `source_contents`.
     * Tier shifts produce the same output as applying the target depth directly to the original text.
     *
     */
    terse_text_compression: {
        enabled: boolean;
        /** Text parts shorter than `min_chars` are left untouched. */
        min_chars: number;
    };
    /** `host` provides user-only connection settings for the LocalEmbeddings daemon. */
    host?: HostConnectionConfig;
    /** This setting has no effect; see `keys-without-effect.ts`. */
    shadow_embedding?: ShadowEmbeddingConfig;
    /**
     * User-only consent to retain the exact bytes of message text and tool results as Kernel
     * source descriptors. The daemon reads this key itself; capture also requires
     * `memory.enabled`, and subagent sessions never capture. With `memory.auto_promote` and
     * `memory.auto_capture` it is also the consent under which the daemon writes failed-command
     * facts from Pi tool results, which later sessions find through `eidnara_search`. Such a
     * fact is a project memory fact: session deletion leaves it in place and it has no
     * retention deadline. Defaults to off.
     */
    source_capture?: { enabled: boolean };
    /**
     * User-only consent for the daemon to score settled source publications against the
     * project's live memory decisions and keep the overlaps as candidate rows. The daemon reads
     * this key itself. Defaults to off.
     */
    contradiction_candidates?: { enabled: boolean };
    /**
     * User-only list of the tools whose results Eidnara does not keep. The daemon reads and validates this key itself;
     * a project value is ignored.
     */
    retention?: { transient_tools?: string[] };
    /**
     * User-only consent for the daemon to run the attestation verifier's bounded background pass
     * over the project's live memory decisions. The daemon reads this key itself. Defaults to off.
     */
    verifier?: { enabled: boolean };
    /**
     * User-only consent for the daemon to review the project's memories with the configured
     * model, and what it does with each proposal. The daemon reads these keys itself. Defaults
     * to off.
     */
    memory_reviewer?: {
        enabled: boolean;
        model?: string;
        stage1_model?: string;
        apply: "propose" | "contest" | "apply";
        classifier?: string;
        review: "session" | "memory";
        excluded_projects?: string[];
    };
    /**
     * User-only list of repository documents the daemon reads for the prompt block and, when
     * `source_capture.enabled` is set, retains. The daemon reads and validates this key itself;
     * a project value is ignored.
     */
    project_docs?: { files?: string[] };
    memory: {
        enabled: boolean;
        injection_budget_tokens: number;
        auto_inject: { enabled: boolean };
        auto_promote: boolean;
        auto_capture?: boolean;
        /**
         * User-only switches of capture's statement reading. The daemon reads and validates these
         * keys itself; a project value is ignored.
         */
        statement_reading?: { enabled: boolean; model?: string; changes: boolean };
        /** User-only; the daemon reads this key itself. */
        pasted_text?: { enabled: boolean };
        retrieval_count_promotion_threshold: number;
        /** `auto_search` can append a compact hint to an eligible new user message that matches this session's own folded history, while Eidnara folds the session.
         * `auto_search` injects fragments rather than full content.
         * The hint's footer says that the agent may run `eidnara_search` to search project memory for the fragments' topic.
         * `auto_search` is enabled by default and operates independently of `memory.enabled`.
         * `auto_search` reads no stored memory and no commit, and finds nothing before the session's first fold.
         * */
        auto_search: {
            enabled: boolean;
            /** The top hit score must reach this threshold for the hint to fire. */
            score_threshold: number;
            /** `auto_search` skips user messages shorter than `min_prompt_chars`. */
            min_prompt_chars: number;
        };
        /** These settings have no effect; see `keys-without-effect.ts`. */
        git_commit_indexing: {
            enabled: boolean;
            since_days: number;
            max_commits: number;
        };
    };
    context_researcher?: ContextResearcherConfig;
}

/** What a list of directories with a wrong entry does to the review, with the place of that entry and not its text. */
const UNREAD_LIST = {
    error: ({ path = [] }: { path?: PropertyKey[] }) => {
        const at = path.at(-1);
        const wrong = typeof at === "number" ? `entry ${at + 1} is right` : "it is a list";
        return `No project is reviewed until ${wrong}: each directory is absolute or from ~/, with no NUL, no white space at an end and no {env:} or {file:} reference.`;
    },
};

export const EidnaraConfigSchema = z
    .strictObject({
        $schema: z.string().optional(),
        disabled_hooks: z
            .array(z.string())
            .optional()
            .describe(`${WITHOUT_EFFECT}: Eidnara has no hook that an ID turns off.`),
        command: z
            .record(
                z.string(),
                z.strictObject({
                    template: z.string(),
                    description: z.string().optional(),
                    agent: z.string().optional(),
                    model: z.string().optional(),
                    subtask: z.boolean().optional(),
                }),
            )
            .optional(),
        enabled: z.boolean().default(true).describe("Enable Eidnara (default: true)"),
        allow_home_project: z
            .boolean()
            .default(false)
            .describe(
                "Allow Eidnara sessions launched from the exact canonical home directory. The home session uses its deterministic dir: identity so pre-gate memories reconnect. USER-LEVEL ONLY: project config is ignored. The home identity is excluded from registry seed exports, never resolves descendants by containment, and cannot join a workspace.",
            ),
        language: LanguageCodeSchema.optional().describe(
            "Output language for Eidnara's generated content and guidance, as a " +
                '2-letter ISO 639-1 code (e.g. "tr", "es", "de", "ja", "pt"). When set, the ' +
                "history_summarizer, memory_classifier, context_researcher, and the agent-guidance block instruct the model to " +
                "write its PROSE in this language while keeping all structural tokens (XML tags, " +
                "the five memory category names, code identifiers, file paths) in English. " +
                "USER-LEVEL ONLY (ignored in project config for security). Unset = today's " +
                "behavior (model mirrors the conversation; English scaffolding). Changing it " +
                "triggers one cache re-materialization; existing history_segments/memories keep their " +
                "original language until naturally rewritten.",
        ),
        principal: PrincipalSchema.optional().describe(
            "Your name for the statements captured from your sessions, 1 to 256 bytes. Eidnara keeps them under this " +
                "name and serves them to sessions of the same project that set the same one. It is no password. " +
                "USER-LEVEL ONLY: project config is ignored. Unset = captured statements belong to the project. " +
                "OpenCode reads this key each time its server starts Eidnara for a directory: restart the server after you change it.",
        ),
        history_summarizer: HistorySummarizerConfigSchema.describe(
            "The models of the history summarizer, which the Eidnara daemon runs, their context window, and disable, which turns it off. The other settings of this block are accepted without effect.",
        ),
        cache_ttl: z
            .union([
                CacheTtlSchema,
                z.strictObject({ default: CacheTtlSchema.default("5m") }).catchall(CacheTtlSchema),
            ])
            .default("5m")
            .describe(
                'Cache TTL: string (a whole number with s, m or h, e.g. "5m", "1h", "30s"; a number alone is milliseconds, from 10000 on; with 0 the cache counts as expired as soon as any time has passed) or per-model object ({ default: "5m", "model-id": "10m" }). {env:NAME} or {file:path} can stand for a time, which is checked when Eidnara loads the file. Only user configuration can set either shape; project values are ignored with a warning. Set to "never" for lanes kept warm by an external keepwarm proxy; this disables the idle-TTL heuristic so the plugin never initiates a rebuild based on elapsed time.',
            ),
        prompt_surface: PromptSurfaceConfigSchema.default({ default: "full" }).describe(
            "Prompt-surface presets: default is full; models use bare model IDs, provider/model, or provider/* routing keys. Guidance and tool-description overrides are user-level only. On OpenCode and Pi, per-model routing applies to the guidance block only: tool descriptions are registered once per process, so they follow the default preset (a v1 plugin-surface limitation; per-model tool descriptions are planned for the OpenCode v2 plugin API once the SDK stabilizes).",
        ),
        output_reserve: z
            .union([
                z.number().min(0),
                z.strictObject({ default: z.number().min(0) }).catchall(z.number().min(0)),
            ])
            .optional()
            .describe(
                'User-only output-token reservation override. Number or per-model object ({ default: 16384, "provider/model": 8192 }); 0 disables reservation. Takes precedence over every derived source: an explicit value here always wins against catalog output limits, provider window-geometry facts, and the 25%-of-context fallback (usable window = context window minus this reserve). When unset, Eidnara reserves the catalog output limit (capped at 25% of context) for shared-window providers and keeps proven separate-quota Google/Gemini windows unchanged.',
            ),
        models: z
            .strictObject({
                window_overlay_path: z.string().trim().regex(NON_BLANK_PATTERN).optional(),
            })
            .optional()
            .describe(
                "User-only Fusiform window-overlay settings. The path defaults to <dataDir>/fusiform/window-overlay.json.",
            ),
        toast_duration_ms: z
            .union([z.literal(0), z.number().min(MIN_TOAST_DURATION_MS).max(60_000)])
            .default(5_000)
            .describe(
                "TUI toast lifetime in milliseconds for Eidnara notifications. Set to 0 to disable the toasts that use this lifetime; a notification that carries its own duration and the startup configuration diagnostic still appear (0, or 500 to 60000, default: 5000)",
            ),
        execute_threshold_percentage: z
            .union([
                z
                    .number()
                    .min(MIN_EXECUTE_THRESHOLD_PERCENTAGE)
                    .max(MAX_EXECUTE_THRESHOLD_PERCENTAGE, EXECUTE_THRESHOLD_CAP_MESSAGE),
                z
                    .strictObject({
                        // Optional so a per-model map without `default` validates; the transform
                        // fills `DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE`.
                        default: z
                            .number()
                            .min(MIN_EXECUTE_THRESHOLD_PERCENTAGE)
                            .max(MAX_EXECUTE_THRESHOLD_PERCENTAGE, EXECUTE_THRESHOLD_CAP_MESSAGE)
                            .optional(),
                    })
                    .catchall(
                        z
                            .number()
                            .min(MIN_EXECUTE_THRESHOLD_PERCENTAGE)
                            .max(MAX_EXECUTE_THRESHOLD_PERCENTAGE, EXECUTE_THRESHOLD_CAP_MESSAGE),
                    ),
            ])
            .default(DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE)
            .describe(
                'Context percentage that forces queued operations to execute. Number or per-model object ({ default: 65, "provider/model": 45 }); `default` falls back to DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE when omitted. Values above 90 are rejected because the runtime caps at 90% of the output-reserved safe window (MAX_EXECUTE_THRESHOLD). Default: DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE',
            ),
        execute_threshold_tokens: z
            .strictObject({
                default: z
                    .number()
                    .min(MIN_EXECUTE_THRESHOLD_TOKENS)
                    .max(MAX_EXECUTE_THRESHOLD_TOKENS)
                    .optional(),
            })
            .catchall(
                z.number().min(MIN_EXECUTE_THRESHOLD_TOKENS).max(MAX_EXECUTE_THRESHOLD_TOKENS),
            )
            .optional()
            .describe(
                "Absolute token thresholds per model. When matched, overrides execute_threshold_percentage for that model. Accepts `default` for all models or per-model keys. Values above 90% × context_limit are clamped with a warning log. Min 5_000, max 2_000_000.",
            ),
        protected_tags: z
            .number()
            .int()
            .min(1)
            .max(100)
            .optional()
            .describe(
                "Number of recent tags to protect from dropping (min: 1, max: 100, default: 20)",
            ),
        clear_reasoning_age: z
            .number()
            .int()
            .min(10)
            .default(50)
            .describe("Clear reasoning/thinking blocks older than N tags (default: 50)"),
        history_budget_percentage: z
            .number()
            .min(0.05)
            .max(0.5)
            .default(DEFAULT_HISTORY_BUDGET_PERCENTAGE)
            .describe(
                "Fraction of usable context (context_limit × execute_threshold) reserved for the session history block (default: 0.15)",
            ),
        history_summarizer_timeout_ms: z
            .number()
            .min(60_000)
            .default(DEFAULT_HISTORY_SUMMARIZER_TIMEOUT_MS)
            .describe(`${WITHOUT_EFFECT}: the Eidnara daemon sets the time of each call itself.`),
        commit_cluster_trigger: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(true)
                    .describe(`${WITHOUT_EFFECT}: the trigger is always on.`),
                min_clusters: z
                    .number()
                    .min(1)
                    .default(3)
                    .describe(`${WITHOUT_EFFECT}: the number is always 3.`),
            })
            .default({ enabled: true, min_clusters: 3 })
            .describe(
                `${WITHOUT_EFFECT}: the Eidnara daemon can begin a summary after three clusters of commits, whatever stands here.`,
            ),
        system_prompt_injection: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(true)
                    .describe(
                        "When false, Eidnara adds no guidance to any system prompt (default: true). It does not change the blocks in messages.",
                    ),
                skip_signatures: z
                    .array(z.string())
                    .default(["<!-- eidnara: skip -->"])
                    .describe(
                        "When this call's own system prompt contains one of these nonempty strings, Eidnara adds no guidance to it. Message blocks are unchanged. Put the default \"<!-- eidnara: skip -->\" in a custom agent's system prompt to opt that agent out of guidance.",
                    ),
            })
            .default({
                enabled: true,
                skip_signatures: ["<!-- eidnara: skip -->"],
            })
            .describe(
                "Controls only Eidnara's system-prompt guidance. It does not turn off message blocks such as <project-memory>. Use memory.auto_inject.enabled to switch automatic project-memory delivery off for every session. OpenCode's hidden title and summary agents get no guidance. OpenCode's compaction agent gets none in the session of a subagent; the compaction of your own session has it.",
            ),
        sqlite: z
            .strictObject({
                cache_size_mb: z
                    .number()
                    .min(2)
                    .max(2048)
                    .default(64)
                    .describe(unreadDatabaseSetting),
                mmap_size_mb: z
                    .number()
                    .min(0)
                    .max(8192)
                    .default(0)
                    .describe(unreadDatabaseSetting),
            })
            .default({ cache_size_mb: 64, mmap_size_mb: 0 })
            .describe(unreadDatabaseSetting),
        storage: z
            .strictObject({
                enforce_private_permissions: z
                    .boolean()
                    .default(true)
                    .describe(unreadStorageSetting),
            })
            .default({ enforce_private_permissions: true })
            .describe(unreadStorageSetting),
        host: z
            .strictObject({
                connection_file: z
                    .string()
                    .trim()
                    .regex(NON_BLANK_PATTERN)
                    .transform(expandConfigPath)
                    .describe("Path to the owner-only host connection file."),
            })
            .optional()
            .describe("User-only LocalEmbeddings daemon connection settings."),
        shadow_embedding: z
            .strictObject({
                enabled: z.boolean().default(false).describe(`${WITHOUT_EFFECT}.`),
            })
            .default({ enabled: false })
            .describe(`${WITHOUT_EFFECT}.`),
        source_capture: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(false)
                    .describe(
                        "User-only: retain the exact bytes of user message text, tool outputs, tool errors, and the configured repository documents a pass reads for its prompt block, as Kernel source descriptors for later authorized reading (default: false). Requires memory.enabled; subagent sessions never capture. With memory.auto_promote and memory.auto_capture it also lets the daemon write failed-command facts from Pi tool results, which later sessions find through eidnara_search; such a fact is a project memory fact, which session deletion leaves in place and which has no retention deadline. The results of a tool that retention.transient_tools names are left out, and so is the model's answer to them. Project values are ignored with a warning. A session that names its person is left out.",
                    ),
            })
            .default({ enabled: false })
            .describe(
                "User-only exact source capture of message text and tool results, and the consent for failed-command facts; neither reaches a tool that retention.transient_tools names.",
            ),
        retention: z
            .strictObject({
                transient_tools: z
                    .array(z.string().min(1).max(MAX_TRANSIENT_TOOL_BYTES).refine(fitsToolBytes))
                    .max(MAX_TRANSIENT_TOOLS)
                    .optional()
                    .describe(
                        "User-only: tools whose results Eidnara does not keep, each by the name the harness reports or by the beginning of one with a * behind it, at most 64 (default: []). No text and no digest of such a result, or of the model's first answer to a request that carried it, is stored, summarized or captured; the harness's own transcript still holds both. A session takes the list as it stands when it starts. A value that is no such list, or a user file that cannot be read, makes every tool's result transient. Project values are ignored with a warning.",
                    ),
            })
            .optional()
            .describe("User-only retention of tool results."),
        contradiction_candidates: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(false)
                    .describe(
                        "User-only: score each settled source publication against the project's live memory decisions and keep the lexical overlaps as derived candidate rows a reviewer can confirm with a dispute, and sweep rows that can no longer be served (default: false). Project values are ignored with a warning.",
                    ),
            })
            .default({ enabled: false })
            .describe("User-only write-time contradiction candidates."),
        verifier: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(false)
                    .describe(
                        "User-only: re-read the repository bytes a memory decision cites at its anchored commit, attest a decision whose bytes match and mark stale one whose bytes differ, in a bounded background pass (default: false). Project values are ignored with a warning.",
                    ),
            })
            .default({ enabled: false })
            .describe("User-only attestation verifier."),
        memory_reviewer: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(false)
                    .describe(
                        "User-only: review the project's memories with the configured models, through the host's model execution, as memory_reviewer.review says: by default the review model reads each session that ended beside the statements the project delivers and marks the statements a later user message changed; with review memory the daemon selects a memory when later messages may have changed it, asks a small model whether they did, and for a memory that model flags asks the review model for a cited proposal to retain, revise, or retire it (default: false). Also turns on source_capture and contradiction_candidates, whose rows a review reads. history_summarizer.disable turns it off. Project values are ignored with a warning; excluded_projects beside it keeps a project out. A session that names its person is left out.",
                    ),
                model: MemoryReviewerModelSchema.optional().describe(
                    "User-only: the provider/model every review request names (each session review request under review session, each proposal request under review memory or apply propose), as a literal; {env:} and {file:} references are not supported. Absent, reviews use the history summarizer's model.",
                ),
                stage1_model: MemoryReviewerModelSchema.optional().describe(
                    "User-only: the provider/model of the small chat model that decides stage 1 of each review, whether later messages may have changed the memory, as a literal; {env:} and {file:} references are not supported. A small, fast model of the provider you already use is the intended value, for example the current Claude Haiku. Absent, a Claude review model whose id names its tier after claude- gives the Haiku of the same provider and version (amazon-bedrock/global.anthropic.claude-opus-5-5 gives amazon-bedrock/global.anthropic.claude-haiku-5-5), and any other review model answers stage 1 itself. If the derived model fails its first request, stage 1 uses the review model until the daemon restarts.",
                ),
                apply: z
                    .enum(["propose", "contest", "apply"])
                    .default("contest")
                    .describe(
                        "User-only: what the daemon does with a change proposal that stage 1 flagged, that states low uncertainty, and that cites a later message. contest marks a replaced memory as disputed, which moves it from automatic delivery to explicit search and can be undone; apply retires or revises it; propose leaves every proposal for review.accept, and keeps the per-memory review whatever memory_reviewer.review says. In contest and apply, a user statement that a later statement replaces in part stays delivered and its line names the later statement, and a session review writes its changes as memory_reviewer.review describes. A literal mode only: a value holding an {env:} or {file:} reference is ignored with a warning and the default stands (default: contest).",
                    ),
                classifier: MemoryReviewerModelSchema.optional().describe(
                    "User-only: the provider/model of a typed classifier that decides stage 1 in place of the small chat model, for example typesafe/jev-latest, as a literal; {env:} and {file:} references are not supported. A harness that can call it answers the daemon's classifier work, which sends the memory and the messages under review to the classifier's provider. Absent, or on a harness that cannot call a classifier, the small chat model decides.",
                ),
                review: z
                    .enum(["session", "memory"])
                    .default("session")
                    .describe(
                        "User-only: what the switch reviews. session: once a session has ended (ten minutes after its last message, when a newer session starts, or when a host drains the reviewer at its end) the review model reads the session's user messages beside the statements the project delivers (at most 256 a pass) and names each statement a later message replaced, narrowed, made moot, or, for work in progress, ended. When the daemon's grounding and commit checks pass, a replaced or moot finding the model reads with high confidence as the user's own whole sentences, not ending at the message's cut, takes the old statement from automatic delivery to explicit search with what changed it (a replacement delivers the user's later sentence in its place); on work in progress such a finding, or an ended finding under the same conditions, ends the work; a narrowed finding, and any finding short of those conditions, leaves the statement delivered with its line marked contested. memory: each stored memory is reviewed one by one when later messages may have changed it, as stage 1 and the review model decide. apply propose keeps the memory review. A literal mode only: a value holding an {env:} or {file:} reference is ignored with a warning and the default stands (default: session).",
                    ),
                excluded_projects: z
                    .array(
                        z
                            .string(UNREAD_LIST)
                            .regex(
                                /^(?![\s\S]*\{(?:env|file):)(?:\/|~\/)(?:[^\0]*[^\0\s])?$/,
                                UNREAD_LIST,
                            ),
                        UNREAD_LIST,
                    )
                    .optional()
                    .describe(
                        "User-only: the directories whose projects no review reads while the others are reviewed, each absolute or from ~/, as it is written: with no NUL, no white space at an end and no {env:} or {file:} reference. A project is left out where its root, with links followed, is one of them or lies below one: neither its sessions nor its memories go to a review model, in open sessions as well, and the review turns neither source_capture nor contradiction_candidates on for a session that binds there from then on. With a value that is no list of such directories no project is reviewed.",
                    ),
            })
            .default({ enabled: false, apply: "contest", review: "session" })
            .describe("User-only model review of stored memories."),
        project_docs: z
            .strictObject({
                files: z
                    .array(z.string())
                    .optional()
                    .describe(
                        "User-only: the repository documents, as paths relative to the project root, that Eidnara reads for the prompt block and, when source_capture.enabled is set, retains as Kernel source descriptors (default: [\"ARCHITECTURE.md\", \"STRUCTURE.md\"]). At most 8 entries, each 1 to 512 bytes with no control character, of at most 16 '/'-separated components with no '.' or '..' component, no '.eidnara' or '.git' component in any letter case, and no leading '/'; an empty list reads no documents; a refused entry or a duplicate keeps the default. Each path resolves beneath the root without following a symlink. Project values are ignored with a warning.",
                    ),
            })
            .optional()
            .describe(
                "User-only repository documents Eidnara reads and, with source capture, retains.",
            ),
        temporal_awareness: z
            .boolean()
            .default(true)
            .describe(
                'Inject wall-clock gap markers (<!-- +Xm -->) between user messages where > 5 min elapsed since the previous message, and add compact date ranges to history_segment headings. Gives the agent a sense of session pacing and "how long ago" across multi-day sessions. Graduated from experimental.temporal_awareness; default: true (set false to opt out).',
            ),
        keep_subagents: z
            .boolean()
            .default(false)
            .describe(
                "Debug: keep the child sessions Eidnara spawns for its own subagents (history_summarizer, memory_classifier, context_researcher, memory-migration) instead of deleting them on success. Useful for short-term inspection/data collection — their full transcript (prompt, tool calls, token usage, output) stays in the host session store. Kept sessions accumulate until manually cleared; leave false for normal use. Requires a restart to take effect.",
            ),
        fail_closed_blocking: z
            .boolean()
            .default(true)
            .describe(
                `${WITHOUT_EFFECT}: no prompt is held back where Eidnara cannot open its store.`,
            ),
        compaction: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(true)
                    .describe(
                        "When false, Eidnara stops managing the context window and keeps its knowledge layer: memory and docs injection through additive m[0]/m[1], raw-message FTS indexing, memory_classifier, notes, eidnara_search, and eidnara_memory remain available. Eidnara's history_summarizer/history_segment preparation, tagging, markers, pruning, folding, drops, strips, splicing, synthetic context-management todos, temporal markers, nudges, and fail-closed blocking stop. fail_closed_blocking is inert: a transform failure passes the input messages through without blocking or cancelling. This setting does not enable native compaction: OpenCode's compaction.auto / compaction.prune or Pi's equivalent owns the window, or nothing does. Eidnara's compaction.enabled in eidnara.jsonc is distinct from OpenCode's compaction.auto / compaction.prune in opencode.jsonc; they are different files and different owners. On the first turn after disabling, a long session may trigger one native compaction cycle; Eidnara removes only its own marker boundary, leaves native boundaries and stored history_segments intact, and does no pre-trimming mitigation. Marker cleanup is lazy per session, so an unresumed session is cleaned when it is next resumed. If compaction is enabled again, run /eidnara-wrapup when the history_summarizer is runnable to catch up. OpenCode peer verification against v1.18.4 confirms native compaction covers child sessions: subagents receive additive memory/docs injection and no Eidnara reclaim in this mode, so keep subagent tasks small or leave compaction.enabled on for long subagent runs. This is boot-resolved and requires a process restart; project-tier compaction.enabled is stripped so a cloned repository cannot disable the user's setting. The sidebar reports raw usage as Context: <pct>% · native compaction or Context: <pct>% · no active compaction and does not show an Eidnara execute-threshold fill. /eidnara-wrapup, /eidnara-recomp, and /eidnara-flush refuse without context-management side effects. Raw content hidden by a native boundary before Eidnara's first pass is not retroactively indexed. With compaction.edits set to true, tagging and the agent's drops go on, and subagents receive no docs.",
                    ),
                edits: z
                    .boolean()
                    .default(false)
                    .describe(
                        "When true, the agent keeps eidnara_reduce in a session that Eidnara does not summarize (default: false). Read from the user's file alone.",
                    ),
            })
            .default({ enabled: true, edits: false })
            .describe(
                "Compaction-off mode gate. Default true (Eidnara manages the context window as today). Set compaction.enabled=false to keep the knowledge layer while letting native compaction (or nothing) own the window. Boot-resolved; requires a restart to change. A session that is open makes no new summary from the moment that the file says false.",
            ),
        todowrite: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(true)
                    .describe(
                        "Pi only: register Eidnara's todowrite task-list tool. Disable if you use your own todo extension. OpenCode ships its own built-in todowrite; this setting has no effect there.",
                    ),
                overlay: z
                    .boolean()
                    .default(true)
                    .describe(
                        "Pi only: show the persistent todo overlay above the editor while tasks are active.",
                    ),
            })
            .default({ enabled: true, overlay: true })
            .describe(
                "Pi-only todowrite tool and overlay controls. Pi registers tools and widgets at extension boot, so changing this after /cd requires /reload or restart.",
            ),
        pi: PiConfigSchema.describe(
            "Pi-only child-process extension controls. This setting is user-level only; project configuration cannot choose which extensions a user's subagent children load.",
        ),
        smart_drops: z
            .boolean()
            .default(false)
            .describe(
                "Content-aware reclaim of provably-superseded tool output, layered on the existing execute-pass auto-drop. When on: superseded todowrite (keep newest 1), spent eidnara_reduce (keep newest 3), and zero-value meta (bash_status, bash_kill, eidnara_note read/dismiss) outputs are dropped; older edits to a file are compressed to a filePath-preserving marker while the newest edit per file stays full. Only acts on passes already busting the cache, so it never originates a cache bust. Honors the protected-tag reserve. Experimental: opt-in, default off until cache stability is proven; when off the wire is byte-identical to the positional-only reclaim. Requires a restart.",
            ),
        terse_text_compression: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(false)
                    .describe(
                        "Apply deterministic terse_text_compression-style text compression to old conversation text. Active for primary sessions when enabled; never for subagents. Compresses user/assistant text in oldest-first tiers: ultra (oldest 20%), full, lite, untouched (newest 40%). A project value may only turn it off: a project true is ignored with a warning unless the user config turns it on.",
                    ),
                min_chars: z
                    .number()
                    .int()
                    .min(100)
                    .max(MAX_TEXT_COMPRESSION_MIN_CHARS)
                    .default(500)
                    .describe(
                        "Text parts shorter than this (characters) stay untouched. Min 100, max 10000. Default: 500. A project value may only raise it: a lower one is ignored with a warning.",
                    ),
            })
            .default({ enabled: false, min_chars: 500 })
            .describe(
                "Age-tier terse_text_compression compression for long user/assistant text parts. Active for primary sessions when enabled; never for subagents. Oldest 20% of eligible tags (outside protected tail) go to ultra, next 20% to full, next 20% to lite, newest 40% untouched. Graduated from experimental.terse_text_compression; opt-in, default off (lossy).",
            ),
        memory: z
            .strictObject({
                enabled: z
                    .boolean()
                    .default(true)
                    .describe(
                        "Enable cross-session memory (default: true). A project value may only turn it off: a project true over a user false is ignored with a warning. A false in the project file at the root of the innermost checkout that holds a session's directory holds for that session too.",
                    ),
                injection_budget_tokens: z
                    .number()
                    .min(500)
                    .max(MAX_MEMORY_INJECTION_BUDGET_TOKENS)
                    .default(4000)
                    .describe(
                        "Token budget for memory injection on session start (min: 500, max: 20000, default: 4000). Only user configuration can set this budget; project values are ignored with a warning.",
                    ),
                auto_inject: z
                    .strictObject({
                        enabled: z
                            .boolean()
                            .default(true)
                            .describe(
                                "User-only: compose the automatic <project-memory> block, which carries captured user statements from earlier sessions and other automatic project memories (default: true). While Eidnara manages the context window, an OpenCode subagent receives the <project-memory> block alone, chosen at its first request and again when a rule in it is withdrawn or the session moves to another project. System-prompt opt-outs do not suppress the block. Set false to keep memory on explicit eidnara_search only, from the next pass that builds the session's opening anew; capture and search are unchanged. Project values are ignored with a warning.",
                            ),
                    })
                    .default({ enabled: true })
                    .describe(
                        "Automatic memory injection into the cached prompt prefix. The daemon reads this key itself.",
                    ),
                auto_promote: z
                    .boolean()
                    .default(true)
                    .describe(
                        "Automatically promote eligible session facts into memory (default: true). Capture, and with it the named-file records of a Pi session, needs this switch on. A project value may only turn it off: a project true over a user false is ignored with a warning.",
                    ),
                auto_capture: z
                    .boolean()
                    .default(true)
                    .describe(
                        "Extract durable project facts from completed turns, compaction checkpoints, and session end using a zero-tool model call (default: true). A project value may only turn it off: a project true over a user false is ignored with a warning. Uses the configured history_summarizer model chain alone: while no chain is configured, captured text waits in the queue and no model reads it, and `eidnara setup` configures a chain. Source text is redacted before durable queueing; a whole-sentence quotation of a user message, and with memory.statement_reading.enabled a statement its reading names in text the user wrote, is admitted as the user's statement and reaches the <project-memory> block while memory.auto_inject.enabled holds; every other captured fact stays labeled model inference for explicit search. In a Pi session, while memory.enabled and memory.auto_promote also hold, the same switch lets the daemon record, with no model call, the paths of project files that a message of the user named and the agent then read or named in a command it ran; a <project-memory> block composed for a later session lists the paths whose files exist at that moment, while memory.auto_inject.enabled holds. With memory.enabled, memory.auto_promote, and source_capture.enabled it also gates the failed-command facts the daemon writes from Pi tool results with no model call; such a fact is a project memory fact, which session deletion leaves in place and which has no retention deadline. When a capture queue is drained, the same switch lets the daemon ask the chain's first model, in a zero-tool background call of up to 40 stored statements, whether a lasting statement among the project's newest is a standing rule or a remark about one piece of work; a <project-memory> block that is over memory.injection_budget_tokens tries the remarks last among the lasting statements, ahead of open work, and every statement stays stored and on eidnara_search. With memory.pasted_text.enabled the same switch gates the pasted blocks of user messages that the daemon stores for eidnara_search with no additional model call. Set false to disable unattended capture: what a session says while your own file has it false is not read later either, once it is true again. While retention.transient_tools names a tool, the model's answer to that tool's result is left out, and any other answer is read once a later request of the session follows it.",
                    ),
                pasted_text: z
                    .strictObject({
                        enabled: z
                            .boolean()
                            .default(false)
                            .describe(
                                "User-only: store fenced blocks that a message of the user holds, each with the paragraph of that message before it, as project memories for eidnara_search, at most four a message (default: false). A report such as a sentence of the user's followed by a pasted log, payload, or command output is then found by a later session that searches for what the sentence names. The memory is a verbatim copy of the redacted message text the capture queue holds, made with no additional model call: the message still goes through the ordinary extraction call, but no model judges the copy when it is stored, so a request in the message not to keep it does not apply to it. A memory holds at most 1024 bytes, the length one search result shows; a report that does not fit keeps its paragraph and the first lines of its block and ends with a line holding an ellipsis and a closing fence. The daemon finds blocks by a line rule of its own, not as Markdown: a fence line counts only at the start of a line. Nothing is stored for a fragment of a long message (the plugins send a message over 16 KiB as fragments); for a message that holds a block that never closes, a carriage return without a line feed, an indented line that would open a block or close the open one without its indent, or, outside a block, a line that starts with < (the rule reads the redacted text, so a secret that began such a line and was replaced by a placeholder like <REDACTED:password> counts); for a block whose paragraph is missing or ends in a list item, a heading, or a quoted line; for a block whose first line does not fit beside its paragraph; or while no extraction answer for the message has been accepted. The same block sent twice is stored twice. Such a memory is labeled, stays out of the <project-memory> block, and is a project memory fact, which session deletion leaves in place as it leaves any captured memory and which has no retention deadline. With memory_reviewer.enabled, a memory review selects no such memory; during the review of another memory the review model can be shown an excerpt of one and can then read it whole. Needs memory.enabled, memory.auto_promote, and memory.auto_capture. The daemon reads the key from your user configuration file as it stands when it stores: once when the extraction answer for a message arrives and again when the memory is written, for every session alike, so a change needs no reconnect. After you turn the key off no session stores a pasted block, also for messages sent earlier that were still waiting; a message that was waiting while the key was off stores its block if the key is on when its extraction answer arrives. A user configuration file the daemon cannot read or parse counts as off. Turning the key off erases no stored memory. Project values are ignored with a warning.",
                            ),
                    })
                    .optional()
                    .describe(
                        "Pasted blocks of user messages kept for explicit search. The daemon reads this key itself.",
                    ),
                statement_reading: z
                    .strictObject({
                        enabled: z
                            .boolean()
                            .default(false)
                            .describe(
                                "User-only: before a user message that reaches capture whole is extracted, send its redacted text to the reading model in a request of its own that asks one question: which words of the message hold beyond the task at hand (default: false). A statement the reading names is stored word for word and delivered in the <project-memory> block as the user's statement when its speaker is the user and its words stand in text the user wrote, outside code fences and tag blocks; that covers a list item, a line of a long structured message, and a clause inside a request, which the sentence rule of memory.auto_capture leaves on explicit search. Adds up to one model request per such message, and none for a message whose reading prompt passes the prompt ceiling or that finds no slot among the held readings; a request that is cancelled, whose provider is unavailable, or whose lease lapses is issued once more, and a message still queued without a frozen plan when the daemon restarts is read again. Needs memory.auto_capture. Project values are ignored with a warning.",
                            ),
                        model: StatementReadingModelSchema.optional().describe(
                            "User-only: the provider/model a statement reading and a change reading name, as a literal; {env:} and {file:} references are not supported. White space around it and beside its first slash is no part of the name, which has at most 512 bytes and no control characters. Absent, the model that an extraction issued in place of the reading would name.",
                        ),
                        changes: z
                            .boolean()
                            .default(false)
                            .describe(
                                "User-only: after its statement reading, read each user message beside the statements the project delivers, in one more request, for the words that replace or narrow one of them (default: false). The first replacement of a statement that the reading is sure of, in message order, is stored as the user's statement, and when the link meets the checks an extractor's replacement meets and the statement is approved as any user statement is, it is delivered and retires the statement it replaces. Any other change is stored for explicit search, and delivered when the statement reading named the same words, and under the same checks is shown beside the delivered statement as contesting it. A replacement whose link fails its checks is stored for explicit search, and a change is left out when it names a statement the extraction no longer carries or one that a later message of the same extraction replaces. Issued only while the project delivers a statement to compare with, at most twice for a message while the daemon holds its reading. Needs memory.statement_reading.enabled. Project values are ignored with a warning.",
                            ),
                    })
                    .default({ enabled: false, changes: false })
                    .describe(
                        "Capture's statement reading. The daemon reads these keys itself. history_summarizer.disable turns it off.",
                    ),
                retrieval_count_promotion_threshold: z
                    .number()
                    .min(1)
                    .default(3)
                    .describe(`${WITHOUT_EFFECT}: no count of retrievals changes a memory.`),
                auto_search: z
                    .strictObject({
                        enabled: z
                            .boolean()
                            .default(true)
                            .describe(
                                "Let the daemon append a compact <eidnara-search-hint> to eligible user messages that match this session's own folded history while Eidnara folds the session. It reads no stored memory and no commit. Graduated from experimental.auto_search; on by default (set false to opt out). Independent of memory.enabled.",
                            ),
                        score_threshold: z
                            .number()
                            .min(0.3)
                            .max(0.95)
                            .default(0.6)
                            .describe(
                                "Top hit score must reach this threshold for the hint to fire (min: 0.3, max: 0.95, default: 0.60)",
                            ),
                        min_prompt_chars: z
                            .number()
                            .int()
                            .min(5)
                            .max(500)
                            .default(20)
                            .describe(
                                "Skip hint when user message is shorter than this (min: 5, max: 500, default: 20)",
                            ),
                    })
                    .default({ enabled: true, score_threshold: 0.6, min_prompt_chars: 20 })
                    .describe(
                        "Auto-search hint: while Eidnara folds this session, a search of the session's own folded history on each eligible new user message; it finds nothing before the first fold, and a match needs at least three stored segments. When the top hit reaches the threshold, the daemon can append a compact <eidnara-search-hint> block of vague fragments to that user message; where the daemon has already served that message, or cannot tell whether it has, as behind a restart, the hint waits for the next rebuild of the prefix or is left out. Does NOT inject full content. Graduated from experimental.auto_search; enabled by default (set enabled: false to opt out). Independent of memory.enabled.",
                    ),
                git_commit_indexing: z
                    .strictObject({
                        enabled: z.boolean().default(false).describe(unreadCommitSetting),
                        since_days: z
                            .number()
                            .min(7)
                            .max(3650)
                            .default(365)
                            .describe(unreadCommitSetting),
                        max_commits: z
                            .number()
                            .min(100)
                            .max(20000)
                            .default(2000)
                            .describe(unreadCommitSetting),
                    })
                    .default({ enabled: false, since_days: 365, max_commits: 2000 })
                    .describe(unreadCommitSetting),
            })
            .default({
                enabled: true,
                injection_budget_tokens: 4000,
                auto_inject: { enabled: true },
                auto_promote: true,
                auto_capture: true,
                statement_reading: { enabled: false, changes: false },
                retrieval_count_promotion_threshold: 3,
                auto_search: { enabled: true, score_threshold: 0.6, min_prompt_chars: 20 },
                git_commit_indexing: { enabled: false, since_days: 365, max_commits: 2000 },
            })
            .describe("Cross-session memory configuration"),
        context_researcher: ContextResearcherConfigSchema.describe(
            "The researcher that `/eidnara-aug` runs",
        ),
    })
    .transform((data): EidnaraConfig => {
        const percentage = data.execute_threshold_percentage;
        return {
            ...data,
            execute_threshold_percentage:
                typeof percentage === "number"
                    ? percentage
                    : {
                          ...percentage,
                          default: percentage.default ?? DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE,
                      },
            protected_tags: data.protected_tags ?? DEFAULT_PROTECTED_TAGS,
        };
    });

/**
 * Keys that used to exist and no longer mean anything. `transform_mode` selected between the
 * daemon transform and a TypeScript pipeline that no longer exists; the daemon transform is
 * always active. A stale key is dropped with a warning instead of failing startup.
 */
export const REMOVED_CONFIG_KEYS: Readonly<Record<string, string>> = {
    transform_mode:
        "transform_mode was removed: the daemon (rust) transform is the only transform; delete the key",
};

/** Deletes removed keys from `raw` in place and returns one warning per key that was present. */
export function dropRemovedConfigKeys(raw: Record<string, unknown>): string[] {
    const warnings: string[] = [];
    for (const [key, warning] of Object.entries(REMOVED_CONFIG_KEYS)) {
        if (key in raw) {
            delete raw[key];
            warnings.push(warning);
        }
    }
    return warnings;
}

/** The config file a raw config object was parsed from. */
export interface ConfigKeySource {
    path: string;
    /** The file's text before `{env:}` and `{file:}` substitution. */
    writtenText: string;
    /** `true` when the tier's loader replaces `{env:}` and `{file:}` tokens, keys included, before it parses. */
    tokensSubstituted: boolean;
    /** The file's tokens that gave no value. */
    substitutionFailures?: SubstituteFailure[];
}

/** The message names at most this many unknown key paths and counts the rest. */
const MAX_SHOWN_KEY_PATHS = 5;
/** A shown key path renders at most this many segments, then `…`. */
const MAX_SHOWN_PATH_SEGMENTS = 8;
/** A shown key segment renders at most this many characters after display escaping, then `…`. */
const MAX_SHOWN_SEGMENT_CHARS = 48;
/** The shown file path keeps at most this many trailing characters after display escaping. */
const MAX_SHOWN_FILE_PATH_CHARS = 256;

/** A configuration file with which Eidnara stays off in the harness. The message fits on one line and says what to correct. */
export class RefusedConfigError extends Error {}

/** The user file sets a `principal` that no route takes. With the name left out, the statements would be the project's. */
export class UnusablePrincipalError extends RefusedConfigError {
    constructor({ path, substitutionFailures: failures = [] }: ConfigKeySource) {
        const isNotUtf8 = failures.some((it) => it.isNotUtf8);
        const cause = isNotUtf8
            ? "names a file that is not UTF-8, so its name cannot be read"
            : "cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse";
        super(
            `The "principal" in ${shownFilePath(path)} ${cause}. ` +
                "Without the name, your statements would be stored as the project's. " +
                "Correct the file, or take the name out.",
        );
        this.name = "UnusablePrincipalError";
    }
}

/**
 * Whether the text of a user file that does not parse writes a `principal`, a line that is a comment left out. The
 * loaders set the name to `null` then, which {@link refuseUnusablePrincipal} refuses.
 */
export function writesPrincipal(text: string): boolean {
    const written = text.replace(/^[ \t{},]*\/\/.*$/gm, "");
    return /["']principal["']|\bprincipal\b["'“”‘’]?\s*[:=]/.test(written);
}

/**
 * Whether the `principal` of a user file lost a token that was to be replaced or, in a file that is not UTF-8, holds a U+FFFD:
 * a lost byte reads so. It is then set to `null` as well. `refusals` are those of `readTierFile`, which refuses a user's file for
 * its encoding alone.
 */
export function lostPrincipal(
    principal: unknown,
    failures: readonly SubstituteFailure[],
    refusals: readonly string[],
): boolean {
    const lostByte =
        refusals.length > 0 && typeof principal === "string" && principal.includes("\uFFFD");
    return lostByte || failures.some(({ path }) => path?.[0] === "principal");
}

/** Keeps the name of `raw` in the defaults that stand for it, since without one the statements would be the project's. */
export function keepPrincipal(defaults: EidnaraConfig, raw: Record<string, unknown>): void {
    if (typeof raw.principal === "string") defaults.principal = raw.principal;
}

/** Throws where `parse`, of the user file `source`, holds a `principal` that no route takes. */
export function refuseUnusablePrincipal(parse: EidnaraConfigParse, source: ConfigKeySource): void {
    if (!parse.success && parse.error.issues.some(({ path }) => path[0] === "principal"))
        throw new UnusablePrincipalError(source);
}

/**
 * The constructor renders the message from the raw unknown-key groups, so every instance holds
 * escaped, length-capped text: the message fits on one line, and its length stays bounded for any
 * file.
 */
export class UnknownConfigKeyError extends RefusedConfigError {
    /** The refused file's path, or `undefined` when the caller passed no `ConfigKeySource`. */
    readonly configPath: string | undefined;
    /**
     * Display paths for the first unknown keys, at most `MAX_SHOWN_KEY_PATHS`; the message counts
     * the rest. Segments are dot-joined, an array index renders as `[n]`, and a name renders
     * display-escaped and truncated. A segment renders as `<key>`, and so does every name below
     * it, when the written file does not hold that name at that position or, in a tier that
     * substitutes tokens, when the written object there also holds a key that spells a token.
     * Empty when the caller passed no `ConfigKeySource`: key names come only from the written file.
     */
    readonly keys: readonly string[];
    /** Every unknown key in `groups`, shown or counted. */
    readonly unknownKeyCount: number;

    constructor(groups: readonly UnknownConfigKeyGroup[], source?: ConfigKeySource) {
        const shown = shownUnknownKeys(groups, source);
        super(
            unknownConfigKeyMessage(
                source?.path,
                shown.keys,
                shown.total - shown.keys.length,
                shown.namesWithheld,
                shown.keys.length > 0 && groups.some(namesWithADot),
            ),
        );
        this.name = "UnknownConfigKeyError";
        this.configPath = source?.path;
        this.keys = shown.keys;
        this.unknownKeyCount = shown.total;
    }
}

/**
 * Formats the first `MAX_SHOWN_KEY_PATHS` key paths against one parse of `source.writtenText`.
 * `namesWithheld` is `true` only when a source was supplied and its text does not parse as an
 * object.
 */
function shownUnknownKeys(
    groups: readonly UnknownConfigKeyGroup[],
    source: ConfigKeySource | undefined,
): { keys: string[]; total: number; namesWithheld: boolean } {
    let total = 0;
    for (const group of groups) total += group.keys.length;
    const keys: string[] = [];
    if (source === undefined) return { keys, total, namesWithheld: false };
    const written = parseWrittenConfig(source.writtenText);
    for (const { parentPath, keys: groupKeys } of groups) {
        if (keys.length === MAX_SHOWN_KEY_PATHS) break;
        for (const key of groupKeys.slice(0, MAX_SHOWN_KEY_PATHS - keys.length)) {
            keys.push(shownKeyPath([...parentPath, key], written, source.tokensSubstituted));
        }
    }
    return { keys, total, namesWithheld: written === undefined };
}

/** Whether `group` stands at the top and holds a key such as `"memory.auto_capture"`, as texts write the name of a setting. */
function namesWithADot({ parentPath, keys }: UnknownConfigKeyGroup): boolean {
    return (
        parentPath.length === 0 &&
        keys.some(
            (key) =>
                key.includes(".") &&
                Object.hasOwn(EidnaraConfigSchema.in.shape, key.split(".", 1)[0] ?? ""),
        )
    );
}

function unknownConfigKeyMessage(
    configPath: string | undefined,
    keys: readonly string[],
    unnamedCount: number,
    namesWithheld: boolean,
    hasDot: boolean,
): string {
    const plural = keys.length + unnamedCount > 1;
    const noun = plural ? "keys" : "key";
    const more = keys.length > 0 && unnamedCount > 0 ? ` and ${unnamedCount} more` : "";
    const named = keys.length > 0 ? ` ${keys.map((key) => `"${key}"`).join(", ")}${more}` : "";
    const where = configPath === undefined ? "" : ` in ${shownFilePath(configPath)}`;
    const withheld = namesWithheld
        ? " Key names are withheld because the file is not valid JSONC before {env:} and {file:} substitution."
        : "";
    return (
        `Unknown Eidnara configuration ${noun}${named}${where}.${withheld} ` +
        (hasDot
            ? 'A name with a dot is no key: write "block": { "key": … } for "block.key". '
            : "") +
        `Remove or rename the ${noun}, or update Eidnara to a version that recognizes ${plural ? "them" : "it"}.`
    );
}

const SHORT_ESCAPES: Readonly<Record<string, string>> = {
    '"': '\\"',
    "\\": "\\\\",
    "\b": "\\b",
    "\f": "\\f",
    "\n": "\\n",
    "\r": "\\r",
    "\t": "\\t",
};

function escapePlainCodePoint(char: string): string {
    if (!DISPLAY_UNSAFE.test(char)) return char;
    const hex = (char.codePointAt(0) ?? 0).toString(16);
    return hex.length <= 4 ? `\\u${hex.padStart(4, "0")}` : `\\u{${hex}}`;
}

function displayCodePoint(char: string): string {
    return SHORT_ESCAPES[char] ?? escapePlainCodePoint(char);
}

/**
 * The scan stops at the first escaped piece that would take the shown text past `limit` UTF-16
 * units, so the cut falls between whole escapes.
 */
function shownPrefix(text: string, limit: number, encode: (char: string) => string): string {
    let shown = "";
    for (const char of text) {
        const piece = encode(char);
        if (shown.length + piece.length > limit) return `${shown}…`;
        shown += piece;
    }
    return shown;
}

function shownSegment(segment: string): string {
    return shownPrefix(segment, MAX_SHOWN_SEGMENT_CHARS, displayCodePoint);
}

/**
 * Each code point that matches `DISPLAY_UNSAFE` takes a `\uXXXX` or `\u{X}` escape, and every
 * other code point stays literal. On overflow the result is the longest prefix of whole encoded
 * code points that fits within `limit` UTF-16 units, followed by `…`.
 */
export function shownPlainText(text: string, limit: number): string {
    return shownPrefix(text, limit, escapePlainCodePoint);
}

const VARIATION_SELECTOR = /\p{Variation_Selector}/u;
const JOINER_AT_END = /[\u200C\u200D]$/;

function isVisible(char = ""): boolean {
    return /\S/.test(char) && !DISPLAY_UNSAFE.test(char);
}

/**
 * The code points of a sentence as it is shown. A variation selector stays literal behind a visible
 * code point, and a joiner or non-joiner between two of them, selectors passed over; every other one
 * is shown as `shownPlainText` shows it. This is a loop and no expression with a lookbehind, since
 * Bun 1.3.14 fails to match a selector above U+FFFF inside one.
 */
function sentencePieces(text: string): string[] {
    const chars = Array.from(text);
    const isVisibleBeside = (at: number, step: 1 | -1): boolean => {
        let near = at + step;
        while (VARIATION_SELECTOR.test(chars[near] ?? "")) near += step;
        return isVisible(chars[near]);
    };
    return chars.map((char, at) => {
        const isKept = JOINER_AT_END.test(char)
            ? isVisibleBeside(at, -1) && isVisibleBeside(at, 1)
            : VARIATION_SELECTOR.test(char) && isVisible(chars[at - 1]);
        return isKept ? char : escapePlainCodePoint(char);
    });
}

/**
 * The display form of a sentence, in which joiners and variation selectors shape emoji and letters.
 * On overflow the result is the longest prefix of whole grapheme clusters of `text` that fits within
 * `limit` UTF-16 units as shown and does not end in a literal joiner, followed by `…`, which stands alone
 * where the first cluster does not fit. A path takes `shownFilePath`, since a joiner can hide a name.
 */
export function shownSentence(text: string, limit: number): string {
    // No code point is shown shorter than it is, so these units decide the cut. The code point behind `limit` can take both of the two more units and belong to the cluster ahead of it; half of its pair would be a cluster of its own.
    const near = text.slice(0, limit + 2);
    const pieces = sentencePieces(near);
    let at = 0;
    let shown = "";
    let head = "";
    for (const { segment } of new Intl.Segmenter().segment(near)) {
        for (const _ of segment) shown += pieces[at++];
        if (shown.length > limit) return `${head}…`;
        if (!JOINER_AT_END.test(shown)) head = shown;
    }
    return shown;
}

/**
 * The display form of a config file path: display-escaped, and a long path keeps its tail, which
 * holds the file name, in `limit` UTF-16 units behind a `…`. Escaping covers the last `limit + 1` units only.
 * An escape never renders shorter than its code point, so those units decide whether the tail is
 * clipped, and a pair the slice splits leaves its lone half outside the shown tail.
 */
export function shownFilePath(path: string, limit = MAX_SHOWN_FILE_PATH_CHARS): string {
    const pieces = Array.from(path.slice(-(limit + 1)), displayCodePoint);
    let length = 0;
    let start = pieces.length;
    while (start > 0 && length + (pieces[start - 1]?.length ?? 0) <= limit) {
        start--;
        length += pieces[start]?.length ?? 0;
    }
    const tail = pieces.slice(start).join("");
    return start > 0 ? `…${tail}` : tail;
}

/** A key that spells one of these tokens takes its name from the substituted value. */
const SUBSTITUTION_TOKEN = /\{(?:env|file):/;

/**
 * A substituted key resolves to any name, including a literal sibling's, and the later duplicate
 * wins, so a name in an object that holds a token key has no provable origin.
 */
function holdsSubstitutionToken(node: Record<string, unknown>): boolean {
    return Object.keys(node).some((key) => SUBSTITUTION_TOKEN.test(key));
}

/**
 * `{env:}` and `{file:}` substitution can put a secret in a key. `written` is the parsed written
 * file, or `undefined` when that text does not parse. The walk follows `path` through own
 * properties of `written` and shows a name only when the written object at that position has an
 * own property with that name and, when `tokensSubstituted`, holds no key that spells a token;
 * otherwise it shows `<key>`, and every name below it is `<key>`. Index segments always show.
 */
function shownKeyPath(
    path: readonly PropertyKey[],
    written: Record<string, unknown> | undefined,
    tokensSubstituted: boolean,
): string {
    const shown: string[] = [];
    let node: unknown = written;
    for (const [depth, segment] of path.entries()) {
        if (depth === MAX_SHOWN_PATH_SEGMENTS) {
            shown.push("…");
            break;
        }
        if (typeof segment === "number") {
            shown.push(`[${segment}]`);
            node = Array.isArray(node) ? node[segment] : undefined;
            continue;
        }
        const name = String(segment);
        if (
            isRecord(node) &&
            Object.hasOwn(node, name) &&
            !(tokensSubstituted && holdsSubstitutionToken(node))
        ) {
            shown.push(shownSegment(name));
            node = node[name];
        } else {
            shown.push("<key>");
            node = undefined;
        }
    }
    return shown.join(".");
}

/** Unknown keys of one schema object: the object's path from the config root and the keys it holds. */
export interface UnknownConfigKeyGroup {
    parentPath: readonly PropertyKey[];
    keys: readonly string[];
}

/** A schema parse of a raw config. A failure carries the issue list alone. */
export type EidnaraConfigParse =
    | { success: true; data: EidnaraConfig }
    | { success: false; error: { issues: readonly z.core.$ZodIssue[] } };

/** The failure of `parseEidnaraConfig`: Zod's issue list with no message built from it. */
class EidnaraConfigIssues {
    constructor(readonly issues: z.core.$ZodIssue[]) {}
}

/**
 * The message of Zod's own error class is the JSON of every issue, which repeats each unknown key
 * and each record key on an issue path; Zod 4.6.7 builds it when it is first read. A failure of
 * this class has no message for a caller to read or log. `z.core._safeParse` is Zod 4's parse
 * entry that takes the failure class.
 */
const safeParseToIssues = z.core._safeParse(
    // SAFETY: Zod uses the class for one call: the first read of the result's `error` runs
    // `new Err(issues)` with the finalized issue list. `EidnaraConfigParse` exposes that instance
    // as `{ issues }` alone.
    EidnaraConfigIssues as unknown as z.core.$ZodErrorClass,
);

/** English texts for stock issues, whatever locale the process's shared Zod configuration holds: a loader tells a stock text by its English beginning. */
const ENGLISH_ISSUE_TEXTS = { error: z.locales.en().localeError };

/** Parses `raw` with `EidnaraConfigSchema`; the work grows with the issues, since no message joins them. */
export function parseEidnaraConfig(raw: unknown): EidnaraConfigParse {
    return safeParseToIssues(EidnaraConfigSchema, raw, ENGLISH_ISSUE_TEXTS);
}

/**
 * Returns the unknown key paths of a parse, grouped by the object that holds them: each key's path
 * is `[...group.parentPath, key]`.
 */
export function unknownConfigKeyGroups(parse: EidnaraConfigParse): UnknownConfigKeyGroup[] {
    if (parse.success) return [];
    return parse.error.issues.flatMap((issue) =>
        issue.code === "unrecognized_keys" ? [{ parentPath: issue.path, keys: issue.keys }] : [],
    );
}

/**
 * Parses `raw` once and returns that parse, or throws `UnknownConfigKeyError` when `raw` holds a
 * key the schema does not recognize; invalid values of known keys stay in the returned parse for
 * the caller's recovery policy.
 */
export function assertKnownConfigKeys(
    raw: Record<string, unknown>,
    source?: ConfigKeySource,
): EidnaraConfigParse {
    const parse = parseEidnaraConfig(raw);
    const groups = unknownConfigKeyGroups(parse);
    if (groups.some((group) => group.keys.length > 0)) {
        throw new UnknownConfigKeyError(groups, source);
    }
    return parse;
}

export function parseWrittenConfig(writtenText: string): Record<string, unknown> | undefined {
    try {
        const written = parseConfigJsonc(writtenText);
        return isRecord(written) ? written : undefined;
    } catch {
        return undefined;
    }
}
