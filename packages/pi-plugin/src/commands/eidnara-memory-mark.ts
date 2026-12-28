import type { ExtensionAPI, ExtensionCommandContext } from "@earendil-works/pi-coding-agent";
import { configuredPrincipalName } from "@eidnara/opencode/hooks/context/module-transport";
import type { CommandLifetimes } from "@eidnara/opencode/shared/command-lifetimes";
import {
    type DispositionPreview,
    type KernelClientResolver,
    stateKey,
} from "@eidnara/opencode/shared/kernel-client";
import {
    parseMemoryListArgs,
    projectMemoryReach,
    renderMemoryList,
} from "@eidnara/opencode/shared/memory-list";
import {
    formatMemoryMarkConfirmation,
    formatMemoryMarkOutcome,
    MEMORY_MARK_COMMAND,
    MEMORY_MARK_DESCRIPTION,
    type MemoryMarkArgs,
    type MemoryMarkOutcome,
    markableId,
    memoryMarkOperationId,
    parseMemoryMarkArgs,
    runMemoryMarkCommand,
} from "@eidnara/opencode/shared/memory-mark-command";
import { answerCommand, type CtxStatusLevel, resolveSessionId } from "./pi-command-utils";

export const PI_MEMORY_MARK_ACTOR = "user:pi";

const NO_PROJECT =
    '## Eidnara Memory\n\nEidnara has no project for this session: its project root is your home directory, which is a project only where your user config sets "allow_home_project": true.';

/** What the session keeps of a list: its rows quote what the user said in other sessions of the project. */
const LIST_NOT_STORED = `## Eidnara Memory\n\nThe answer was shown when the command ran. It is not kept in the session, whose exports and shares would carry the memories in it. To see them again, run /${MEMORY_MARK_COMMAND} list.`;

export interface RegisterEidnaraMemoryMarkDeps {
    kernelClient: KernelClientResolver;
    /** Ended where the session's routes are released, which Pi does before it invalidates a command's `ctx`. */
    lifetimes: CommandLifetimes;
    /** The root of the session's project; absent where it has none, as in a home directory. */
    projectRoot: (ctx: ExtensionCommandContext) => string | undefined;
    /** Says why no message is being read for memories, when none is; an empty list shows it. */
    memoryNotice?: (ctx: ExtensionCommandContext) => string | undefined;
    /** Whether Pi draws the entries that this plugin stores: what the registration of their renderer answered. */
    drawsEntries: boolean;
}

/** What the log keeps of a mark. The reply names the memory and the evidence, and `doctor --issue` posts the log. */
function loggedOutcome(args: MemoryMarkArgs, outcome: MemoryMarkOutcome): string {
    const refused =
        outcome.kind === "refused" ? ` at the ${outcome.step}, ${stateKey(outcome.state)}` : "";
    return `${args.event}: ${outcome.kind}${refused}`;
}

function outcomeLevel(outcome: MemoryMarkOutcome): CtxStatusLevel {
    switch (outcome.kind) {
        case "applied":
            return outcome.replayed ? "info" : "success";
        case "unchanged":
            return "success";
        case "refused":
            return "error";
        default:
            return "warning";
    }
}

export function registerEidnaraMemoryMarkCommand(
    pi: ExtensionAPI,
    deps: RegisterEidnaraMemoryMarkDeps,
): void {
    const title = `/${MEMORY_MARK_COMMAND}`;
    const host = { pi, drawsEntries: deps.drawsEntries };
    pi.registerCommand(MEMORY_MARK_COMMAND, {
        description: MEMORY_MARK_DESCRIPTION,
        handler: async (args, ctx) => {
            const sessionId = resolveSessionId(ctx);
            if (!sessionId) {
                const text = `## ${title}\n\nNo active Pi session is available.`;
                answerCommand(host, ctx, { title, text, level: "error" }, "no active session");
                return;
            }
            // Pi invalidates a command's `ctx` when its session is replaced or reloaded, so reading it throws once the invoking session is gone; a commit after that would reopen the closed session's daemon route.
            const isCancelled = (): boolean => {
                try {
                    return resolveSessionId(ctx) !== sessionId;
                } catch {
                    return true;
                }
            };
            const projectRoot = deps.projectRoot(ctx);
            if (projectRoot === undefined) {
                answerCommand(
                    host,
                    ctx,
                    { title, text: NO_PROJECT, level: "warning" },
                    "no project",
                );
                return;
            }
            const listed = parseMemoryListArgs(args ?? "");
            if (listed) {
                const list = await deps.lifetimes.run(sessionId, (signal) =>
                    renderMemoryList({
                        client: deps.kernelClient({ sessionId, projectRoot }),
                        projectRoot,
                        request: listed,
                        memoryNotice: deps.memoryNotice?.(ctx),
                        principal: configuredPrincipalName(),
                        signal,
                    }),
                );
                if (list === undefined || isCancelled()) return;
                answerCommand(
                    host,
                    ctx,
                    {
                        title,
                        text: `## ${list.title}\n\n${list.text}`,
                        stored: LIST_NOT_STORED,
                        level: "info",
                    },
                    "listed stored memories",
                    { sessionId },
                );
                return;
            }
            const parsed = parseMemoryMarkArgs(args ?? "");
            if (!parsed.ok) {
                const text = `## Eidnara Memory: Invalid Arguments\n\n${parsed.message}`;
                answerCommand(host, ctx, { title, text, level: "error" }, "invalid arguments");
                return;
            }
            const answered = await deps.lifetimes.run(sessionId, async (signal) => {
                const client = deps.kernelClient({ sessionId, projectRoot });
                // Read ahead of the mark: a memory that the mark takes out is served no more.
                const reach = await projectMemoryReach({
                    client,
                    objectId: parsed.args.objectId,
                    principal: configuredPrincipalName(),
                    signal,
                });
                if (signal.aborted) return undefined;
                const marked = await runMemoryMarkCommand({
                    client,
                    operationId: memoryMarkOperationId(sessionId, parsed.args),
                    repeats: true,
                    actor: PI_MEMORY_MARK_ACTOR,
                    args: parsed.args,
                    isCancelled: () => signal.aborted || isCancelled(),
                    signal,
                    // Without a dialog the runner asks for the confirm flag instead.
                    ...(ctx.hasUI
                        ? {
                              confirm: (preview: DispositionPreview) =>
                                  ctx.ui.confirm(
                                      `Apply ${preview.event} to ${markableId(preview.object_id)}`,
                                      formatMemoryMarkConfirmation(preview, reach),
                                  ),
                          }
                        : {}),
                });
                return signal.aborted ? undefined : { marked, reach };
            });
            // The session that asked is gone, so there is no transcript to answer into.
            if (answered === undefined || isCancelled()) return;
            const { marked: outcome, reach } = answered;
            const text = formatMemoryMarkOutcome(outcome, parsed.args, reach);
            answerCommand(
                host,
                ctx,
                { title, text, level: outcomeLevel(outcome) },
                loggedOutcome(parsed.args, outcome),
                { sessionId, outcome },
            );
        },
    });
}
