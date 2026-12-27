/**
 * What is said of a running daemon that is not confirmed as this install's. The memory client reads it, so this module
 * imports nothing that reaches the configuration schema or the release file; `start-notice.ts` reaches both.
 */

import { caughtField } from "../guarded-read";

/** Says how to stop the daemon and does not name `eidnara doctor`, which reports a running daemon of another install as healthy. */
export const OTHER_INSTALL_REMEDY =
    "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, and open the harness again. " +
    "If this comes back and you use two harnesses, install the same release for both.";

/** The advice of `unconfirmedDaemon`, as the start notice, the statuses and a memory read show it. */
export const UNCONFIRMED_DAEMON = `The daemon that runs is not confirmed as this install's. It can be from before an upgrade. ${OTHER_INSTALL_REMEDY}`;

/**
 * The advice for a start that a running daemon refused because the daemon is not confirmed as this
 * install's, as after an upgrade without `eidnara daemon stop`. Returns `undefined` for every other refusal.
 * A damaged package and a damaged generation of the running daemon give the same state and reason, so the
 * text does not say which of the three it is. The CLI puts this advice ahead of the result's remediation, and a
 * notice shows it alone, because a reinstall alone leaves the same daemon running.
 * Pass the result of a start only: a restart with a damaged package gives the same state and reason, and
 * leaves the running daemon in service.
 */
export function unconfirmedDaemon(state: unknown, reason: unknown): string | undefined {
    const unconfirmed = reason === "native_payload_invalid" || reason === "incompatible_daemon";
    return state === "running" && unconfirmed ? UNCONFIRMED_DAEMON : undefined;
}

/**
 * The same advice for a call that such a start failed, by the error's `state` and `code`. The transport refuses the
 * calls behind it for a while under an error of its own, which keeps that failure in `behind`.
 */
export function unconfirmedDaemonOf(error: unknown): string | undefined {
    const failure = caughtField(error, "behind") ?? error;
    return unconfirmedDaemon(caughtField(failure, "state"), caughtField(failure, "code"));
}
