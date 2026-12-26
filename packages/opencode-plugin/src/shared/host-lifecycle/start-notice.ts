import { shownPlainText } from "../../config/schema/eidnara";
import {
    type AwsProfileSource,
    AwsSourceError,
    type AwsSourceSelection,
    selectAwsSource,
} from "../host-client/aws-source";
import { logFact } from "../logger";
import { readRegularFileSync } from "../regular-file";
import { isDaemonReason, remediationForReason } from "./contract";

/**
 * A start that ran out of its budget and a compatibility probe that missed the policy budget after a successful start are both retried by the next demand.
 */
const RETRIED_TIMEOUT_REASONS: ReadonlySet<string> = new Set([
    "startup_timeout",
    "native_probe_unavailable",
]);
const REPEATED_TIMEOUT_ANNOUNCE_COUNT = 3;

const AWS_CONFIG_MAX_BYTES = 256 * 1024;
const AWS_MAX_PROFILES = 5;

export function isPersistentStartRefusal(reason: string): boolean {
    if (RETRIED_TIMEOUT_REASONS.has(reason)) return false;
    return !(isDaemonReason(reason) && remediationForReason(reason) === "wait_and_retry");
}

const trimBlank = (text: string): string => text.replace(/^[ \t]+|[ \t]+$/g, "");

/** A section header key as `section_header` in `crates/host-runtime/src/model_execution/aws_profile.rs` reads it. */
function sectionKey(line: string): { prefix: string | null; name: string } | undefined {
    if (!line.startsWith("[")) return undefined;
    const comment = line.search(/[#;]/);
    const text = trimBlank(comment === -1 ? line : line.slice(0, comment));
    if (!text.endsWith("]")) return undefined;
    const raw = trimBlank(text.slice(1, -1));
    const split = raw.search(/[ \t]/);
    return split === -1
        ? { prefix: null, name: raw.trim() }
        : { prefix: raw.slice(0, split).trim(), name: raw.slice(split + 1).trim() };
}

type Profiles = Map<string, Map<string, string>>;

function profileName(
    key: { prefix: string | null; name: string },
    config: boolean,
): string | undefined {
    if (key.prefix === null) return config && key.name !== "default" ? undefined : key.name;
    return config && key.prefix === "profile" ? key.name : undefined;
}

function parseProfiles(text: string, config: boolean, into: Profiles): void {
    let section: Map<string, string> | undefined;
    for (const line of text.split(/\r?\n/)) {
        const key = sectionKey(line);
        if (key) {
            const name = profileName(key, config);
            if (name === undefined) {
                section = undefined;
                continue;
            }
            section = into.get(name) ?? new Map();
            into.set(name, section);
            continue;
        }
        const eq = line.indexOf("=");
        if (!section || eq === -1 || /^[ \t#;]/.test(line)) continue;
        const value = line.slice(eq + 1).replace(/[ \t][#;].*$/, "");
        section.set(trimBlank(line.slice(0, eq)), trimBlank(value));
    }
}

function readProfileFile(path: string): string {
    try {
        return readRegularFileSync(path, AWS_CONFIG_MAX_BYTES);
    } catch {
        return "";
    }
}

function credentialProcessIn(source: AwsProfileSource): string | undefined {
    const profiles: Profiles = new Map();
    parseProfiles(readProfileFile(source.config_file), true, profiles);
    parseProfiles(readProfileFile(source.credentials_file), false, profiles);
    const visited = new Set<string>();
    let name = source.profile;
    while (!visited.has(name) && visited.size < AWS_MAX_PROFILES) {
        visited.add(name);
        const profile = profiles.get(name);
        if (!profile) return undefined;
        if (profile.has("credential_process")) return name;
        const next = profile.get("source_profile");
        if (next === undefined || !profile.has("role_arn")) return undefined;
        name = next;
    }
    return undefined;
}

export function credentialProcessProfile(
    env: Readonly<Record<string, string | undefined>>,
): string | undefined {
    let selection: AwsSourceSelection;
    try {
        selection = selectAwsSource(env);
    } catch {
        return undefined;
    }
    return selection.mode === "profile" ? credentialProcessIn(selection.source) : undefined;
}

function harnessHint(env: Readonly<Record<string, string | undefined>>): string {
    let selection: AwsSourceSelection;
    try {
        selection = selectAwsSource(env);
    } catch (error) {
        return error instanceof AwsSourceError
            ? `The AWS source selection is not admissible (${error.field}: ${error.code}); AWS_PROFILE needs AWS_REGION and an absolute HOME.`
            : "";
    }
    if (selection.mode !== "profile") return "";
    const found = credentialProcessIn(selection.source);
    if (found === undefined) return "";
    const subject =
        found === selection.source.profile
            ? `AWS profile "${found}"`
            : `AWS profile "${found}", the source profile of "${selection.source.profile}",`;
    return `${subject} supplies credentials through credential_process. The daemon accepts SSO profiles, role profiles, including a role whose source profile holds static keys, or the AWS_* environment credentials when AWS_PROFILE is unset.`;
}

/** The advice that stands beside an obstacle. A launcher that its directory keeps out has the reason of a damaged package, and a new install meets the same directory. */
export function adviceBeside<T>(reason: string, advice: T, obstacle?: string): T | null {
    return reason === "native_payload_invalid" && obstacle !== undefined ? null : advice;
}

export const START_NOTICE_REMEDY = "Run `eidnara doctor` for details.";
/** Says how to stop the daemon and does not name `eidnara doctor`, which reports a running daemon of another install as healthy. */
export const OTHER_INSTALL_REMEDY =
    "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, and open the harness again. " +
    "If this comes back and you use two harnesses, install the same release for both.";

export const STORAGE_UNAVAILABLE_NOTICE =
    "Eidnara is off in this process: its daemon is running, but its memory store did not open (storage_unavailable). " +
    "Run `eidnara daemon doctor`, and find the `store open failed` line in the daemon log, " +
    "<data home>/.eidnara-coordination/eidnara.log, for the cause. The Memory Store reset in section 5 of " +
    "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md applies to a store created under " +
    "an earlier baseline and discards the Memory Store's stored memories for every project.";

/**
 * The notice of a terminal for which the running daemon has no connection. The number is
 * `HostLimits::default().max_connections`; `__fixtures__/connections.json` ties this text to it. The wait covers the pause
 * that the transport makes behind failed connects, thirty seconds at most.
 */
export const CONNECTIONS_FULL_NOTICE =
    "Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). " +
    "Close another terminal, wait half a minute, and send your next message here.";

export const KERNEL_UNSUPPORTED_NOTICE =
    "Eidnara's project memory is off: the daemon runs, but this build cannot use the Kernel store that holds " +
    "stored statements (kernel_unavailable: store_unsupported), so this session starts without them. " +
    "`eidnara daemon doctor` shows the store's state, and the `kernel store open failed` line in " +
    "<data home>/.eidnara-coordination/eidnara.log has the cause. Section 5 of " +
    "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md describes backup, restore, " +
    "and how to begin again with an empty store.";

/** The notice for a Kernel store that did not open for a reason that can pass, or for a read of an open one that gave the same answer. */
export const KERNEL_UNAVAILABLE_NOTICE =
    "Eidnara's project memory is off: the daemon runs, but the Kernel store that holds stored statements " +
    "could not be opened or read (kernel_unavailable: store_unavailable), so this session goes on without " +
    "them. `eidnara daemon doctor` shows the store's state. Where the store did not open, the `kernel store " +
    "open failed` line in <data home>/.eidnara-coordination/eidnara.log has the cause; once that is " +
    "repaired, run `eidnara daemon restart`.";

/** For the daemon of a `host.connection_file`, which `eidnara daemon stop` does not end. */
export const NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE =
    "Eidnara is off in this process: the daemon that your host.connection_file names is of another build " +
    "(incompatible_daemon). Stop it where it was started, start this install's there, and send your next message.";

/** Shown once in a session whose pass the daemon refused with `session_state_unsupported`. */
export const SESSION_STATE_UNSUPPORTED_NOTICE =
    "Eidnara is off in this session: the daemon runs, but its build does not know this session's stored state, " +
    "as a newer build writes it (session_state_unsupported), so the session goes on without Eidnara's passes. " +
    "Run that build's daemon, or begin a new session.";

/** Why the daemon composed no project memory where the user can do something about its Kernel store. */
export type KernelStoreRefusal = "store_unsupported" | "store_unavailable";

export const KERNEL_NOTICES: Readonly<Record<KernelStoreRefusal, string>> = {
    store_unsupported: KERNEL_UNSUPPORTED_NOTICE,
    store_unavailable: KERNEL_UNAVAILABLE_NOTICE,
};

/**
 * The advice for a start that a running daemon refused because the daemon is not confirmed as this
 * install's, as after an upgrade without `eidnara daemon stop`. Returns `undefined` for every other refusal.
 * A damaged package and a damaged generation of the running daemon give the same state and reason, so the
 * text does not say which of the three it is. Callers put this advice ahead of the result's remediation,
 * because a reinstall alone leaves the same daemon running.
 * Pass the result of a start only: a restart with a damaged package gives the same state and reason, and
 * leaves the running daemon in service.
 */
export function unconfirmedDaemon(state: string | undefined, reason: string): string | undefined {
    const unconfirmed = reason === "native_payload_invalid" || reason === "incompatible_daemon";
    return state === "running" && unconfirmed
        ? `The daemon that runs is not confirmed as this install's. It can be from before an upgrade. ${OTHER_INSTALL_REMEDY}`
        : undefined;
}

export function managedStartNotice(
    reason: string,
    remediation: string | null,
    env: Readonly<Record<string, string | undefined>>,
    attempts = 1,
    state?: string,
    obstacle = "",
): string {
    if (reason === "connections_full") return CONNECTIONS_FULL_NOTICE;
    const suggested = remediation ? `Suggested fix: ${remediation.replaceAll("_", " ")}.` : "";
    const unconfirmed = unconfirmedDaemon(state, reason);
    if (unconfirmed)
        return `Eidnara is off in this process (${reason}). ${unconfirmed} ${suggested}`.trimEnd();
    const lead =
        attempts > 1
            ? `Eidnara is off in this process: its daemon did not start or gave no answer in ${attempts} attempts (${reason}).`
            : `Eidnara is off in this process: its daemon did not start (${reason}).`;
    const hint =
        reason === "harness_unavailable"
            ? suggested || harnessHint(env)
            : reason === "unsupported_install_layout"
              ? "The daemon payload has to lie in the node_modules directory that Eidnara is installed in; install the tarballs of the release into one directory, as the README describes."
              : suggested;
    // An obstacle holds paths, which can be long. A toast shows the beginning alone, so the step stands ahead of it.
    return [lead, hint, obstacle, START_NOTICE_REMEDY].filter(Boolean).join(" ");
}

/**
 * Each announcer delivers each persistent refusal reason once, and each retried timeout reason once it
 * has recurred `REPEATED_TIMEOUT_ANNOUNCE_COUNT` times. Refusals received before listener registration
 * are queued for the first listener. A listener takes the notice to show, and the one to log, which names no path.
 */
export function createStartRefusalAnnouncer(
    env: () => Readonly<Record<string, string | undefined>>,
) {
    const announced = new Set<string>();
    const timeouts = new Map<string, number>();
    const countedAttempts = new WeakSet<object>();
    const pending: [string, string][] = [];
    let deliver: ((notice: string, logged: string) => void) | undefined;
    let storageAnnounced = false;
    let foreignDaemonAnnounced = false;
    // Apart from the start's reasons, which are strings of the daemon's.
    const kernelAnnounced = new Set<KernelStoreRefusal>();
    const sessionsAnnounced = new Set<string>();
    // A listener that throws or rejects costs its notice and nothing else: a rejection nobody catches
    // would end the harness, and a throw would fail the daemon demand that raised the notice.
    const hand = (listener: NonNullable<typeof deliver>, notice: string, logged: string): void => {
        void (async () => listener(notice, logged))().catch(() => undefined);
    };
    const emit = (notice: string, logged = notice): void => {
        if (deliver) hand(deliver, notice, logged);
        else pending.push([notice, logged]);
    };
    return {
        /** Refusals that share an `attempt` came from one native start or probe and count once. */
        refused(
            reason: string,
            remediation: string | null,
            attempt?: object,
            state?: string,
            obstacle?: string,
        ): void {
            if (announced.has(reason)) return;
            let attempts = 1;
            if (RETRIED_TIMEOUT_REASONS.has(reason)) {
                if (attempt) {
                    if (countedAttempts.has(attempt)) return;
                    countedAttempts.add(attempt);
                }
                attempts = (timeouts.get(reason) ?? 0) + 1;
                timeouts.set(reason, attempts);
                if (attempts < REPEATED_TIMEOUT_ANNOUNCE_COUNT) return;
            } else if (!isPersistentStartRefusal(reason)) {
                return;
            }
            announced.add(reason);
            logFact("start_refused", { reason });
            const advice = adviceBeside(reason, remediation, obstacle);
            const notice = (known?: string): string =>
                managedStartNotice(reason, advice, env(), attempts, state, known);
            const shown = obstacle && shownPlainText(obstacle, Number.POSITIVE_INFINITY);
            emit(notice(shown), notice());
        },
        storageUnavailable(): void {
            if (storageAnnounced) return;
            storageAnnounced = true;
            emit(STORAGE_UNAVAILABLE_NOTICE);
        },
        foreignDaemon(): void {
            if (foreignDaemonAnnounced) return;
            foreignDaemonAnnounced = true;
            emit(NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE);
        },
        kernelRefused(refusal: KernelStoreRefusal): void {
            if (kernelAnnounced.has(refusal)) return;
            kernelAnnounced.add(refusal);
            emit(KERNEL_NOTICES[refusal]);
        },
        /** Each session is told once, whatever other sessions were. */
        sessionStateUnsupported(sessionId: string): void {
            if (sessionsAnnounced.has(sessionId)) return;
            sessionsAnnounced.add(sessionId);
            emit(SESSION_STATE_UNSUPPORTED_NOTICE);
        },
        listen(listener: NonNullable<typeof deliver>): void {
            deliver = listener;
            for (const [notice, logged] of pending.splice(0)) hand(listener, notice, logged);
        },
    };
}
