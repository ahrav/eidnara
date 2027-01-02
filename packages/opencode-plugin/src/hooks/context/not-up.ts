import { userFileMark } from "../../shared/asked-models";
import { caughtField } from "../../shared/guarded-read";
import {
    SESSION_OUTDATED,
    unconfirmedDaemonOf,
} from "../../shared/host-lifecycle/unconfirmed-daemon";
import type { LiveSessionState } from "./live-session-state";
import { answersLater, isNotUp, type Later, wasSent } from "./module-transport";
import type { RustModeModuleClient } from "./transform-session-client";

/**
 * What `answersLater` says of a failed call. A call that was sent says nothing of a start, and neither does an error whose
 * members cannot be read.
 */
function readingOf(error: unknown): Later | undefined {
    try {
        return wasSent(error) ? undefined : answersLater(error);
    } catch {
        return undefined;
    }
}

/** Whether a checkpoint or a drain that failed with `error` met a daemon that is not up yet. */
export function isCaptureNotUp(
    client: RustModeModuleClient,
    sessionId: string,
    error: unknown,
): boolean {
    // The daemon's own answer to a batch, which `answersLater` takes for a daemon that is not there.
    if (caughtField(error, "code") === "queue_full") return false;
    return isNotUp(client, sessionId, readingOf(error));
}

/**
 * Whether a checkpoint or a drain failed with a start that was refused for a reason that stays, and a terminal has its
 * notice. The notice says what helps, and a toast on the capture says less behind it. Refusals with one advice have one
 * notice, and any other reason has one of its own, so behind a good start, or where no terminal took it, the toast is
 * what tells the user.
 */
export function isToldByNotice(
    state: Pick<LiveSessionState, "isRefusalShown"> | undefined,
    error: unknown,
): boolean {
    return state?.isRefusalShown?.() === true && readingOf(error) === "failed";
}

/** Whether a call failed in a process that an update of Eidnara left behind. */
export function isBehindUpdate(error: unknown): boolean {
    return unconfirmedDaemonOf(error) === SESSION_OUTDATED;
}

/**
 * How long `/eidnara-status` waits for its answer where the session has no route. It is a working value: a daemon that is
 * up has mostly answered by then, also a process that has just begun, and a start mostly takes longer.
 */
const UNSERVED_STATUS_MS = 2_000;

/** What `/eidnara-status` says, and nothing beside it, while the daemon is not up yet. */
export const NOT_UP_STATUS =
    "## Eidnara Status: Unavailable\n\n" +
    "Eidnara's daemon is not up yet: it is still starting. Memory is off in this session until then.";

/** Behind {@link NOT_UP_STATUS} where memory is off since a settings file could not be read. Both go into one toast. */
export const STAYS_OFF_STATUS =
    " Memory stays off behind the start: a settings file could not be read.";

/** The time of the status call, or `undefined` for the time that the transport gives any call. */
export function statusTimeoutMs(
    client: RustModeModuleClient,
    sessionId: string,
): number | undefined {
    return client.hasSessionRoute?.(sessionId) === false ? UNSERVED_STATUS_MS : undefined;
}

/**
 * The mark of the user's file ahead of a status, by which a later look knows an edit. There is none while the session has
 * no route: the daemon may not be up then, and no look at a disk goes ahead of {@link NOT_UP_STATUS}.
 */
export function markAhead(sessionId: string, client?: RustModeModuleClient): string | undefined {
    return client?.hasSessionRoute?.(sessionId) === false ? undefined : userFileMark();
}

/** Whether a status that failed with `error` is answered with {@link NOT_UP_STATUS}. */
export function isStatusNotUp(
    client: RustModeModuleClient,
    sessionId: string,
    error: unknown,
): boolean {
    const later = readingOf(error);
    const code = caughtField(error, "code");
    // A daemon that is up and slow outlasts the time as well, so without a word of the start that says nothing.
    if (later === "absent" && (code === "ETIMEDOUT" || code === "deadline_expired")) return false;
    return isNotUp(client, sessionId, later);
}
