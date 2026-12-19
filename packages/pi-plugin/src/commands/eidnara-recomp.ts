import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { parseRecompArgs } from "@eidnara/opencode/hooks/context/command-handler";
import { setEidnaraRecompActive } from "../status-line";
import {
    COMPACTION_OFF_COMMAND_UNAVAILABLE,
    callDaemonSession,
    type DaemonSessionDeps,
    formatRustOperationMessage,
    isInteractiveTui,
    operationMessageLevel,
    RECOMP_CONFIRM_MESSAGE,
    RECOMP_CONFIRM_TITLE,
    RECOMP_DECLINED,
    RECOMP_RANGE_UNSUPPORTED,
    RECOMP_USAGE,
    rustCommandId,
} from "./daemon-session-routes";
import { resolveSessionId, sendCtxStatusMessage } from "./pi-command-utils";

export type RegisterCtxRecompDeps = DaemonSessionDeps;

export function registerCtxRecompCommand(pi: ExtensionAPI, deps: RegisterCtxRecompDeps): void {
    pi.registerCommand("eidnara-recomp", {
        description: "Rebuild Eidnara compacted history from the raw Pi session",
        handler: async (args, ctx) => {
            const sessionId = resolveSessionId(ctx);
            if (!sessionId) {
                sendCtxStatusMessage(pi, {
                    title: "/eidnara-recomp",
                    text: "## Eidnara Recomp\n\nNo active Pi session is available.",
                    level: "error",
                });
                return;
            }
            if (deps.compactionOff) {
                sendCtxStatusMessage(pi, {
                    title: "/eidnara-recomp",
                    text: COMPACTION_OFF_COMMAND_UNAVAILABLE,
                    level: "warning",
                });
                return;
            }

            let result: string;
            const parsedArgs = parseRecompArgs(args);
            if (parsedArgs.kind === "error") {
                result = `## Eidnara Recomp — Invalid Arguments\n\n${parsedArgs.message}`;
            } else if (parsedArgs.kind === "partial") {
                result = `## Eidnara Recomp — Unsupported\n\nRequested range: \`${parsedArgs.range.start}-${parsedArgs.range.end}\`. ${RECOMP_RANGE_UNSUPPORTED}\n\n${RECOMP_USAGE}`;
            } else if (
                isInteractiveTui(ctx) &&
                !(await ctx.ui.confirm(RECOMP_CONFIRM_TITLE, RECOMP_CONFIRM_MESSAGE))
            ) {
                result = RECOMP_DECLINED;
            } else {
                setEidnaraRecompActive(ctx, sessionId, true);
                try {
                    const value = await callDaemonSession(deps, ctx, "session.recomp", {
                        method: "session.recomp",
                        session_id: sessionId,
                        command_id: rustCommandId("recomp"),
                    });
                    result = formatRustOperationMessage("recomp", value);
                } catch (error) {
                    result = `## Eidnara Recomp — Failed\n\n${error instanceof Error ? error.message : String(error)}`;
                } finally {
                    setEidnaraRecompActive(ctx, sessionId, false);
                }
            }
            sendCtxStatusMessage(pi, {
                title: "/eidnara-recomp",
                text: result,
                level: operationMessageLevel(result),
            });
        },
    });
}
