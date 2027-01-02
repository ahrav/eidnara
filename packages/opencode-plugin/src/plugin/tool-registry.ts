import type { ToolDefinition } from "@opencode-ai/plugin";
import type { EidnaraPluginConfig } from "../config";
import { isCompactionEnabled, isEditsAlone, isReduceOffered } from "../config/agent-disable";
import { resolveProjectIdentityForSession } from "../features/context/project-identity";
import { kernelClientResolver } from "../hooks/context/kernel-transport";
import type { SessionDirectoryResolver } from "../hooks/context/session-directory";
import { projectConfigDisabled } from "../shared/conflict-detector";
import { log } from "../shared/logger";
import { captureNoStands, captureOffCause, memoryToolLeftOut } from "../shared/memory-capture";
import type { PromptSurfaceConfig } from "../shared/prompt-surface";
import type { PromptSurfaceRuntime } from "../shared/prompt-surface-runtime";
import { createPromptSurfaceRuntime } from "../shared/prompt-surface-runtime";
import { answersAt } from "../shared/request-answers";
import { createEidnaraMemoryTools, eidnaraMemoryActions } from "../tools/eidnara-memory";
import { createEidnaraNoteTools } from "../tools/eidnara-note";
import { withoutMemoryTool } from "../tools/eidnara-note/constants";
import { createEidnaraReduceTools } from "../tools/eidnara-reduce";
import { createEidnaraSearchTools } from "../tools/eidnara-search";
import { untilAPause } from "../tools/light-descriptions";
import { normalizeToolArgSchemas } from "./normalize-tool-arg-schemas";
import type { RustToolBackends } from "./rust-tool-backends";

/** Tool ids the registry omits when `isReduceOffered` is false. */
const COMPACTION_OFF_REMOVED_TOOL_IDS = ["eidnara_reduce"] as const;

export function getCompactionOffRemovedToolIds(): readonly string[] {
    return COMPACTION_OFF_REMOVED_TOOL_IDS;
}

export function createToolRegistry(args: {
    /** The directory that `pluginConfig` is the load of. */
    directory: string;
    /** The directory of each session, by its id, that OpenCode has named. */
    named: ReadonlyMap<string, string>;
    /** The directory that each session's calls to OpenCode and its text go by, once it is held to one. */
    pinned?: ReadonlyMap<string, string>;
    pluginConfig: EidnaraPluginConfig;
    rustToolBackends: RustToolBackends;
    /** Aborted when the instance ends; the memory tools begin no daemon call behind that. */
    lifetime?: AbortSignal;
    resolveSessionDirectory?: SessionDirectoryResolver;
    promptSurfaceRuntime?: PromptSurfaceRuntime;
    registrationPromptSurface?: PromptSurfaceConfig;
    /** The loader's member, for `eidnara_search`, and for what a write says. */
    withholdsResults: boolean;
    /** The messages of a session as OpenCode has stored them. */
    messagesOf?: (sessionId: string) => Promise<unknown>;
}): Record<string, ToolDefinition> {
    const { pluginConfig, rustToolBackends } = args;

    if (pluginConfig.enabled !== true) {
        return {};
    }

    const compactionOff = !isCompactionEnabled(pluginConfig);

    const resolveProjectPath = (directory: string) =>
        resolveProjectIdentityForSession(directory, pluginConfig.allow_home_project);

    // Registration does not depend on daemon state; each call resolves its own client.
    const kernelClient = kernelClientResolver(pluginConfig, args.lifetime);
    const answers = args.withholdsResults
        ? (session: string, call: string | undefined) =>
              answersAt(session, call, () => args.messagesOf?.(session))
        : undefined;
    const allTools: Record<string, ToolDefinition> = {
        ...(isReduceOffered(pluginConfig) ? createEidnaraReduceTools({ rustToolBackends }) : {}),
        ...createEidnaraNoteTools({ rustToolBackends, answersAt: answers }),
        ...createEidnaraSearchTools({
            kernelClient,
            resolveProjectPath,
            resolveSessionDirectory: args.resolveSessionDirectory,
            summaries: compactionOff ? undefined : rustToolBackends.summaries,
            withholdsResults: () => args.withholdsResults,
        }),
        ...createEidnaraMemoryTools({
            kernelClient,
            resolveProjectPath,
            resolveSessionDirectory: args.resolveSessionDirectory,
            allowedActions: eidnaraMemoryActions(pluginConfig),
            // As the hook's gate has it (`captureDisabled` in `hook.ts`): a no that its file no longer says is lifted. The
            // session's own directory is asked, and not the tool's, which is the root of the checkout around it.
            captureOff: (session) =>
                (captureNoStands(
                    pluginConfig,
                    args.directory,
                    args.named.get(session),
                    args.pinned?.get(session),
                ) &&
                    captureOffCause(pluginConfig)) ||
                (projectConfigDisabled() ? "OPENCODE_DISABLE_PROJECT_CONFIG is set" : undefined),
            namesPerson: pluginConfig.principal !== undefined,
            answersAt: answers,
        }),
    };
    const memoryLeftOut = memoryToolLeftOut(pluginConfig);
    if (memoryLeftOut) {
        log(`[eidnara] ${memoryLeftOut}`);
        delete allTools.eidnara_memory;
        const { eidnara_note: note } = allTools;
        note.description = withoutMemoryTool(note.description);
    }

    const promptSurfaceRuntime =
        args.promptSurfaceRuntime ??
        createPromptSurfaceRuntime({
            warn: (message) => console.warn(`[eidnara] config warning: ${message}`),
        });
    const registration = promptSurfaceRuntime.resolveRegistration(
        args.registrationPromptSurface ?? pluginConfig.prompt_surface,
    );
    const told = isEditsAlone(pluginConfig) ? untilAPause : (text: string) => text;
    const surfacedTools = Object.fromEntries(
        Object.entries(allTools).map(([toolId, definition]) => [
            toolId,
            {
                ...definition,
                description: told(
                    registration.descriptionFor(toolId, definition.description ?? ""),
                ),
            },
        ]),
    ) as Record<string, ToolDefinition>;

    for (const toolDefinition of Object.values(surfacedTools)) {
        normalizeToolArgSchemas(toolDefinition);
    }

    return surfacedTools;
}
