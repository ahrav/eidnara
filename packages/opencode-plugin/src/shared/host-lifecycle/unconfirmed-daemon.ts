/**
 * What is said of a start that was refused for the build: of a running daemon that is not confirmed as this install's,
 * and of a process that an update of its package left behind, with a daemon that runs or none. The second is a fact of the
 * process and stands in this module. For the memory client it also tells a start that a running daemon gave no answer from
 * one refused for the build. The client reads it, so this module imports nothing that reaches the
 * configuration schema or the release file; `start-notice.ts` reaches both.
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

/** What is said of a running daemon that is not confirmed as this install's, without a remedy. */
export const UNCONFIRMED_CAUSE =
    "The daemon that runs is not confirmed as this install's. It can be from before an upgrade.";

/** The advice on a running daemon, as the start notice, the statuses and a memory read show it. */
export const UNCONFIRMED_DAEMON = `${UNCONFIRMED_CAUSE} ${OTHER_INSTALL_REMEDY}`;

/**
 * What a process is told whose package was replaced behind its first start of the daemon. The TUI knows it by its text, and
 * a terminal of a later build can ask a server of this one, so a build that words it anew still has to know these words.
 */
export const SESSION_OUTDATED =
    "Eidnara was updated while this session was open. Close this harness and open it again to have it back: nothing else is needed, no reinstall and no restart of the daemon.";

let isSessionOutdated = false;

/** Whether the lifecycle policy found another package behind a refused start than the one that this process loaded. An update that is taken back, or a start that a compatible daemon comes of, ends that. */
export function setSessionOutdated(isUpdated: boolean): void {
    isSessionOutdated = isUpdated;
}

/** What holds now for a caller that knows of the refusal alone. */
export function buildRefusalAdvice(): string {
    return isSessionOutdated ? SESSION_OUTDATED : UNCONFIRMED_DAEMON;
}

/** Whether a start was refused for the build: of the package, or of the daemon that runs. */
export function isBuildRefusal(reason: unknown): boolean {
    return reason === "native_payload_invalid" || reason === "incompatible_daemon";
}

/**
 * The advice for a start, a status or a doctor that found a running daemon which is not confirmed as this
 * install's, as after an upgrade with neither `eidnara daemon restart` nor `eidnara daemon stop`. In a process that an
 * update left behind it is {@link SESSION_OUTDATED}, also where no daemon runs. Returns `undefined` for every other
 * result, and without a `state`: a daemon that `host.connection_file` names has none, and an open harness is not what
 * keeps that one from being replaced.
 * A damaged package and a damaged generation of the running daemon give the same state and reason, so the
 * text does not say which of the three it is. The CLI puts this advice ahead of the result's remediation, and a
 * notice shows it alone, because a reinstall alone leaves the same daemon running.
 * Pass no result of a restart: one with a damaged package gives the same state and reason, and leaves the
 * running daemon in service.
 */
export function unconfirmedDaemon(state: unknown, reason: unknown): string | undefined {
    if (state === undefined || !isBuildRefusal(reason)) return undefined;
    return isSessionOutdated || state === "running" ? buildRefusalAdvice() : undefined;
}

/**
 * The same advice for a call that such a start failed, by the error's `state` and `code`. The transport refuses the
 * calls behind it for a while under an error of its own, which keeps that failure in `behind`.
 */
export function unconfirmedDaemonOf(error: unknown): string | undefined {
    const failure = caughtField(error, "behind") ?? error;
    return unconfirmedDaemon(caughtField(failure, "state"), caughtField(failure, "code"));
}

/**
 * The notice of a terminal for which the running daemon has no connection. The number is
 * `HostLimits::default().max_connections`; `__fixtures__/connections.json` ties this text to it. The wait covers the pause
 * that the transport makes behind failed connects, thirty seconds at most. It stands here, beside {@link startRefusalOf},
 * since a memory tool says it too, and the terminal's code may reach this module and not the notices'.
 */
export const CONNECTIONS_FULL_NOTICE =
    "Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). " +
    "Close another terminal, wait half a minute, and send your next message here.";

/**
 * What the memory client says of a call that ended with the check of the daemon ahead of its send, on the error or on the
 * failure in `behind`. Under `withoutRemedy` it says {@link UNCONFIRMED_CAUSE} alone. `daemon_unconfirmed`
 * is what {@link unconfirmedDaemon} has advice on, and a daemon of another build that was met without a `state`: it is
 * mostly one that `host.connection_file` names, which `eidnara daemon restart` and `stop` do not reach. `daemon_silent` is
 * a daemon that holds the data root and gave a start no answer in time. With another state neither code says that a daemon
 * runs. `connections_full` is a daemon that runs and has no place for this process: the one refusal whose cause the
 * user can end, by closing another terminal, so the call names it where it would else name an internal error.
 */
export function startRefusalOf(
    error: unknown,
):
    | { reason: "daemon_unconfirmed" | "daemon_silent" | "connections_full"; withoutRemedy?: true }
    | undefined {
    const failure = caughtField(error, "behind") ?? error;
    const state = caughtField(failure, "state");
    const code = caughtField(failure, "code");
    if (unconfirmedDaemon(state, code)) return { reason: "daemon_unconfirmed" };
    if (code === "incompatible_daemon" && state === undefined)
        return { reason: "daemon_unconfirmed", withoutRemedy: true };
    if (code === "connections_full") return { reason: "connections_full" };
    if (code !== "startup_timeout" || state !== "running") return undefined;
    return { reason: "daemon_silent" };
}
