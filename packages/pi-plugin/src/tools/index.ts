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
import { withToolOutput } from "@eidnara/opencode/tools/eidnara-search/constants";
import type { SummarySearch } from "@eidnara/opencode/tools/eidnara-search/session-summaries";
import type { EidnaraSearchToolDeps } from "@eidnara/opencode/tools/eidnara-search/types";
import { untilAPause } from "@eidnara/opencode/tools/light-descriptions";
import type { PiRustToolBackends } from "../rust-tool-backends";
import { createEidnaraMemoryTool, type EidnaraMemoryToolDeps } from "./eidnara-memory";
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
    /** Whether the agent has `eidnara_reduce` without summaries, by the configuration of the start. */
    editsAlone?: boolean;
    /**
     * Whether Eidnara folds the sessions of a project, asked at each search: a session can move to another project, and a
     * tool is registered once. Without it, each one counts as folded.
     */
    foldsIn?: (projectRoot: string) => boolean;
    promptSurface?: PromptSurfaceConfig;
    /** The actions of eidnara_memory; the default ones where it is left out. */
    memoryActions?: readonly EidnaraMemoryAction[];
    /** Why capture is off for a project, asked at a call of eidnara_memory that is refused. */
    captureOff?: EidnaraMemoryToolDeps["captureOff"];
    /** Whether the user's file names a person, which eidnara_memory's description and schema show. */
    namesPerson?: boolean;
    promptSurfaceRuntime?: PromptSurfaceRuntime;
    /** The loader's member of a project, for `eidnara_search`. */
    withholdsResults: (projectRoot: string) => boolean;
    /** For `eidnara_search`. The context researcher's child leaves it out, since its models are its own. */
    toolOutput?: EidnaraSearchToolDeps["toolOutput"];
    /** Whether the configuration of the start offers what tools printed. */
    offersToolOutput?: boolean;
}

/** `search`, and no summary for a project in which Eidnara folds no session. */
function whereItFolds(
    search: SummarySearch | undefined,
    foldsIn: (projectRoot: string) => boolean,
): SummarySearch | undefined {
    const none = { content: [{ type: "text", text: "[]" }] };
    return search && (async (request) => (foldsIn(request.projectRoot) ? search(request) : none));
}

/** The instances of the extension that leave `eidnara_memory` out, so that one in Pi's registry is another extension's. */
const withoutOwnMemory = new WeakSet<ExtensionAPI>();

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
    const edited = opts.editsAlone ? untilAPause : (text: string) => text;
    const told = (text: string) => edited(opts.offersToolOutput ? withToolOutput(text) : text);
    const surfaceTool = <T extends { name: string; description: string }>(definition: T): T => ({
        ...definition,
        description: told(
            registration.descriptionFor(definition.name, asOffered(definition.description)),
        ),
    });

    pi.registerTool(
        surfaceTool(
            createEidnaraSearchTool(
                {
                    kernelClient: opts.kernelClient,
                    resolveProjectPath,
                    summaries: whereItFolds(
                        opts.rustToolBackends.summaries,
                        opts.foldsIn ?? (() => true),
                    ),
                    withholdsResults: opts.withholdsResults,
                    toolOutput: opts.toolOutput,
                    hasGet: () => hostKeepsTool(pi, "eidnara_memory"),
                },
                opts.offersToolOutput,
            ),
        ),
    );

    if (opts.memoryToolEnabled === false) withoutOwnMemory.add(pi);
    if (opts.memoryToolEnabled !== false) {
        pi.registerTool(
            surfaceTool(
                createEidnaraMemoryTool({
                    kernelClient: opts.kernelClient,
                    resolveProjectPath,
                    allowedActions: opts.memoryActions,
                    captureOff: opts.captureOff,
                    namesPerson: opts.namesPerson,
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
const PI_BUILTIN_TOOLS = ["read", "bash", "powershell", "edit", "write", "grep", "find", "ls"];

/**
 * Those of the four that Eidnara registered, that Pi's registry lists and that are not active. A registry that lists no
 * tool leaves none. With compaction off `eidnara_reduce` is not registered, nor `eidnara_memory` with memory off in the
 * user's own file, and one in the registry is another extension's.
 */
export function inactiveTools(pi: ExtensionAPI, compactionOff: boolean): string[] {
    if (!pi.getAllTools?.().length) return [];
    const own = LOAD_TIME_TOOLS.filter((name) => !compactionOff || name !== "eidnara_reduce");
    if (withoutOwnMemory.has(pi)) own.splice(own.indexOf("eidnara_memory"), 1);
    return own.filter((name) => hostKeepsTool(pi, name) && !pi.getActiveTools().includes(name));
}

/** The entry in the session's file that says of a removal of `eidnara_memory` that memory was off at the opening. */
const MEMORY_TOOL_LEFT_OUT = "eidnara-memory-tool-left-out";

/**
 * Those of the four that are `on` by the session's branch, or that it had and has not had since: `leftOut` at an opening
 * with memory off, by the entry above ahead of the message that took the tool, with no other system message between, or
 * `lost`. The record of a loss names no cause, so it is told by the form that an opening without Eidnara leaves: behind the
 * message that took one, none of Eidnara's tools was on any more, and none of Pi's own had gone with them; a plan mode
 * takes some of those too. A step with Eidnara loaded that takes all of its tools that were on leaves the same form. Pi
 * writes a changed declaration as a removal and an addition in one message, which takes nothing.
 */
function toolsIn(wanted: "on" | "lost" | "leftOut", ctx: ExtensionContext): string[] {
    const branch = ctx.sessionManager.getBranch();
    // A file that lacks a line gives a branch from behind the gap, and what was on ahead of it is not known. An entry on
    // memory and the removal behind it stand there both.
    if (wanted === "lost" && branch[0]?.parentId) return [];
    // The record of a todowrite is Eidnara's where it is declared as Eidnara's is, whoever has the name at this opening.
    const own = createTodowriteTool().description;
    const on = new Set<string>();
    const lost = new Set<string>();
    const leftOut = new Set<string>();
    let isMarked = false;
    for (const entry of branch) {
        if (entry.type === "custom" && entry.customType === MEMORY_TOOL_LEFT_OUT) isMarked = true;
        // Pi writes the removal ahead of the prompt that found it, so behind a turn the entry waits for none.
        if (entry.type === "message" && entry.message.role === "user") isMarked = false;
        if (entry.type !== "message" || entry.message.role !== "system") continue;
        const removed = entry.message.toolsRemoved?.some(({ name }) => name === "eidnara_memory");
        const before = [...on];
        for (const { name } of entry.message.toolsRemoved ?? []) on.delete(name);
        for (const { name, description } of entry.message.toolsAdded ?? []) {
            if (name === TODO_TOOL_NAME && description !== own) continue;
            on.add(name);
            lost.delete(name);
            leftOut.delete(name);
        }
        if (isMarked && removed && !on.has("eidnara_memory")) leftOut.add("eidnara_memory");
        isMarked = false;
        if ([...LOAD_TIME_TOOLS, TODO_TOOL_NAME].some((name) => on.has(name))) continue;
        const gone = before.filter((name) => !on.has(name) && !leftOut.has(name));
        if (gone.some((name) => PI_BUILTIN_TOOLS.includes(name))) continue;
        for (const name of gone) lost.add(name);
    }
    return LOAD_TIME_TOOLS.filter((name) => ({ on, lost, leftOut })[wanted].has(name));
}

/**
 * For the start of a prompt in an opening that leaves `eidnara_memory` out. Pi removes the tool there where the branch
 * still holds it, and this writes the entry ahead of that. A step in the tree can go back to where the branch holds it.
 * Where another extension's tool of that name is on, Pi removes none.
 */
export function markMemoryToolLeftOut(pi: ExtensionAPI, ctx: ExtensionContext): void {
    if (pi.getActiveTools().includes("eidnara_memory")) return;
    if (toolsIn("on", ctx).includes("eidnara_memory")) pi.appendEntry(MEMORY_TOOL_LEFT_OUT);
}

/**
 * Turns on again the tools that the session's record shows as lost, or the one that it shows as left out with memory off,
 * and answers with those that are active behind it. Pi restores a session's tools ahead of its start and leaves off each
 * one that the branch removed and has not added again. The switches are those of Pi's command line, whose last `--tools`
 * ahead of a bare `--` counts; a program that opens a session by Pi's SDK can switch a tool off unseen. A `-name` keeps a
 * tool off, also behind a step in the tree, where Pi itself goes by the record alone. At a start Pi has turned on what a
 * `+name` adds, so such a tool that is off was switched off since.
 */
export function giveBackTools(
    pi: ExtensionAPI,
    ctx: ExtensionContext,
    wanted: "lost" | "leftOut",
    opening: { isStart: boolean; compactionOff: boolean },
    argv: readonly string[] = process.argv,
): string[] {
    const words = argv.slice(0, [...argv, "--"].indexOf("--"));
    const list = words.filter((_, at) => ["--tools", "-t"].includes(words[at - 1] ?? "")).at(-1);
    const switches = list?.split(",").map((entry) => entry.trim()) ?? [];
    const inactive = inactiveTools(pi, opening.compactionOff).filter((name) => {
        const last = switches.filter((entry) => entry.slice(1) === name).at(-1);
        return opening.isStart ? last === undefined : !last?.startsWith("-");
    });
    const taken = inactive.length > 0 ? toolsIn(wanted, ctx) : [];
    const back = inactive.filter((name) => taken.includes(name));
    if (back.length === 0) return [];
    pi.setActiveTools([...pi.getActiveTools(), ...back]);
    return back.filter((name) => pi.getActiveTools().includes(name));
}
