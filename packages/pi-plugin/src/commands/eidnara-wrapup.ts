import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { parseWrapupArgs } from "@eidnara/opencode/hooks/context/command-handler";
import { MAX_WRAPUP_REQUEST_BUDGET_MS } from "@eidnara/opencode/hooks/context/module-transport";
import {
    approvePaidCommand,
    COMPACTION_OFF_COMMAND_UNAVAILABLE,
    callDaemonSession,
    type DaemonSessionDeps,
    formatRustOperationMessage,
    invocationDropped,
    operationMessageLevel,
    rustCommandId,
    wrapupPrompt,
} from "./daemon-session-routes";
import { resolveSessionId, sendCtxStatusMessage } from "./pi-command-utils";

export type RegisterCtxWrapupDeps = DaemonSessionDeps;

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
            if (!parsed.ok) {
                result = `## Eidnara Wrapup — Invalid Arguments\n\n${parsed.message}`;
            } else {
                if (
                    ctx.mode === "tui" &&
                    !(await approvePaidCommand(
                        pi,
                        ctx,
                        deps,
                        sessionId,
                        wrapupPrompt(parsed.messagesToKeep),
                    ))
                ) {
                    return;
                }
                if (
                    invocationDropped(ctx, deps, sessionId, "/eidnara-wrapup: dropped the dispatch")
                ) {
                    return;
                }
                sendCtxStatusMessage(pi, {
                    title: "/eidnara-wrapup",
                    text: "## Eidnara Wrapup\n\nStarting wrapup…",
                    level: "info",
                });
                try {
                    const value = await callDaemonSession(
                        deps,
                        ctx,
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
                    result = `## Eidnara Wrapup — Failed\n\n${error instanceof Error ? error.message : String(error)}`;
                }
                const dropped = `/eidnara-wrapup: dropped the result ${JSON.stringify(result)}`;
                if (invocationDropped(ctx, deps, sessionId, dropped)) return;
            }
            sendCtxStatusMessage(pi, {
                title: "/eidnara-wrapup",
                text: result,
                level: operationMessageLevel(result),
            });
        },
    });
}
