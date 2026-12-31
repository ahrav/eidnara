import { randomUUID } from "node:crypto";
import { answerSession, broadcastLiveNotification } from "./rpc-notifications";

/** The running `/eidnara-aug` commands that a terminal can end, each by an id that only terminals of its session get while it runs. */
const waits = new Map<string, AbortController>();

/**
 * Shows a dialog in the terminals of the session until `end`. It waits for them as an answer does: OpenCode opens the
 * session of a first prompt behind the command, and a terminal says a moment later which session it shows.
 * `onUnshown` runs where none has shown it in time.
 */
export function beginAugmentationWait(sessionId: string, onUnshown: () => void) {
    const id = randomUUID();
    const controller = new AbortController();
    waits.set(id, controller);
    const takeBack = answerSession({
        // Of its own, so that it takes the place of no answer that waits.
        command: id,
        sessionId,
        type: "action",
        payload: {
            action: "show-wait-dialog",
            id,
            title: "/eidnara-aug",
            message:
                "Preparing augmentation… Press Escape to cancel. Your prompt is then not sent.",
        },
        onUnshown,
    });
    return {
        /** Aborts when the user closes the dialog. */
        signal: controller.signal,
        /** Closes the dialog. A close by the user that comes behind this aborts nothing. */
        end() {
            waits.delete(id);
            takeBack();
            closeOverWait(id);
        },
    };
}

/**
 * Says that the wait is over, where it is. To every terminal, since one can have gone to another session with the dialog
 * open. An id that is over tells it nothing.
 */
export function closeOverWait(id: unknown): void {
    if (typeof id === "string" && !waits.has(id))
        broadcastLiveNotification("action", { action: "close-wait-dialog", id });
}

/** Answers whether a wait had this `id`. One that is over has none, and nothing is done. */
export function cancelAugmentation(id: unknown): boolean {
    const wait = waits.get(String(id));
    wait?.abort();
    return wait !== undefined;
}
