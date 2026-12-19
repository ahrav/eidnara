import type { ExtensionAPI, ExtensionCommandContext } from "@earendil-works/pi-coding-agent";
import { CancellableLoader } from "@earendil-works/pi-tui";
import { parseWrapupArgs, WRAPUP_CANCELLED } from "@eidnara/opencode/hooks/context/command-handler";
import { MAX_WRAPUP_REQUEST_BUDGET_MS } from "@eidnara/opencode/hooks/context/module-transport";
import {
    COMPACTION_OFF_COMMAND_UNAVAILABLE,
    callDaemonSession,
    type DaemonSessionDeps,
    formatRustOperationMessage,
    isInteractiveTui,
    operationMessageLevel,
    rustCommandId,
    WRAPUP_CONFIRM_TITLE,
    WRAPUP_DECLINED,
    WRAPUP_PROGRESS_MESSAGE,
    wrapupConfirmMessage,
} from "./daemon-session-routes";
import { resolveSessionId, sendCtxStatusMessage } from "./pi-command-utils";

export type RegisterCtxWrapupDeps = DaemonSessionDeps;

/** The spinner stays open until `call` settles; pressing Escape aborts `cancel` and dismisses the spinner at once. */
function showWrapupProgress(
    ctx: ExtensionCommandContext,
    call: Promise<unknown>,
    cancel: AbortController,
): Promise<void> {
    return ctx.ui
        .custom<void>((tui, theme, _keybindings, done) => {
            const loader = new CancellableLoader(
                tui,
                (text) => theme.fg("accent", text),
                (text) => theme.fg("muted", text),
                WRAPUP_PROGRESS_MESSAGE,
            );
            loader.onAbort = () => {
                cancel.abort();
                done();
            };
            call.then(
                () => done(),
                () => done(),
            );
            return loader;
        })
        .catch(() => undefined);
}

export function registerCtxWrapupCommand(pi: ExtensionAPI, deps: RegisterCtxWrapupDeps): void {
    pi.registerCommand("eidnara-wrapup", {
        description: "Compact older Eidnara history while keeping the newest messages raw",
        handler: async (args, ctx) => {
            const sessionId = resolveSessionId(ctx);
            if (!sessionId) {
                sendCtxStatusMessage(pi, {
                    title: "/eidnara-wrapup",
                    text: "## Eidnara Wrapup\n\nNo active Pi session is available.",
                    level: "error",
                });
                return;
            }
            if (deps.compactionOff) {
                sendCtxStatusMessage(pi, {
                    title: "/eidnara-wrapup",
                    text: COMPACTION_OFF_COMMAND_UNAVAILABLE,
                    level: "warning",
                });
                return;
            }

            let result: string;
            const parsed = parseWrapupArgs(args);
            const interactive = isInteractiveTui(ctx);
            if (!parsed.ok) {
                result = `## Eidnara Wrapup — Invalid Arguments\n\n${parsed.message}`;
            } else if (
                interactive &&
                !(await ctx.ui.confirm(
                    WRAPUP_CONFIRM_TITLE,
                    wrapupConfirmMessage(parsed.messagesToKeep, MAX_WRAPUP_REQUEST_BUDGET_MS),
                ))
            ) {
                result = WRAPUP_DECLINED;
            } else {
                sendCtxStatusMessage(pi, {
                    title: "/eidnara-wrapup",
                    text: "## Eidnara Wrapup\n\nStarting wrapup…",
                    level: "info",
                });
                // The TUI's controller lets Escape cancel the wrapup when `ctx.signal` is undefined.
                const cancel = interactive ? new AbortController() : undefined;
                const signal =
                    cancel === undefined
                        ? ctx.signal
                        : ctx.signal
                          ? AbortSignal.any([ctx.signal, cancel.signal])
                          : cancel.signal;
                const call = callDaemonSession(
                    deps,
                    { cwd: ctx.cwd, signal },
                    "session.wrapup",
                    {
                        method: "session.wrapup",
                        session_id: sessionId,
                        keep: parsed.messagesToKeep,
                        command_id: rustCommandId("wrapup"),
                    },
                    MAX_WRAPUP_REQUEST_BUDGET_MS,
                );
                const progress = cancel ? showWrapupProgress(ctx, call, cancel) : undefined;
                try {
                    result = formatRustOperationMessage("wrapup", await call);
                } catch (error) {
                    result = `## Eidnara Wrapup — Failed\n\n${error instanceof Error ? error.message : String(error)}`;
                    if (cancel?.signal.aborted) result = WRAPUP_CANCELLED;
                }
                await progress;
            }
            sendCtxStatusMessage(pi, {
                title: "/eidnara-wrapup",
                text: result,
                level: operationMessageLevel(result),
            });
        },
    });
}
