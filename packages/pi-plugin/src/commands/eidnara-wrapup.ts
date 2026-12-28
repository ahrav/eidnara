import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { parseWrapupArgs } from "@eidnara/opencode/hooks/context/command-handler";
import { MAX_WRAPUP_REQUEST_BUDGET_MS } from "@eidnara/opencode/hooks/context/module-transport";
import { showWrapup } from "../status-line";
import {
    callDaemonSession,
    compactionOffCommandText,
    type DaemonSessionDeps,
    formatWrapupMessage,
    operationMessageLevel,
    rustCommandId,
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
                    text: compactionOffCommandText(deps.compactionOff),
                    level: "warning",
                });
                return;
            }

            let result: string;
            const parsed = parseWrapupArgs(args);
            if (!parsed.ok) {
                result = `## Eidnara Wrapup — Invalid Arguments\n\n${parsed.message}`;
            } else {
                sendCtxStatusMessage(pi, {
                    title: "/eidnara-wrapup",
                    text: "## Eidnara Wrapup\n\nStarting wrapup…",
                    level: "info",
                });
                try {
                    const value = await showWrapup(ctx, sessionId, () =>
                        callDaemonSession(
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
                        ),
                    );
                    result = formatWrapupMessage(value);
                } catch (error) {
                    result = `## Eidnara Wrapup — Failed\n\n${error instanceof Error ? error.message : String(error)}`;
                }
            }
            sendCtxStatusMessage(pi, {
                title: "/eidnara-wrapup",
                text: result,
                level: operationMessageLevel(result),
            });
        },
    });
}
