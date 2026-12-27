import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { FLUSH_STATUS_TIMEOUT_MS, flushAnswer } from "@eidnara/opencode/shared/flush-answer";
import {
    COMPACTION_OFF_COMMAND_UNAVAILABLE,
    callDaemonSession,
    type DaemonSessionDeps,
} from "./daemon-session-routes";
import { resolveSessionId, sendCommandAnswer } from "./pi-command-utils";

export type RegisterCtxFlushDeps = DaemonSessionDeps;

export function registerCtxFlushCommand(pi: ExtensionAPI, deps: RegisterCtxFlushDeps): void {
    pi.registerCommand("eidnara-flush", {
        description: "Force pending Eidnara drops to materialize on the next provider call",
        handler: async (_args, ctx) => {
            const sessionId = resolveSessionId(ctx);
            if (!sessionId) {
                sendCommandAnswer(pi, ctx, {
                    title: "/eidnara-flush",
                    text: "## /eidnara-flush\n\nNo active Pi session is available.",
                    level: "error",
                });
                return;
            }
            if (deps.compactionOff) {
                sendCommandAnswer(pi, ctx, {
                    title: "/eidnara-flush",
                    text: COMPACTION_OFF_COMMAND_UNAVAILABLE,
                    level: "warning",
                });
                return;
            }

            let result: string;
            const status = await callDaemonSession(
                deps,
                ctx,
                "session.status",
                { method: "session.status", session_id: sessionId },
                FLUSH_STATUS_TIMEOUT_MS,
            ).catch(() => undefined);
            try {
                const value = await callDaemonSession(deps, ctx, "session.flush", {
                    method: "session.flush",
                    session_id: sessionId,
                });
                result = flushAnswer(value, status).text;
            } catch (error) {
                result = `Error: Failed to flush context operations. ${error instanceof Error ? error.message : String(error)}`;
            }
            sendCommandAnswer(
                pi,
                ctx,
                {
                    title: "/eidnara-flush",
                    text: `## /eidnara-flush\n\n${result}`,
                    level: result.startsWith("Error:") ? "error" : "success",
                },
                { sessionId, result },
            );
        },
    });
}
