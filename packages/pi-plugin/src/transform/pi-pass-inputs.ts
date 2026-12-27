import { realpathSync } from "node:fs";
import { isAbsolute, relative, sep } from "node:path";

import type { EidnaraConfig } from "@eidnara/opencode/config/schema/eidnara";
import { DEFAULT_PROTECTED_TAGS } from "@eidnara/opencode/features/context/defaults";
import {
    DEFAULT_CACHE_TTL_MS,
    parseCacheTtlMs,
    resolveCacheTtl,
    resolveExecuteThreshold,
} from "@eidnara/opencode/hooks/context/event-resolvers";
import {
    passUsage,
    resolveHistoryBudgetTokens,
    transformGeometryForWire,
    transformPassFields,
} from "@eidnara/opencode/hooks/context/transform-pass-fields";
import type { promptSurfaceWireFields } from "@eidnara/opencode/shared/prompt-surface-runtime";
import type { WindowGeometryResult } from "@eidnara/opencode/shared/window-geometry";

import type { PiBranchReader } from "./pi-branch";

type Json = Record<string, unknown>;

export interface PiPassFieldsArgs {
    config: EidnaraConfig;
    promptSurface: ReturnType<typeof promptSurfaceWireFields>;
    geometry: WindowGeometryResult | undefined;
    providerId: string | null;
    modelKey: string | null;
    systemPromptHash: string;
    reduceRegistered: boolean;
    todowriteRegistered: boolean;
    /** The captured window rows' messages, oldest first. */
    messages: readonly Json[];
    /** When the response at `index` in `messages` finished streaming, or `undefined` when unknown. */
    completedAtMs(index: number): number | undefined;
    now: number;
    /** When Pi last refreshed the prompt cache behind the latest answer: {@link cacheWarmedAt}. */
    cacheWarmedAtMs?: number;
    /** The session's working directory beneath the project root, from {@link projectRelativeDirectory}. */
    workingDirectory?: string;
    /** Whether another Pi session's agent started this one, so that none of its rows is a message of the user. */
    isSubagent?: boolean;
}

/**
 * `cwd` as a path beneath `projectRoot`, with `/` separators and empty for the root itself. The
 * daemon records named files for a session whose value is empty: there the relative path a
 * `read` call opens names the project file of that path, and the daemon matches a `bash`
 * command line by its spelling from the project root. Both directories are taken at their physical
 * paths, so a working directory that is a symbolic link to the root is the root. `undefined`
 * for a working directory outside the root and for a directory that cannot be resolved.
 */
export function projectRelativeDirectory(projectRoot: string, cwd: string): string | undefined {
    let beneath: string;
    try {
        beneath = relative(realpathSync(projectRoot), realpathSync(cwd));
    } catch {
        return undefined;
    }
    if (isAbsolute(beneath) || beneath.split(sep).includes("..")) return undefined;
    return beneath.split(sep).join("/");
}

/** The entries {@link cacheWarmedAt} reads at most. */
const MAX_REFRESH_WALK = 256;

/**
 * When Pi last sent the latest request again to keep its prompt cache alive (Pi's `cacheWarming`):
 * the time of the newest `cache_warm` usage entry behind the branch's latest answer. `undefined`
 * where there is none, where an entry behind it changed what Pi sends (a compaction, a context
 * edit, a branch summary, another model or thinking level), and past {@link MAX_REFRESH_WALK}
 * entries.
 */
export function cacheWarmedAt(reader: PiBranchReader): number | undefined {
    let id = reader.getLeafId();
    for (let read = 0; id && read < MAX_REFRESH_WALK; read += 1) {
        const entry = reader.getEntry(id);
        if (!entry) return undefined;
        switch (entry.type) {
            case "usage":
                if (entry.kind === "cache_warm") return Date.parse(entry.timestamp);
                break;
            case "message":
                if (entry.message.role === "assistant") return undefined;
                break;
            case "custom":
            case "custom_message":
            case "label":
            case "session_info":
                break;
            default:
                return undefined;
        }
        id = entry.parentId;
    }
    return undefined;
}

/**
 * The cache lifetime a pass sends. The daemon counts it from its own last pass and rebuilds the
 * front of the request once it is over, since a cache that has expired is lost anyway. A refresh by
 * Pi within that lifetime suggests that the cache is still there, so this one pass sends `never`.
 */
function passCacheTtl(args: PiPassFieldsArgs): string {
    const configured = resolveCacheTtl(args.config.cache_ttl, args.modelKey ?? undefined);
    if (args.cacheWarmedAtMs === undefined) return configured;
    const age = args.now - args.cacheWarmedAtMs;
    const lifetime = parseCacheTtlMs(configured) ?? DEFAULT_CACHE_TTL_MS;
    return age >= 0 && age <= lifetime ? "never" : configured;
}

function count(value: unknown): number {
    return typeof value === "number" && Number.isSafeInteger(value) && value >= 0 ? value : 0;
}

/** The usage that an assistant message reports, where it ended by itself. */
function usageOf(message: Json | undefined): Json | undefined {
    if (message?.role !== "assistant") return undefined;
    if (message.stopReason === "error" || message.stopReason === "aborted") return undefined;
    const usage = message.usage;
    if (usage === null || typeof usage !== "object") return undefined;
    const counts = usage as Json;
    const tokens = count(counts.totalTokens) || inputTokensOf(counts) + count(counts.output);
    return tokens > 0 ? counts : undefined;
}

function inputTokensOf(usage: Json | undefined): number {
    return count(usage?.input) + count(usage?.cacheRead) + count(usage?.cacheWrite);
}

/**
 * The input tokens that the provider counted for the request which `message` answered, where it is
 * an answer of `model`. Another model counts the same text otherwise.
 */
export function piRequestTokens(
    message: Json | undefined,
    model: { provider: string; id: string } | undefined,
): number | undefined {
    if (!model || message?.provider !== model.provider || message.model !== model.id)
        return undefined;
    return inputTokensOf(usageOf(message)) || undefined;
}

function lastAssistantUsage(messages: readonly Json[]): Json | undefined {
    for (let index = messages.length - 1; index >= 0; index -= 1) {
        const usage = usageOf(messages[index]);
        if (usage) return usage;
    }
    return undefined;
}

function lastResponseCompletedAt(args: PiPassFieldsArgs): number | undefined {
    for (let index = args.messages.length - 1; index >= 0; index -= 1) {
        if (args.messages[index]?.role !== "assistant") continue;
        const completed = args.completedAtMs(index);
        return completed !== undefined && Number.isFinite(completed) && completed > 0
            ? completed
            : undefined;
    }
    return undefined;
}

export function piPassFields(args: PiPassFieldsArgs): Record<string, unknown> {
    const { config, geometry, modelKey } = args;
    const contextLimit = geometry?.usableSoft;
    const latest = lastAssistantUsage(args.messages);
    const cacheRead = count(latest?.cacheRead);
    const cacheWrite = count(latest?.cacheWrite);
    const inputTokens = inputTokensOf(latest);
    const usage =
        latest && contextLimit
            ? {
                  percentage: (inputTokens / contextLimit) * 100,
                  inputTokens,
                  cache: { readTokens: cacheRead, writeTokens: cacheWrite },
              }
            : undefined;
    const threshold = resolveExecuteThreshold(
        config.execute_threshold_percentage ?? 65,
        modelKey ?? undefined,
        65,
        { tokensConfig: config.execute_threshold_tokens, contextLimit: contextLimit ?? 128_000 },
    );
    return transformPassFields({
        passInputs: {
            effective_execute_threshold: threshold,
            memory_enabled: config.memory?.enabled,
            auto_search_enabled: config.memory?.auto_search?.enabled ?? true,
            auto_search_score_threshold: config.memory?.auto_search?.score_threshold ?? 0.6,
            auto_search_min_prompt_chars: config.memory?.auto_search?.min_prompt_chars ?? 20,
            history_budget_tokens: resolveHistoryBudgetTokens(
                config.history_budget_percentage,
                usage ?? { percentage: 0, inputTokens: 0 },
                config.execute_threshold_percentage,
                modelKey ?? undefined,
                config.execute_threshold_tokens,
                contextLimit,
            ),
            clear_reasoning_age: config.clear_reasoning_age ?? 50,
            terse_text_compression_enabled: config.terse_text_compression?.enabled === true,
            terse_text_compression_min_chars: config.terse_text_compression?.min_chars ?? 500,
            cache_ttl: passCacheTtl(args),
            is_subagent: args.isSubagent === true,
            working_directory: args.workingDirectory,
            tool_present: args.reduceRegistered,
            todo_tool_present: args.todowriteRegistered,
            ...args.promptSurface,
            protected_tags: config.protected_tags ?? DEFAULT_PROTECTED_TAGS,
        },
        usage: usage && contextLimit ? passUsage(usage, contextLimit) : undefined,
        prevResponseCacheUsage: usage && {
            cache_read_tokens: cacheRead,
            cache_write_tokens: cacheWrite,
        },
        geometry: transformGeometryForWire(geometry),
        modelKey,
        providerId: args.providerId,
        systemPromptHash: args.systemPromptHash,
        midTurn: args.messages.at(-1)?.role === "toolResult",
        prevResponseCompletedAtMs: lastResponseCompletedAt(args),
        requestObservedAtMs: args.now,
    });
}
