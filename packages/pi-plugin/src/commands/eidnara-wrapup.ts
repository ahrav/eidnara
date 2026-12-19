import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { MAX_WRAPUP_REQUEST_BUDGET_MS } from "@eidnara/opencode/hooks/context/module-transport";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import {
    cancelWrapups,
    parseWrapupArgs,
    trackWrapup,
    WRAPUP_CANCEL_REQUESTED,
    WRAPUP_CANCELLED,
    WRAPUP_NOTHING_TO_CANCEL,
    WRAPUP_STARTING,
} from "@eidnara/opencode/shared/wrapup-command";
import {
    approvePaidCommand,
    COMPACTION_OFF_COMMAND_UNAVAILABLE,
    callDaemonSession,
    type DaemonSessionDeps,
    formatRustOperationMessage,
    isInteractiveTui,
    operationMessageLevel,
    rustCommandId,
    WRAPUP_CONFIRM_TITLE,
    WRAPUP_DECLINED,
    wrapupConfirmMessage,
} from "./daemon-session-routes";
import { resolveSessionId, sendCtxStatusMessage } from "./pi-command-utils";

export type RegisterCtxWrapupDeps = DaemonSessionDeps;

function postResult(pi: ExtensionAPI, text: string): void {
    sendCtxStatusMessage(pi, {
        title: "/eidnara-wrapup",
        text,
        level: operationMessageLevel(text),
    });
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
            if (parsed.kind === "error") {
                result = `## Eidnara Wrapup — Invalid Arguments\n\n${parsed.message}`;
                postResult(pi, result);
                return;
            }
            if (parsed.kind === "cancel") {
                postResult(
                    pi,
                    cancelWrapups(sessionId) > 0
                        ? WRAPUP_CANCEL_REQUESTED
                        : WRAPUP_NOTHING_TO_CANCEL,
                );
                return;
            }
            const interactive = isInteractiveTui(ctx);
            if (interactive) {
                const approved = await approvePaidCommand(
                    ctx,
                    WRAPUP_CONFIRM_TITLE,
                    wrapupConfirmMessage(parsed.messagesToKeep, MAX_WRAPUP_REQUEST_BUDGET_MS),
                    deps.runtimeClosing,
                );
                // Shutdown can begin while the approval prompt is open.
                if (deps.runtimeClosing?.aborted) return;
                if (!approved) {
                    postResult(pi, WRAPUP_DECLINED);
                    return;
                }
            }
            const run = trackWrapup(sessionId, async (cancelled) => {
                try {
                    postResult(pi, WRAPUP_STARTING);
                    const signals = [cancelled, ctx.signal, deps.runtimeClosing].filter(
                        (signal): signal is AbortSignal => signal !== undefined,
                    );
                    const value = await callDaemonSession(
                        deps,
                        { cwd: ctx.cwd, signal: AbortSignal.any(signals) },
                        "session.wrapup",
                        {
                            method: "session.wrapup",
                            session_id: sessionId,
                            keep: parsed.messagesToKeep,
                            command_id: rustCommandId("wrapup"),
                        },
                        MAX_WRAPUP_REQUEST_BUDGET_MS,
                    );
                    result = formatRustOperationMessage("wrapup", value);
                } catch (error) {
                    if (cancelled.aborted) return WRAPUP_CANCELLED;
                    result = `## Eidnara Wrapup — Failed\n\n${error instanceof Error ? error.message : String(error)}`;
                }
                return result;
            }).then((text) => {
                // Dropping the result during shutdown keeps a `runtimeClosing` abort from surfacing as a wrapup failure.
                if (deps.runtimeClosing?.aborted) return;
                postResult(pi, text);
            });
            if (!interactive) {
                await run;
                return;
            }
            // Returning at dispatch lets `/eidnara-wrapup cancel` run while the wrapup is pending.
            void run.catch((error: unknown) => {
                sessionLog(
                    sessionId,
                    `/eidnara-wrapup result was not posted: ${error instanceof Error ? error.message : String(error)}`,
                );
            });
        },
    });
}
