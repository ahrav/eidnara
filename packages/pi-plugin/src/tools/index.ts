/**
 *
 * The shared guidance advertises a tool only when Pi registers it.
 * If guidance advertises an unregistered tool, Pi returns "tool not found" when the agent invokes it.
 *
 * `eidnara_note` is omitted for `--no-session` child processes because it resolves to the ephemeral child session.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { resolveProjectIdentityForSession } from "@eidnara/opencode/features/context/project-identity";
import type { KernelClientResolver } from "@eidnara/opencode/shared/kernel-client";
import type { PromptSurfaceConfig } from "@eidnara/opencode/shared/prompt-surface";
import type { PromptSurfaceRuntime } from "@eidnara/opencode/shared/prompt-surface-runtime";
import { createPromptSurfaceRuntime } from "@eidnara/opencode/shared/prompt-surface-runtime";
import type { EidnaraMemoryAction } from "@eidnara/opencode/tools/eidnara-memory/types";
import type { SummarySearch } from "@eidnara/opencode/tools/eidnara-search/session-summaries";
import type { PiRustToolBackends } from "../rust-tool-backends";
import { createEidnaraMemoryTool } from "./eidnara-memory";
import { createEidnaraNoteTool } from "./eidnara-note";
import { createEidnaraReduceTool } from "./eidnara-reduce";
import { createEidnaraSearchTool } from "./eidnara-search";
import { registerTodosCommand, TODO_TOOL_NAME } from "./todo-view-pi";
import { createTodowriteTool } from "./todowrite";

export interface RegisterToolsOptions {
    /** Serves `eidnara_memory` and the `memory` source of `eidnara_search`. */
    kernelClient: KernelClientResolver;
    /** Serves `eidnara_reduce` and `eidnara_note` through the daemon facades. */
    rustToolBackends: PiRustToolBackends;
    /** Answers by the user-level home-project setting whether the current directory has a project: any text where it has one, which `eidnara_note` sends as the project's name where `resolveNoteProject` is absent. */
    resolveProjectIdentity?: (ctx: { cwd: string }) => string | undefined;
    /** The project's name that `eidnara_note` sends the daemon as `memory_project`. Naming a repository walks its Git history, so it is asked at a note alone. */
    resolveNoteProject?: (ctx: { cwd: string }) => string | undefined;
    /** `memoryToolEnabled=false` omits `eidnara_memory` from the registered surface.
     * The context_researcher needs read-only `eidnara_search`; the main agent keeps `eidnara_memory`. */
    memoryToolEnabled?: boolean;
    /** `sessionScopedToolsDisabled=true` omits `eidnara_note` from the registered surface.
     * `--no-session` context_researcher children set `sessionScopedToolsDisabled`.
     * In `--no-session` children, `eidnara_note` resolves `ctx.sessionManager.getSessionId()` to the ephemeral child session. */
    sessionScopedToolsDisabled?: boolean;
    /**
     * Whether Pi is still loading its extensions. It ends at its start where two of them bring a tool of one name by then,
     * and other extensions have a `todowrite` too, so that one waits for `session_start`.
     */
    isLoading?: boolean;
    todowriteEnabled?: boolean;
    /** Main Pi entry registers /todos; lean subagent entries keep commands off. */
    todowriteCommandEnabled?: boolean;
    /** `compactionOff=true` omits `eidnara_reduce` while leaving the other Pi tools available. */
    compactionOff?: boolean;
    /**
     * Whether Eidnara folds the sessions of a project, asked at each search: a session can move to another project, and a
     * tool is registered once. Without it, each one counts as folded.
     */
    foldsIn?: (projectRoot: string) => boolean;
    promptSurface?: PromptSurfaceConfig;
    /** The actions of eidnara_memory; the default ones where it is left out. */
    memoryActions?: readonly EidnaraMemoryAction[];
    promptSurfaceRuntime?: PromptSurfaceRuntime;
}

/** `search`, and no summary for a project in which Eidnara folds no session. */
function whereItFolds(
    search: SummarySearch | undefined,
    foldsIn: (projectRoot: string) => boolean,
): SummarySearch | undefined {
    const none = { content: [{ type: "text", text: "[]" }] };
    return search && (async (request) => (foldsIn(request.projectRoot) ? search(request) : none));
}

export function registerEidnaraTools(pi: ExtensionAPI, opts: RegisterToolsOptions): void {
    const resolveProjectPath = opts.resolveProjectIdentity
        ? (directory: string) => opts.resolveProjectIdentity?.({ cwd: directory })
        : (directory: string) => resolveProjectIdentityForSession(directory);
    const promptSurfaceRuntime =
        opts.promptSurfaceRuntime ??
        createPromptSurfaceRuntime({
            userConfigDirectory: process.cwd(),
            warn: (message) => console.warn(`[eidnara][pi] config warning: ${message}`),
        });
    const registration = promptSurfaceRuntime.resolveRegistration(opts.promptSurface);
    const surfaceTool = <T extends { name: string; description: string }>(definition: T): T => ({
        ...definition,
        description: registration.descriptionFor(definition.name, definition.description),
    });

    pi.registerTool(
        surfaceTool(
            createEidnaraSearchTool({
                kernelClient: opts.kernelClient,
                resolveProjectPath,
                summaries: whereItFolds(
                    opts.rustToolBackends.summaries,
                    opts.foldsIn ?? (() => true),
                ),
            }),
        ),
    );

    if (opts.memoryToolEnabled !== false) {
        pi.registerTool(
            surfaceTool(
                createEidnaraMemoryTool({
                    kernelClient: opts.kernelClient,
                    resolveProjectPath,
                    allowedActions: opts.memoryActions,
                }),
            ),
        );
    }

    // `eidnara_note` resolves the ephemeral child session in `--no-session` children, so omit it to prevent orphaned notes.
    if (!opts.sessionScopedToolsDisabled) {
        pi.registerTool(
            surfaceTool(
                createEidnaraNoteTool({
                    resolveProjectPath: opts.resolveNoteProject
                        ? (directory: string) => opts.resolveNoteProject?.({ cwd: directory })
                        : resolveProjectPath,
                    rustToolBackends: opts.rustToolBackends,
                }),
            ),
        );
    }

    if (opts.todowriteEnabled !== false) {
        if (opts.isLoading) pi.on("session_start", () => registerTodowrite(pi));
        else registerTodowrite(pi);
        if (opts.todowriteCommandEnabled !== false) {
            registerTodosCommand(pi);
        }
    }

    if (!opts.sessionScopedToolsDisabled && !opts.compactionOff) {
        pi.registerTool(
            surfaceTool(createEidnaraReduceTool({ rustToolBackends: opts.rustToolBackends })),
        );
    }
}

const withOwnTodowrite = new WeakSet<Pick<ExtensionAPI, "getAllTools">>();

/** Whether another extension has a tool with the name of the task list. */
export function isTodowriteTaken(pi: Pick<ExtensionAPI, "getAllTools">): boolean {
    const listed = pi.getAllTools?.() ?? [];
    return !withOwnTodowrite.has(pi) && listed.some((tool) => tool.name === TODO_TOOL_NAME);
}

/**
 * The task list, once for each instance of the extension and only where its name is free: of two tools with one name Pi
 * takes that of the extension it loaded first, and that one can be ours.
 */
function registerTodowrite(pi: ExtensionAPI): void {
    if (withOwnTodowrite.has(pi) || isTodowriteTaken(pi)) return;
    pi.registerTool(createTodowriteTool());
    withOwnTodowrite.add(pi);
}

/**
 * Whether the session's `todowrite` is Eidnara's. For one of another extension the daemon writes no call into the history,
 * since its arguments can have another shape.
 */
export function keepsOwnTodowrite(pi: Pick<ExtensionAPI, "getAllTools">): boolean {
    return withOwnTodowrite.has(pi) && hostKeepsTool(pi, TODO_TOOL_NAME);
}

/**
 * Whether the tool `name` is in the host's registry. The record KD-E04 of
 * `docs/properties/fold-authority/catalog.md` says what Pi's `--tools` and `--exclude-tools` leave
 * there. The registry is asked and not the active tools, which a plan mode switches within a session.
 * It can fill while a pass waits for the daemon, as when an MCP server connects, so each attempt of a
 * pass asks anew.
 *
 * A pass whose `tool_present`, the answer for `eidnara_reduce`, differs from the one before makes the
 * daemon rebuild the front of the request once. The answer for todowrite starts no rebuild.
 *
 * A host that lists no tool counts as keeping every one: such a run adds no output to reduce. A session
 * continued without tools keeps the marks, and can still get the reminder on output from before. A host
 * can list bare names.
 */
export function hostKeepsTool(pi: Pick<ExtensionAPI, "getAllTools">, name: string): boolean {
    const listed: readonly unknown[] = pi.getAllTools?.() ?? [];
    return (
        listed.length === 0 ||
        listed.some((tool) => tool === name || (tool as { name?: unknown } | null)?.name === name)
    );
}
