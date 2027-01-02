/**
 * The pass inputs a transform request carries after its protocol fields, as a
 * harness adapter computes them. Both harness adapters build their requests' fields here.
 */

import { DEFAULT_PROTECTED_TAGS } from "../../features/context/defaults";
import type { WindowGeometryResult } from "../../shared/window-geometry";
import type { ContextUsage } from "./event-payloads";
import { resolveExecuteThreshold } from "./event-resolvers";

export interface TransformGeometryWire {
    usable_soft: number;
    usable_hard: number;
    derivation: string;
}

export function transformGeometryForWire(
    geometry: WindowGeometryResult | undefined,
): TransformGeometryWire | undefined {
    if (!geometry) return undefined;
    const { window, reserve } = geometry.derivation;
    let derivation: string;
    if (geometry.geometry === "separate" && geometry.usableSoft < geometry.usableHard) {
        derivation = `s1-pre-carve/input=${geometry.usableSoft}`;
    } else if (geometry.geometry === "separate") {
        derivation = `s1-separate/context=${window}`;
    } else {
        derivation =
            `s1-shared/context-output/context=${window}/output=${reserve}` +
            `/mode=${geometry.geometry}/usable-hard=${geometry.usableHard}`;
    }
    return {
        usable_soft: geometry.usableSoft,
        usable_hard: geometry.usableHard,
        derivation,
    };
}

/** The pass inputs an adapter computes for one request. */
export interface TransformPassInputs {
    passInputs: Record<string, unknown>;
    usage?: Record<string, number | boolean>;
    prevResponseCacheUsage?: { cache_read_tokens: number; cache_write_tokens: number };
    geometry?: TransformGeometryWire;
    modelKey: string | null;
    providerId: string | null;
    systemPromptHash: string;
    midTurn: boolean;
    prevResponseCompletedAtMs?: number;
    requestObservedAtMs?: number;
}

/** The fields a request carries for `args`. */
export function transformPassFields(args: TransformPassInputs): Record<string, unknown> {
    return {
        // Model, provider, and system-prompt changes evict provider caches; send the native module the identity inputs used by the TypeScript materializer rather than leaving the native identity blank.
        render_config: [
            args.providerId ? `provider:${args.providerId}` : "",
            args.modelKey ? `model:${args.modelKey}` : "",
            args.systemPromptHash ? `system:${args.systemPromptHash}` : "",
        ]
            .filter(Boolean)
            .join("|"),
        system_prompt_hash: args.systemPromptHash,
        upgrade_state: "",
        is_subagent: args.passInputs.is_subagent === true,
        protected_tags: args.passInputs.protected_tags ?? DEFAULT_PROTECTED_TAGS,
        ...(args.usage ? { usage: args.usage } : {}),
        ...(args.prevResponseCacheUsage
            ? { prev_response_cache_usage: args.prevResponseCacheUsage }
            : {}),
        ...(args.geometry ? { geometry: args.geometry } : {}),
        mid_turn: args.midTurn,
        prev_response_completed_at_ms: args.prevResponseCompletedAtMs,
        request_observed_at_ms: args.requestObservedAtMs,
        channel2_nudge_state: "",
        emergency_recovery_armed: false,
        emergency_recovery_no_head_escape: false,
        model_key: args.modelKey,
        provider_id: args.providerId,
        tool_present: args.passInputs.tool_present === true,
        ...(typeof args.passInputs.todo_tool_present === "boolean"
            ? { todo_tool_present: args.passInputs.todo_tool_present }
            : {}),
        ...(typeof args.passInputs.working_directory === "string"
            ? { working_directory: args.passInputs.working_directory }
            : {}),
        prompt_surface_preset: args.passInputs.prompt_surface_preset ?? "full",
        prompt_surface_model_key: args.passInputs.prompt_surface_model_key,
        prompt_surface_config_identity: args.passInputs.prompt_surface_config_identity,
        prompt_surface_tool_descriptions: args.passInputs.prompt_surface_tool_descriptions ?? {},
        prompt_surface_guidance_override: args.passInputs.prompt_surface_guidance_override,
        effective_execute_threshold: args.passInputs.effective_execute_threshold,
        memory_enabled: args.passInputs.memory_enabled !== false,
        // Absent where the harness sets no limit, so such a request has the bytes that it had without the member.
        ...(args.passInputs.provider_timeouts_ms
            ? { provider_timeouts_ms: args.passInputs.provider_timeouts_ms }
            : {}),
        auto_search_enabled: args.passInputs.auto_search_enabled === true,
        auto_search_score_threshold: args.passInputs.auto_search_score_threshold,
        auto_search_min_prompt_chars: args.passInputs.auto_search_min_prompt_chars,
        history_budget_tokens: args.passInputs.history_budget_tokens,
        clear_reasoning_age: args.passInputs.clear_reasoning_age,
        terse_text_compression_enabled: args.passInputs.terse_text_compression_enabled === true,
        terse_text_compression_min_chars: args.passInputs.terse_text_compression_min_chars ?? 500,
        cache_ttl: args.passInputs.cache_ttl,
    };
}

export function resolveHistoryBudgetTokens(
    historyBudgetPercentage: number | undefined,
    contextUsage: ContextUsage,
    executeThresholdPercentage:
        | number
        | { default: number; [modelKey: string]: number }
        | undefined,
    modelKey: string | undefined,
    executeThresholdTokens?: { default?: number; [modelKey: string]: number | undefined },
    resolvedContextLimit?: number,
): number | undefined {
    if (!historyBudgetPercentage) {
        return undefined;
    }

    let contextLimit = resolvedContextLimit && resolvedContextLimit > 0 ? resolvedContextLimit : 0;
    if (contextLimit <= 0) {
        if (contextUsage.percentage <= 0) {
            return undefined;
        }
        contextLimit = contextUsage.inputTokens / (contextUsage.percentage / 100);
    }
    if (!Number.isFinite(contextLimit) || contextLimit <= 0) {
        return undefined;
    }

    return Math.floor(
        contextLimit *
            (resolveExecuteThreshold(executeThresholdPercentage ?? 65, modelKey, 65, {
                tokensConfig: executeThresholdTokens,
                contextLimit,
            }) /
                100) *
            historyBudgetPercentage,
    );
}

export function passUsage(
    usage: Pick<ContextUsage, "inputTokens">,
    limit: number,
): Record<string, number> {
    return {
        current_total_input_tokens: usage.inputTokens,
        context_limit_tokens: limit,
    };
}
