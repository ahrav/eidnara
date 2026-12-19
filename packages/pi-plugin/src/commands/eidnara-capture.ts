import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
    applyCapturePause,
    CAPTURE_PAUSE_COMMAND,
    CAPTURE_PAUSE_DESCRIPTION,
    CAPTURE_PAUSE_USAGE_NOTICE,
    type CapturePauseNotice,
    parseCapturePauseArgs,
} from "@eidnara/opencode/shared/capture-pause";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import { resolveSessionId } from "./pi-command-utils";

export function registerCapturePauseCommand(pi: Pick<ExtensionAPI, "registerCommand">): void {
    pi.registerCommand(CAPTURE_PAUSE_COMMAND, {
        description: CAPTURE_PAUSE_DESCRIPTION,
        handler: async (args, ctx) => {
            const sessionId = resolveSessionId(ctx);
            const action = parseCapturePauseArgs(args);
            let notice: CapturePauseNotice;
            if (!sessionId) {
                notice = { text: "No active Pi session is available.", level: "warning" };
            } else if (action === undefined) {
                notice = CAPTURE_PAUSE_USAGE_NOTICE;
            } else {
                notice = applyCapturePause(sessionId, action);
            }
            sessionLog(sessionId ?? "pi-status", `/${CAPTURE_PAUSE_COMMAND}: ${notice.text}`);
            ctx.ui.notify(notice.text, notice.level);
        },
    });
}
