import type { Hooks } from "@opencode-ai/plugin";
import type { UnknownConfigKeyError } from "../config/schema/eidnara";
import { flushIgnoredMessages } from "../hooks/context/send-session-notification";
import { log } from "../shared/logger";
import { createConfigWarningDelivery } from "./config-warning";
import { START_NOTICE_HEADING } from "./start-notice-delivery";

/** When config loading refuses a file, Eidnara stays off and these hooks deliver the refusal reason. */
export function createConfigRefusalHooks(client: unknown, error: UnknownConfigKeyError): Hooks {
    log(`[eidnara] Eidnara is off: ${error.message}`);
    const delivery = createConfigWarningDelivery(
        client,
        `${START_NOTICE_HEADING}\n\n${error.message}`,
    );
    setTimeout(() => {
        void delivery.deliverToFirstSession();
    }, 3000);
    return {
        event: async ({ event }) => {
            if (event.type === "session.idle")
                await flushIgnoredMessages(event.properties.sessionID);
        },
        "chat.message": async (input) => {
            if (input.sessionID && delivery.pending) void delivery.deliverTo(input.sessionID);
        },
    };
}
