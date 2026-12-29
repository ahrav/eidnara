/**
 *
 * The shared guidance advertises a tool only when Pi registers it.
 * If guidance advertises an unregistered tool, Pi returns "tool not found" when the agent invokes it.
 *
 * `eidnara_note` is omitted for `--no-session` child processes because it resolves to the ephemeral child session.
 */

import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { resolveProjectIdentityForSession } from "@eidnara/opencode/features/context/project-identity";
import type { KernelClientResolver } from "@eidnara/opencode/shared/kernel-client";
import type { PromptSurfaceConfig } from "@eidnara/opencode/shared/prompt-surface";
import type { PromptSurfaceRuntime } from "@eidnara/opencode/shared/prompt-surface-runtime";
import { createPromptSurfaceRuntime } from "@eidnara/opencode/shared/prompt-surface-runtime";
import type { EidnaraMemoryAction } from "@eidnara/opencode/tools/eidnara-memory/types";
import { withoutMemoryTool } from "@eidnara/opencode/tools/eidnara-note/constants";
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
    /** The resolver uses the user-level home-project setting to resolve the current directory's project identity. */
    resolveProjectIdentity?: (ctx: { cwd: string }) => string | undefined;
    /** `memoryToolEnabled=false` omits `eidnara_memory` from the registered surface.
     * The context_researcher needs read-only `eidnara_search`; the main agent keeps `eidnara_memory` unless the user's own
     * file turned memory off. */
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
    const asOffered = opts.memoryToolEnabled === false ? withoutMemoryTool : (text: string) => text;
    const surfaceTool = <T extends { name: string; description: string }>(definition: T): T => ({
        ...definition,
        description: registration.descriptionFor(
            definition.name,
            asOffered(definition.description),
        ),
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
                    resolveProjectPath,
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

/** The tools that `registerEidnaraTools` registers while Pi loads the extension, in that order. */
const LOAD_TIME_TOOLS = ["eidnara_search", "eidnara_memory", "eidnara_note", "eidnara_reduce"];

/** The tools that Pi builds in, the same from 1.8.0 to 1.12.0. Those of its built-in extensions are not among them. */
const PI_TOOLS = ["read", "bash", "powershell", "edit", "write", "grep", "find", "ls"];

/** Those of the four that Pi's registry lists and that are not active. A registry that lists no tool leaves none. */
export function inactiveTools(pi: ExtensionAPI): string[] {
    if (!pi.getAllTools?.().length) return [];
    return LOAD_TIME_TOOLS.filter(
        (name) => hostKeepsTool(pi, name) && !pi.getActiveTools().includes(name),
    );
}

/** The entry in the session's file that says of a removal of `eidnara_memory` that memory was off at the opening. */
const MEMORY_TOOL_LEFT_OUT = "eidnara-memory-tool-left-out";

type ToolState = "on" | "off" | "lost" | "leftOut";

/**
 * Those of the four that are in the state `wanted` by the session's branch. One is `lost` where an opening without Eidnara
 * took it and nothing has turned it on since: the message that took it took every tool of Eidnara's that was active, and
 * none of Pi's own. A plan mode takes some of those too. `eidnara_memory` is `leftOut` where the entry above stands ahead
 * of the message that took it, with no other system message between. Pi writes a changed declaration as a removal and an
 * addition in one message, which takes nothing.
 */
function toolsIn(wanted: ToolState, pi: ExtensionAPI, ctx: ExtensionContext): string[] {
    // A todowrite that is switched off in this opening can have been Eidnara's in an earlier one.
    const ours = isTodowriteTaken(pi) ? LOAD_TIME_TOOLS : [...LOAD_TIME_TOOLS, TODO_TOOL_NAME];
    const state = new Map<string, ToolState>();
    let isMarked = false;
    for (const entry of ctx.sessionManager.getBranch()) {
        if (entry.type === "custom" && entry.customType === MEMORY_TOOL_LEFT_OUT) isMarked = true;
        if (entry.type !== "message" || entry.message.role !== "system") continue;
        const added = entry.message.toolsAdded?.map((tool) => tool.name) ?? [];
        const removed = entry.message.toolsRemoved?.map((tool) => tool.name) ?? [];
        const gone = removed.filter((name) => !added.includes(name));
        const isLoss =
            ours.every((name) => gone.includes(name) || state.get(name) !== "on") &&
            !PI_TOOLS.some((name) => gone.includes(name));
        for (const name of gone) state.set(name, isLoss ? "lost" : "off");
        if (isMarked && gone.includes("eidnara_memory")) state.set("eidnara_memory", "leftOut");
        for (const name of added) state.set(name, "on");
        isMarked = false;
    }
    return LOAD_TIME_TOOLS.filter((name) => state.get(name) === wanted);
}

/**
 * For the start of a prompt in an opening that leaves `eidnara_memory` out. Pi removes the tool there where the branch
 * still holds it, and this writes the entry ahead of that. A step in the tree can go back to where the branch holds it.
 */
export function markMemoryToolLeftOut(pi: ExtensionAPI, ctx: ExtensionContext): void {
    if (toolsIn("on", pi, ctx).includes("eidnara_memory")) pi.appendEntry(MEMORY_TOOL_LEFT_OUT);
}

/**
 * Turns on again the tools that the session lost at an opening without Eidnara, or the one that an opening with memory off
 * left out, and answers with those that are active behind it. Pi restores a session's tools ahead of its start and leaves
 * off each one that the branch removed and has not added again. A tool that a `-name` of this opening's `--tools` removes
 * stays off; of two such lists Pi takes the last.
 */
export function giveBackTools(
    pi: ExtensionAPI,
    ctx: ExtensionContext,
    gone: "lost" | "leftOut",
    argv: readonly string[] = process.argv,
): string[] {
    const inactive = inactiveTools(pi);
    if (inactive.length === 0) return [];
    const list = argv.filter((_, at) => ["--tools", "-t"].includes(argv[at - 1] ?? "")).at(-1);
    const switches = list?.split(",").map((entry) => entry.trim()) ?? [];
    const taken = toolsIn(gone, pi, ctx);
    const back = inactive.filter((name) => taken.includes(name) && !switches.includes(`-${name}`));
    if (back.length === 0) return [];
    pi.setActiveTools([...pi.getActiveTools(), ...back]);
    return back.filter((name) => pi.getActiveTools().includes(name));
}
