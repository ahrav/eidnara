/**
 * What is said of a running daemon that is not confirmed as this install's. The memory client reads it, so this module
 * imports nothing that reaches the configuration schema or the release file; `start-notice.ts` reaches both.
 */

import { caughtField } from "../guarded-read";

/** What a user does about a daemon from before an upgrade. */
export const STOP_THE_DAEMON =
    "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, and open the harness again.";

/** Says how to replace the daemon of another build, or how to stop it: a restart keeps the harness release that the daemon was started with, so it serves an update of Eidnara alone. */
export const OTHER_INSTALL_REMEDY =
    "Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` with the HOME, XDG variables, API keys, AWS and proxy variables that the harness has; " +
    "it keeps the harness release the daemon was started with. If you updated Pi or OpenCode, or the restart answers `harness_unavailable`, run `eidnara daemon stop` instead. Then open the harness. " +
    "If this comes back and you use two harnesses, install the same release for both.";

/** The advice of `unconfirmedDaemon`, as the start notice, the statuses and a memory read show it. */
export const UNCONFIRMED_DAEMON = `The daemon that runs is not confirmed as this install's. It can be from before an upgrade. ${OTHER_INSTALL_REMEDY}`;

/** What a process is told whose package was replaced behind its first start of the daemon. The TUI knows it by its text. */
export const SESSION_OUTDATED =
    "Eidnara was updated while this session was open. Close this harness and open it again to have it back: nothing else is needed, no reinstall and no restart of the daemon.";

let isSessionOutdated = false;

/** Behind a refused start, whether the lifecycle policy found another package than the one that this process loaded. An update that is taken back leaves the process at its own package again. */
export function setSessionOutdated(isUpdated: boolean): void {
    isSessionOutdated = isUpdated;
}

/** Whether a start was refused for the build: of the package, or of the daemon that runs. */
export function isBuildRefusal(reason: unknown): boolean {
    return reason === "native_payload_invalid" || reason === "incompatible_daemon";
}

/**
 * The advice for a start, a status or a doctor that found a running daemon which is not confirmed as this
 * install's, as after an upgrade with neither `eidnara daemon restart` nor `eidnara daemon stop`. In a process that an
 * update left behind it is {@link SESSION_OUTDATED}, also where no daemon runs. Returns `undefined` for every other
 * result.
 * A damaged package and a damaged generation of the running daemon give the same state and reason, so the
 * text does not say which of the three it is. The CLI puts this advice ahead of the result's remediation, and a
 * notice shows it alone, because a reinstall alone leaves the same daemon running.
 * Pass no result of a restart: one with a damaged package gives the same state and reason, and leaves the
 * running daemon in service.
 */
export function unconfirmedDaemon(state: unknown, reason: unknown): string | undefined {
    if (!isBuildRefusal(reason)) return undefined;
    if (isSessionOutdated) return SESSION_OUTDATED;
    return state === "running" ? UNCONFIRMED_DAEMON : undefined;
}

/**
 * The same advice for a call that such a start failed, by the error's `state` and `code`. The transport refuses the
 * calls behind it for a while under an error of its own, which keeps that failure in `behind`.
 */
export function unconfirmedDaemonOf(error: unknown): string | undefined {
    const failure = caughtField(error, "behind") ?? error;
    return unconfirmedDaemon(caughtField(failure, "state"), caughtField(failure, "code"));
}
