import {
    type AwsProfileSource,
    AwsSourceError,
    type AwsSourceSelection,
    selectAwsSource,
} from "../host-client/aws-source";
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

export const START_NOTICE_REMEDY = "Run `eidnara doctor` for details.";
/** Names the stop and not doctor, which asks the daemon that runs how it is, and finds nothing wrong with one of another install. */
export const OTHER_INSTALL_REMEDY =
    "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, and open the harness again. " +
    "If this comes back and you use two harnesses, install the same release for both.";

export const STORAGE_UNAVAILABLE_NOTICE =
    "Eidnara is off in this process: its daemon is running, but its memory store did not open (storage_unavailable). " +
    "Run `eidnara daemon doctor`, and find the `store open failed` line in the daemon log, " +
    "<data home>/.eidnara-coordination/eidnara.log, for the cause. The Memory Store reset in section 5 of " +
    "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md applies to a store created under " +
    "an earlier baseline and discards the Memory Store's stored memories for every project.";

export const KERNEL_UNSUPPORTED_NOTICE =
    "Eidnara's project memory is off: the daemon runs, but this build cannot use the Kernel store that holds " +
    "stored statements (kernel_unavailable: store_unsupported), so this session starts without them. " +
    "`eidnara daemon doctor` shows the store's state, and the `kernel store open failed` line in " +
    "<data home>/.eidnara-coordination/eidnara.log has the cause. Section 5 of " +
    "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md describes backup, restore, " +
    "and how to begin again with an empty store.";

/**
 * What to do where a start was refused by a daemon that runs and is not confirmed as this install's, as
 * behind an upgrade without `eidnara daemon stop`; `undefined` where none is. The pair proves no more: a
 * damaged package at hand and a damaged generation of the daemon that runs answer it too. The stop comes
 * first, since a reinstall alone meets the same daemon, and the advice of the result stays behind it.
 * That is so of a start alone. A restart answers the same pair where the package at hand is damaged.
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
): string {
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
    return [lead, hint, START_NOTICE_REMEDY].filter(Boolean).join(" ");
}

/**
 * Each announcer delivers each persistent refusal reason once, and each retried timeout reason once it
 * has recurred `REPEATED_TIMEOUT_ANNOUNCE_COUNT` times. Refusals received before listener registration
 * are queued for the first listener.
 */
export function createStartRefusalAnnouncer(
    env: () => Readonly<Record<string, string | undefined>>,
) {
    const announced = new Set<string>();
    const timeouts = new Map<string, number>();
    const countedAttempts = new WeakSet<object>();
    const pending: string[] = [];
    let deliver: ((notice: string) => void) | undefined;
    let storageAnnounced = false;
    let kernelAnnounced = false;
    // A listener that throws or rejects costs its notice and nothing else: a rejection nobody catches
    // would end the harness, and a throw would fail the daemon demand that raised the notice.
    const hand = (listener: (notice: string) => void, notice: string): void => {
        void (async () => listener(notice))().catch(() => undefined);
    };
    const emit = (notice: string): void => {
        if (deliver) hand(deliver, notice);
        else pending.push(notice);
    };
    return {
        /** Refusals that share an `attempt` came from one native start or probe and count once. */
        refused(
            reason: string,
            remediation: string | null,
            attempt?: object,
            state?: string,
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
            emit(managedStartNotice(reason, remediation, env(), attempts, state));
        },
        storageUnavailable(): void {
            if (storageAnnounced) return;
            storageAnnounced = true;
            emit(STORAGE_UNAVAILABLE_NOTICE);
        },
        kernelUnsupported(): void {
            if (kernelAnnounced) return;
            kernelAnnounced = true;
            emit(KERNEL_UNSUPPORTED_NOTICE);
        },
        listen(listener: (notice: string) => void): void {
            deliver = listener;
            for (const notice of pending.splice(0)) hand(listener, notice);
        },
    };
}
