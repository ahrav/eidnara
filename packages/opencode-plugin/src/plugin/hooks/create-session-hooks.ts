import type { EidnaraPluginConfig } from "../../config";
import type { ConfigAdmission } from "../../config/fold-authority";
import { DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE } from "../../config/schema/eidnara";
import { DEFAULT_PROTECTED_TAGS } from "../../features/context/defaults";
import { createEidnaraHookAsync } from "../../hooks/context";
import type { LiveSessionState } from "../../hooks/context/live-session-state";
import type { RustModeModuleClient } from "../../hooks/context/transform-session-client";
import type { PluginFoldAuthority } from "../../shared/fold-authority-status";
import type { PromptSurfaceRuntime } from "../../shared/prompt-surface-runtime";
import type { AddressSource } from "../../shared/provider-address";
import type { PluginContext } from "../types";

export function buildEidnaraHookConfig(pluginConfig: EidnaraPluginConfig) {
    // The spread preserves future hook-config fields without mapper changes.
    return {
        ...pluginConfig,
        protected_tags: pluginConfig.protected_tags ?? DEFAULT_PROTECTED_TAGS,
        execute_threshold_percentage:
            pluginConfig.execute_threshold_percentage ?? DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE,
    };
}

export async function createSessionHooksAsync(args: {
    ctx: PluginContext;
    pluginConfig: EidnaraPluginConfig;
    admission: ConfigAdmission;
    liveSessionState: LiveSessionState;
    rustModeModuleClient: RustModeModuleClient;
    lifetime?: AbortSignal;
    promptSurfaceRuntime?: PromptSurfaceRuntime;
    foldAuthority: PluginFoldAuthority;
    addresses?: AddressSource;
    pluginUrl?: string;
}) {
    const { ctx, pluginConfig, liveSessionState } = args;

    if (pluginConfig.enabled !== true) {
        return {
            eidnara: null,
            rustToolBackends: undefined,
            resolveSessionDirectory: undefined,
        };
    }

    const hookResult = await createEidnaraHookAsync({
        client: ctx.client,
        directory: ctx.directory,
        liveSessionState,
        rustModeModuleClient: args.rustModeModuleClient,
        lifetime: args.lifetime,
        promptSurfaceRuntime: args.promptSurfaceRuntime,
        foldAuthority: args.foldAuthority,
        addresses: args.addresses,
        pluginUrl: args.pluginUrl,
        config: buildEidnaraHookConfig(pluginConfig),
        admission: args.admission,
    });

    return {
        eidnara: hookResult,
        rustToolBackends: hookResult?.rustToolBackends,
        resolveSessionDirectory: hookResult?.resolveSessionDirectory,
    };
}
