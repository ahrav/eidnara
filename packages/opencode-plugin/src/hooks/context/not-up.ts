import { caughtField } from "../../shared/guarded-read";
import { answersLater, isNotUp } from "./module-transport";
import type { RustModeModuleClient } from "./transform-session-client";

/** Whether a checkpoint or a drain that failed with `error` met a daemon that is not up yet. */
export function isCaptureNotUp(
    client: RustModeModuleClient,
    sessionId: string,
    error: unknown,
): boolean {
    // The daemon's own answer to a batch, which `answersLater` takes for a daemon that is not there.
    if (caughtField(error, "code") === "queue_full") return false;
    try {
        return isNotUp(client, sessionId, answersLater(error));
    } catch {
        // An error whose members cannot be read says nothing of the daemon.
        return false;
    }
}

/**
 * How long `/eidnara-status` waits for its answer where no daemon serves the session. It is a working value: a daemon
 * that is up answers a process that begins well inside it, and a start under way takes longer.
 */
const UNSERVED_STATUS_MS = 2_000;

/** What `/eidnara-status` says, and nothing beside it, while the daemon is not up yet. */
export const NOT_UP_STATUS =
    "## Eidnara Status: Unavailable\n\n" +
    "Eidnara's daemon is not up yet: it is still starting. Memory is off in this session until then.";

/** The time of the status call, or `undefined` for the time that the transport gives any call. */
export function statusTimeoutMs(
    client: RustModeModuleClient,
    sessionId: string,
): number | undefined {
    return client.hasSessionRoute?.(sessionId) === false ? UNSERVED_STATUS_MS : undefined;
}

/** Whether a status that failed with `error` is answered with {@link NOT_UP_STATUS}. */
export function isStatusNotUp(
    client: RustModeModuleClient,
    sessionId: string,
    error: unknown,
): boolean {
    const later = answersLater(error);
    const code = caughtField(error, "code");
    // A daemon that is up and slow outlasts the time as well, so without a word of the start that says nothing.
    if (later === "absent" && (code === "ETIMEDOUT" || code === "deadline_expired")) return false;
    return isNotUp(client, sessionId, later);
}
