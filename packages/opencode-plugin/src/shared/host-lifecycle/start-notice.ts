import { dirname } from "node:path";
import { shownFilePath, shownPlainText } from "../../config/schema/eidnara";
import type { HarnessId } from "../harness";
import {
    type AwsProfileSource,
    AwsSourceError,
    type AwsSourceSelection,
    selectAwsSource,
} from "../host-client/aws-source";
import { logFact } from "../logger";
import { NEW_STORE_TITLE, REST } from "../notice-limit";
import { readRegularFileSync } from "../regular-file";
import { isPersistentStartRefusal, RETRIED_TIMEOUT_REASONS } from "./contract";
import { resolveLifecycleDataRoot } from "./paths";
import { linkObstacle, namesLink, PLACES_OF, stopOf } from "./policy";
import {
    OTHER_INSTALL_REMEDY,
    SESSION_OUTDATED,
    STOP_THE_DAEMON,
    unconfirmedDaemon,
} from "./unconfirmed-daemon";

export { OTHER_INSTALL_REMEDY, SESSION_OUTDATED, STOP_THE_DAEMON, unconfirmedDaemon };

/** What {@link unconfirmedDaemon} says, as a notice that comes by itself has it: a stop serves every update. The log and the statuses have the whole. */
export const UNCONFIRMED_DAEMON_NOTICE = `The daemon that runs is not confirmed as this install's, as after an update. ${STOP_THE_DAEMON} If this comes back and you use two harnesses, install the same release for both. ${REST}`;

const REPEATED_TIMEOUT_ANNOUNCE_COUNT = 3;

const AWS_CONFIG_MAX_BYTES = 256 * 1024;
const AWS_MAX_PROFILES = 5;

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

export function harnessHint(env: Readonly<Record<string, string | undefined>>): string {
    let selection: AwsSourceSelection;
    try {
        selection = selectAwsSource(env);
    } catch (error) {
        return error instanceof AwsSourceError
            ? `The AWS source selection is not admissible (${error.field}: ${error.code}). ${error.field === "AWS_REGION" ? "Set AWS_REGION" : "Correct it"}, or unset AWS_PROFILE.`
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

/** The advice that stands beside an obstacle. A launcher that its directory keeps out has the reason of a damaged package, and a new install meets the same directory. Where this build has not run yet, a restart is no step. Beside a link in the place of a directory no advice of a result fits. */
export function adviceBeside<T>(reason: string, advice: T, obstacle?: string): T | null {
    const isAnswered = ["native_payload_invalid", "native_probe_unavailable"].includes(reason);
    return (isAnswered && obstacle !== undefined) || namesLink(obstacle) ? null : advice;
}

/** {@link unconfirmedDaemon}, but nothing where `obstacle` names a link, which a daemon of this install would meet too. */
export const unconfirmedBeside = (state: unknown, reason: unknown, obstacle?: string) =>
    namesLink(obstacle) ? undefined : unconfirmedDaemon(state, reason);

export const START_NOTICE_REMEDY = "Run `eidnara doctor` for details.";

/** {@link START_NOTICE_REMEDY} with the harness that the doctor would ask for. */
export const startNoticeRemedy = (harness: HarnessId): string =>
    `Run \`eidnara doctor --harness ${harness}\` for details.`;

/** Where the daemon's log is, in a user's own words: the plugin's log has the same name and another directory. */
const DAEMON_LOG = "~/.local/share/.eidnara-coordination/eidnara.log (or under $XDG_DATA_HOME)";

export const STORAGE_UNAVAILABLE_NOTICE =
    "Eidnara is off in this process: its daemon is running, but its memory store did not open (storage_unavailable). " +
    `The \`store open failed\` line in ${DAEMON_LOG} gives the kind of failure; once that is ` +
    "repaired, run `eidnara daemon restart`. The Memory Store reset in section 5 of " +
    "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md moves one of an earlier " +
    "baseline aside: messages, summaries, prompts, notes; statements stay.";

/**
 * The notice of a terminal for which the running daemon has no connection. The number is
 * `HostLimits::default().max_connections`; `__fixtures__/connections.json` ties this text to it. The wait covers the pause
 * that the transport makes behind failed connects, thirty seconds at most.
 */
export const CONNECTIONS_FULL_NOTICE =
    "Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). " +
    "Close another terminal, wait half a minute, and send your next message here.";

export const KERNEL_UNSUPPORTED_NOTICE =
    "Eidnara's project memory is off: this build cannot use the Kernel store (kernel_unavailable: store_unsupported). " +
    `The \`kernel store open failed\` line in ${DAEMON_LOG}, or where a host.connection_file daemon was started, ` +
    "names the file and the kind of failure. If it offers an empty store, the Kernel reset in section 5 of " +
    "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md has the steps; it gives up " +
    "the stored statements.";

/** The notice for a Kernel store that did not open for a reason that can pass, or for a read of an open one that gave the same answer. */
export const KERNEL_UNAVAILABLE_NOTICE =
    "Eidnara's project memory is off: the Kernel store could not be opened or read (kernel_unavailable: " +
    "store_unavailable). `eidnara daemon doctor` shows its state. Where the store did not open, the `kernel store " +
    `open failed\` line in ${DAEMON_LOG} names the file and the kind of failure: check that file, its disk and ` +
    "what else holds the store, then run `eidnara daemon restart`. For a host.connection_file daemon, do this where " +
    "it was started.";

/** For the daemon of a `host.connection_file`, which `eidnara daemon stop` does not end. */
export const NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE =
    "Eidnara is off in this process: the daemon that your host.connection_file names is of another build " +
    "(incompatible_daemon). Stop it where it was started, start this install's there, and send your next message.";

/**
 * For a `host.connection_file` that is not there. The log gets it as it stands, and a user reads the path behind it.
 * Eidnara starts no daemon for that setting.
 */
export const CONNECTION_FILE_ABSENT_NOTICE =
    "Eidnara is off in this process: the file that host.connection_file names is not there, so messages go out without " +
    "Eidnara. Start its daemon, wait half a minute, and send the next one. Or take that setting out and open the harness again.";

/** Shown once in a session whose pass the daemon refused with `session_state_unsupported`. */
export const SESSION_STATE_UNSUPPORTED_NOTICE =
    "Eidnara leaves this session's requests as they are: the daemon runs, but its build does not know this session's " +
    "stored state, as a newer build writes it (session_state_unsupported), so the session goes on without Eidnara's " +
    "passes. Run that build's daemon with its plugin, or begin a new session.";

/**
 * Shown once, with the daemon's message behind it, in a session whose pass, or the discovery ahead of it, the daemon
 * refused with `session_unresolved`.
 * It says what becomes of the session, and the message says why and what to do. The refusal is of a session id that
 * another project root or another person holds, so these words name no other project, root, path or person.
 */
export const SESSION_UNRESOLVED_NOTICE =
    "Eidnara leaves this session's requests as they are, so the session goes on here without Eidnara's summaries and " +
    "memory (session_unresolved):";

/** What the log has of a {@link newStoreNotice}. It names no path. */
const NEW_STORE_LOGGED = "Eidnara found no store and begins a new, empty one.";
const NEW_STORE_LEAD = "Eidnara found no store at ";

/**
 * Of a start that found no store in `directory` and begins one there. A text of more than `limit` characters, by default
 * those of a toast, has the end of `directory` alone.
 */
export const newStoreNotice = (directory: string, limit = 512): string => {
    const stop = stopOf(dirname(dirname(directory)));
    const about = (shown: string): string =>
        `${NEW_STORE_LEAD}${shown} and begins a new, empty one. If you had memory here before, its disk may not be mounted, or ` +
        `\`XDG_DATA_HOME\` is not set as it was then: close every harness and run ${stop}. Once it says ` +
        "`(stopped)` or `(already_stopped)`, mount the disk or set the variable, and open the harness again. What was saved until then " +
        "stays in the new store.";
    const room = limit - about("").length;
    const shown = shownFilePath(directory, room);
    return about(shown.length > room ? shownFilePath(directory, room - 1) : shown);
};

/** The title of a {@link newStoreNotice}, with which Eidnara is not off, or `undefined` of another notice. */
export const newStoreTitle = (notice: string): string | undefined =>
    notice.startsWith(NEW_STORE_LEAD) ? NEW_STORE_TITLE : undefined;

/** Why the daemon composed no project memory where the user can do something about its Kernel store. */
export type KernelStoreRefusal = "store_unsupported" | "store_unavailable";

export const KERNEL_NOTICES: Readonly<Record<KernelStoreRefusal, string>> = {
    store_unsupported: KERNEL_UNSUPPORTED_NOTICE,
    store_unavailable: KERNEL_UNAVAILABLE_NOTICE,
};

/**
 * `notice`, which tells of a store that did not open. Where one of that store's directories below the data root of `env` is a
 * link, its first sentence stays, and the link is named in the place of the log and the reset. That form holds a path, so
 * the log gets `notice`.
 */
function storeNotice(notice: string, env: Readonly<Record<string, string | undefined>>): string {
    const data = resolveLifecycleDataRoot(env);
    const isOfMemory = notice === STORAGE_UNAVAILABLE_NOTICE;
    const places = PLACES_OF[isOfMemory ? "storage_unavailable" : "kernel_unavailable"];
    const link = data.ok ? linkObstacle(data.root, places, true) : undefined;
    if (link === undefined) return notice;
    const isOff = notice.slice(0, notice.indexOf(").") + 2);
    return `${isOff} ${shownPlainText(link, Number.POSITIVE_INFINITY)} Then open the harness again.`;
}

/**
 * What is shown of {@link KERNEL_NOTICES}, by {@link storeNotice} for the refusal that a link can cause. With no `env`, as
 * of a daemon that `host.connection_file` names, no directory here is looked at.
 */
export function kernelNotice(
    refusal: KernelStoreRefusal,
    env?: Readonly<Record<string, string | undefined>>,
): string {
    const notice = KERNEL_NOTICES[refusal];
    return env && refusal === "store_unavailable" ? storeNotice(notice, env) : notice;
}

export function managedStartNotice(
    reason: string,
    remediation: string | null,
    env: Readonly<Record<string, string | undefined>>,
    harness: HarnessId,
    attempts = 1,
    state?: string,
    obstacle = "",
): string {
    if (reason === "connections_full") return CONNECTIONS_FULL_NOTICE;
    const unconfirmed = unconfirmedDaemon(state, reason);
    if (unconfirmed) return `Eidnara is off in this process (${reason}). ${unconfirmed}`;
    const suggested = remediation ? `Suggested fix: ${remediation.replaceAll("_", " ")}.` : "";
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
    const step = namesLink(obstacle) ? "" : hint;
    return [lead, step, obstacle, startNoticeRemedy(harness)].filter(Boolean).join(" ");
}

/**
 * Each announcer delivers each persistent refusal once, by its advice where `unconfirmedDaemon` has one and by its
 * reason elsewhere, and each retried timeout reason once it
 * has recurred `REPEATED_TIMEOUT_ANNOUNCE_COUNT` times. Refusals received before listener registration
 * are queued for the first listener. A listener takes the notice to show, the one to log, which names no path, and whether
 * it says that this process gets no daemon, as one about a start that only ran out of its time does not.
 */
export function createStartRefusalAnnouncer(
    env: () => Readonly<Record<string, string | undefined>>,
    harness: HarnessId,
) {
    const announced = new Set<string>();
    const timeouts = new Map<string, number>();
    const countedAttempts = new WeakSet<object>();
    type Told = [notice: string, logged: string, isWithoutDaemon: boolean];
    const pending: Told[] = [];
    let deliver: ((...told: Told) => void) | undefined;
    // Apart from the start's reasons, which are strings of the daemon's.
    const told = new Set<string>();
    // A listener that throws or rejects costs its notice and nothing else: a rejection nobody catches
    // would end the harness, and a throw would fail the daemon demand that raised the notice.
    const hand = (listener: NonNullable<typeof deliver>, ...message: Told): void => {
        void (async () => listener(...message))().catch(() => undefined);
    };
    const emit = (...message: Told): void => {
        if (deliver) hand(deliver, ...message);
        else pending.push(message);
    };
    const once = (key: string, notice: string, isWithoutDaemon = false, logged = notice): void => {
        if (told.has(key)) return;
        told.add(key);
        emit(notice, logged, isWithoutDaemon);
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
            const unconfirmed = unconfirmedBeside(state, reason, obstacle);
            if (announced.has(unconfirmed ?? reason)) return;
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
            announced.add(unconfirmed ?? reason);
            logFact("start_refused", { reason });
            const advice = adviceBeside(reason, remediation, obstacle);
            const asked = unconfirmed && state;
            const notice = (known?: string): string =>
                managedStartNotice(reason, advice, env(), harness, attempts, asked, known);
            // Settings of AWS that refused the start are a cause of their own. With a link beside them the notice is too
            // long, and the next start names that.
            const isOfAws = state === "unavailable" && reason === "harness_unavailable";
            const known = isOfAws && harnessHint(env()) !== "" ? undefined : obstacle;
            const shown = known && shownPlainText(known, Number.POSITIVE_INFINITY);
            const logged = notice();
            const told =
                unconfirmed && unconfirmed !== SESSION_OUTDATED
                    ? logged.replace(unconfirmed, UNCONFIRMED_DAEMON_NOTICE)
                    : notice(shown);
            emit(told, logged, isPersistentStartRefusal(reason));
        },
        storageUnavailable(): void {
            if (told.has("storage")) return;
            const notice = STORAGE_UNAVAILABLE_NOTICE;
            once("storage", storeNotice(notice, env()), true, notice);
        },
        foreignDaemon: () => once("foreign daemon", NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE, true),
        connectionFileAbsent: (file: string) =>
            once(
                "connection file",
                `${CONNECTION_FILE_ABSENT_NOTICE} The file: ${shownFilePath(file)}`,
                true,
                CONNECTION_FILE_ABSENT_NOTICE,
            ),
        network: (notice: string) => once("network", notice),
        newStore: (directory: string) =>
            once("new store", newStoreNotice(directory), false, NEW_STORE_LOGGED),
        kernelRefused(refusal: KernelStoreRefusal, isNamedDaemon = false): void {
            if (told.has(`kernel ${refusal}`)) return;
            const shown = kernelNotice(refusal, isNamedDaemon ? undefined : env());
            once(`kernel ${refusal}`, shown, false, KERNEL_NOTICES[refusal]);
        },
        listen(listener: NonNullable<typeof deliver>): void {
            deliver = listener;
            for (const message of pending.splice(0)) hand(listener, ...message);
        },
    };
}
