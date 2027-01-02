import type { ExtensionAPI, ExtensionCommandContext } from "@earendil-works/pi-coding-agent";
import type { CommandLifetimes } from "@eidnara/opencode/shared/command-lifetimes";
import {
    type DropWaitingAnswer,
    dropWaitingMessages,
    parseDropWaitingArgs,
} from "@eidnara/opencode/shared/drop-waiting";
import { FLUSH_STATUS_TIMEOUT_MS } from "@eidnara/opencode/shared/flush-answer";
import {
    type DispositionPreview,
    type KernelClientResolver,
    stateKey,
} from "@eidnara/opencode/shared/kernel-client";
import {
    listedMemory,
    memoryMarkAnswer,
    parseMemoryListArgs,
    projectMemoryReach,
    renderMemoryList,
} from "@eidnara/opencode/shared/memory-list";
import {
    formatMemoryMarkUsage,
    MEMORY_MARK_COMMAND,
    MEMORY_MARK_DESCRIPTION,
    type MemoryMarkArgs,
    type MemoryMarkOutcome,
    markableId,
    memoryMarkOperationId,
    parseMemoryMarkArgs,
    parseMemoryShowArgs,
    runMemoryMarkCommand,
} from "@eidnara/opencode/shared/memory-mark-command";
import { renderMemoryShow } from "@eidnara/opencode/shared/memory-show";
import {
    parseReturnedArgs,
    type ReturnedAnswer,
    takeSessionBack,
} from "@eidnara/opencode/shared/returned-session";
import { callDaemonSession, type DaemonSessionDeps } from "./daemon-session-routes";
import { answerCommand, type CtxStatusLevel, resolveSessionId } from "./pi-command-utils";

export const PI_MEMORY_MARK_ACTOR = "user:pi";

const NO_PROJECT =
    '## Eidnara Memory\n\nEidnara has no project for this session: its project root is your home directory, which is a project only where your user config sets "allow_home_project": true.';

/** What the session keeps of a list: its rows quote what the user said in other sessions of the project. */
const LIST_NOT_STORED = `## Eidnara Memory\n\nThe answer was shown when the command ran. It is not kept in the session, whose exports and shares would carry the memories in it. To see them again, run /${MEMORY_MARK_COMMAND} list.`;

/** What the session keeps of an answer of `show`, which quotes another session. The JSON mode has this alone, since the session keeps its events. */
const SHOW_NOT_STORED = `## Eidnara Memory\n\nWhat show answered is not kept in the session, whose exports and shares would carry what it quotes. The terminal, print mode and RPC mode show it when the command runs, and JSON mode does not. To see it, run /${MEMORY_MARK_COMMAND} show with the memory's id.`;

const DROP_LEVEL: Record<DropWaitingAnswer["kind"], CtxStatusLevel> = {
    dropped: "success",
    nothing_waits: "info",
    needs_confirmation: "warning",
    declined: "warning",
    outdated: "warning",
    no_project: "warning",
    failed: "error",
};

const RETURNED_LEVEL: Record<ReturnedAnswer["kind"], CtxStatusLevel> = {
    returned: "success",
    not_deleted: "info",
    failed: "error",
};

export interface RegisterEidnaraMemoryMarkDeps {
    /** For `drop-waiting` and `returned`, which the daemon answers on the session's own route. */
    daemon: DaemonSessionDeps;
    /** Hands in again what the session holds of the last 48 hours, as `ReturnedInput.offerAgain` says. */
    offerAgain?: (ctx: ExtensionCommandContext) => Promise<number | undefined>;
    /** The name that the session's route has, or that its next one will. */
    personOf?: (sessionId: string, projectRoot: string) => string | undefined;
    kernelClient: KernelClientResolver;
    /** Ended where the session's routes are released, which Pi does before it invalidates a command's `ctx`. */
    lifetimes: CommandLifetimes;
    /** The root of the session's project; absent where it has none, as in a home directory. */
    projectRoot: (ctx: ExtensionCommandContext) => string | undefined;
    /** Says why no message is being read for memories, when none is; an empty list shows it. */
    memoryNotice?: (ctx: ExtensionCommandContext) => string | undefined;
    /** Whether this process hands in what is said in the session. */
    offersCapture?: (ctx: ExtensionCommandContext) => boolean;
    /** The `memory.auto_inject.enabled` that this plugin loaded. */
    autoInject?: boolean;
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
            const drops = parseDropWaitingArgs(args ?? "");
            // What waits in every project of Pi needs none here, as from a session in the home directory.
            if (drops?.ok && (drops.args.all || projectRoot !== undefined)) {
                const method = "memory.capture.drop";
                const answer = await deps.lifetimes.run(sessionId, async (signal) =>
                    dropWaitingMessages({
                        args: drops.args,
                        project: projectRoot,
                        harness: "Pi",
                        call: (body) =>
                            callDaemonSession(deps.daemon, ctx, method, {
                                method,
                                session_id: sessionId,
                                ...body,
                            }),
                        isCancelled: () => signal.aborted || isCancelled(),
                        ...(ctx.hasUI
                            ? {
                                  confirm: (heading: string, question: string) =>
                                      ctx.ui.confirm(heading, question),
                              }
                            : {}),
                    }),
                );
                if (answer === undefined || isCancelled()) return;
                const { kind, text } = answer;
                const shown = { title, text, level: DROP_LEVEL[kind] };
                answerCommand(host, ctx, shown, `drop-waiting: ${kind}`, { sessionId });
                return;
            }
            const returned = parseReturnedArgs(args ?? "");
            if (returned?.ok && projectRoot !== undefined) {
                const method = "memory.capture.return";
                const answer = await deps.lifetimes.run(sessionId, async (signal) =>
                    takeSessionBack({
                        harness: "Pi",
                        sessionId,
                        projectRoot,
                        person: deps.personOf?.(sessionId, projectRoot),
                        call: () =>
                            callDaemonSession(deps.daemon, ctx, method, {
                                method,
                                session_id: sessionId,
                            }),
                        offerAgain: async () => deps.offerAgain?.(ctx),
                        isCancelled: () => signal.aborted || isCancelled(),
                    }),
                );
                if (answer === undefined || isCancelled()) return;
                const { kind, text } = answer;
                const shown = { title, text, level: RETURNED_LEVEL[kind] };
                answerCommand(host, ctx, shown, `returned: ${kind}`, { sessionId });
                return;
            }
            const asked = parseMemoryMarkArgs(args ?? "");
            if (!asked.ok && asked.help) {
                const text = formatMemoryMarkUsage(asked);
                answerCommand(host, ctx, { title, text, level: "info" }, "help");
                return;
            }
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
                        directory: ctx.cwd,
                        request: listed,
                        memoryNotice: deps.memoryNotice?.(ctx),
                        offersCapture: deps.offersCapture?.(ctx),
                        readStatus: () =>
                            callDaemonSession(
                                deps.daemon,
                                { cwd: projectRoot, signal },
                                "session.status",
                                { method: "session.status", session_id: sessionId },
                                FLUSH_STATUS_TIMEOUT_MS,
                            ),
                        autoInject: deps.autoInject,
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
            const show = parseMemoryShowArgs(args ?? "");
            if (show?.ok) {
                const shown = await deps.lifetimes.run(sessionId, (signal) => {
                    const client = deps.kernelClient({ sessionId, projectRoot });
                    const { objectId } = show;
                    return renderMemoryShow(client, projectRoot, objectId, signal, deps.autoInject);
                });
                if (shown === undefined || isCancelled()) return;
                const said = `## ${shown.title}\n\n${shown.text}`;
                const text = ctx.mode === "json" ? SHOW_NOT_STORED : said;
                const answer = { title, text, stored: SHOW_NOT_STORED, level: "info" } as const;
                answerCommand(host, ctx, answer, "showed a stored memory", { sessionId });
                return;
            }
            const malformed = [drops, returned].find((form) => form?.ok === false);
            const parsed = malformed?.ok === false ? malformed : (show ?? asked);
            if (!parsed.ok) {
                const text = formatMemoryMarkUsage(parsed);
                answerCommand(host, ctx, { title, text, level: "error" }, "invalid arguments");
                return;
            }
            const answer = await deps.lifetimes.run(sessionId, async (signal) => {
                const client = deps.kernelClient({ sessionId, projectRoot });
                const showsMemory = ctx.hasUI || ctx.mode === "print";
                const outcome = await runMemoryMarkCommand({
                    client,
                    operationId: memoryMarkOperationId(sessionId, parsed.args),
                    repeats: true,
                    actor: PI_MEMORY_MARK_ACTOR,
                    args: parsed.args,
                    isCancelled: () => signal.aborted || isCancelled(),
                    signal,
                    // Session-entry prompts use the object ID alone because the session retains the prompt text.
                    readListed: showsMemory
                        ? () => listedMemory(client, parsed.args.objectId, signal)
                        : undefined,
                    readReach: () => projectMemoryReach(client, parsed.args.objectId, signal),
                    // Without a dialog the runner asks for the confirm flag instead.
                    ...(ctx.hasUI
                        ? {
                              confirm: (preview: DispositionPreview, question: string) =>
                                  ctx.ui.confirm(
                                      `Apply ${preview.event} to ${markableId(preview.object_id)}`,
                                      question,
                                  ),
                          }
                        : {}),
                });
                const said = await memoryMarkAnswer({ client, outcome, args: parsed.args, signal });
                if (signal.aborted) return undefined;
                return { outcome, ...(showsMemory ? said : { text: said.stored ?? said.text }) };
            });
            // The session that asked is gone, so there is no transcript to answer into.
            if (answer === undefined || isCancelled()) return;
            const { outcome, ...shown } = answer;
            answerCommand(
                host,
                ctx,
                { title, ...shown, level: outcomeLevel(outcome) },
                loggedOutcome(parsed.args, outcome),
                { sessionId, outcome },
            );
        },
    });
}
