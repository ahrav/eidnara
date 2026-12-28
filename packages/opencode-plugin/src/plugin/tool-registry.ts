import type { ToolDefinition } from "@opencode-ai/plugin";
import type { EidnaraPluginConfig } from "../config";
import { isCompactionEnabled } from "../config/agent-disable";
import { sessionHasProject } from "../features/context/project-identity";
import { kernelClientResolver } from "../hooks/context/kernel-transport";
import type { SessionDirectoryResolver } from "../hooks/context/session-directory";
import type { PromptSurfaceConfig } from "../shared/prompt-surface";
import type { PromptSurfaceRuntime } from "../shared/prompt-surface-runtime";
import { createPromptSurfaceRuntime } from "../shared/prompt-surface-runtime";
import { createEidnaraMemoryTools, eidnaraMemoryActions } from "../tools/eidnara-memory";
import { createEidnaraNoteTools } from "../tools/eidnara-note";
import { createEidnaraReduceTools } from "../tools/eidnara-reduce";
import { createEidnaraSearchTools } from "../tools/eidnara-search";
import { normalizeToolArgSchemas } from "./normalize-tool-arg-schemas";
import type { RustToolBackends } from "./rust-tool-backends";

/** Tool ids the registry omits when `isCompactionEnabled` reports compaction off. */
const COMPACTION_OFF_REMOVED_TOOL_IDS = ["eidnara_reduce"] as const;

export function getCompactionOffRemovedToolIds(): readonly string[] {
    return COMPACTION_OFF_REMOVED_TOOL_IDS;
}

export function createToolRegistry(args: {
    pluginConfig: EidnaraPluginConfig;
    rustToolBackends: RustToolBackends;
    /** Aborted when the instance ends; the memory tools begin no daemon call behind that. */
    lifetime?: AbortSignal;
    resolveSessionDirectory?: SessionDirectoryResolver;
    promptSurfaceRuntime?: PromptSurfaceRuntime;
    registrationPromptSurface?: PromptSurfaceConfig;
}): Record<string, ToolDefinition> {
    const { pluginConfig, rustToolBackends } = args;

    if (pluginConfig.enabled !== true) {
        return {};
    }

    const compactionOff = !isCompactionEnabled(pluginConfig);

    // `eidnara_search` and `eidnara_memory` ask only whether the directory has a project; its name would cost a walk of the Git history.
    const resolveProjectPath = (directory: string) =>
        sessionHasProject(directory, pluginConfig.allow_home_project) ? directory : undefined;

    // Registration does not depend on daemon state; each call resolves its own client.
    const kernelClient = kernelClientResolver(pluginConfig, args.lifetime);
    const allTools: Record<string, ToolDefinition> = {
        ...(compactionOff ? {} : createEidnaraReduceTools({ rustToolBackends })),
        ...createEidnaraNoteTools({ rustToolBackends }),
        ...createEidnaraSearchTools({
            kernelClient,
            resolveProjectPath,
            resolveSessionDirectory: args.resolveSessionDirectory,
            summaries: compactionOff ? undefined : rustToolBackends.summaries,
        }),
        ...createEidnaraMemoryTools({
            kernelClient,
            resolveProjectPath,
            resolveSessionDirectory: args.resolveSessionDirectory,
            allowedActions: eidnaraMemoryActions(pluginConfig),
        }),
    };

    const promptSurfaceRuntime =
        args.promptSurfaceRuntime ??
        createPromptSurfaceRuntime({
            warn: (message) => console.warn(`[eidnara] config warning: ${message}`),
        });
    const registration = promptSurfaceRuntime.resolveRegistration(
        args.registrationPromptSurface ?? pluginConfig.prompt_surface,
    );
    const surfacedTools = Object.fromEntries(
        Object.entries(allTools).map(([toolId, definition]) => [
            toolId,
            {
                ...definition,
                description: registration.descriptionFor(toolId, definition.description ?? ""),
            },
        ]),
    ) as Record<string, ToolDefinition>;

    for (const toolDefinition of Object.values(surfacedTools)) {
        normalizeToolArgSchemas(toolDefinition);
    }

    return surfacedTools;
}
