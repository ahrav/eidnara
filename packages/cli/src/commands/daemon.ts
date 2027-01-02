import { parse } from "node:path";
import { shownFilePath, shownPlainText } from "@eidnara/opencode/config/schema/eidnara";
import { bedrockEndpointReport, NOT_SHOWN } from "@eidnara/opencode/shared/bedrock";
import { captureQueueLines } from "@eidnara/opencode/shared/capture-queue";
import {
    createManagedLifecyclePolicy,
    type DaemonReason,
    type DaemonResultV1,
    installedLauncherDigest,
    type LifecycleCommand,
    payloadRefusal,
    resolveLifecycleDataRoot,
    sensitiveRootsFor,
} from "@eidnara/opencode/shared/host-lifecycle";
import { evaluateWire } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import { remediationForReason } from "@eidnara/opencode/shared/host-lifecycle/contract";
import { EXTRA_CA_VARIABLE } from "@eidnara/opencode/shared/host-lifecycle/network-settings";
import {
    adviceBeside,
    harnessHint,
    newStoreNotice,
    unconfirmedDaemon,
} from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import {
    certificatesNotice,
    networkLines,
    restartLoss,
} from "@eidnara/opencode/shared/network-report";
import { openFilesText } from "@eidnara/opencode/shared/open-files";
import { sanitizeDiagnosticText } from "@eidnara/opencode/shared/redaction";
import {
    formatAwsCredentialsHealth,
    UNKNOWN_AWS_CREDENTIALS,
} from "@eidnara/opencode/shared/source-health";
import { TERMINAL_CONTROL_CHARS } from "../lib/terminal-text";

const ACTIONS = new Set<LifecycleCommand>(["start", "stop", "restart", "status", "doctor"]);

/** Parent package this command reports to the managed lifecycle policy; the host release contract lists it under `packages.parents`. */
export const PARENT_PACKAGE_NAME = "@eidnara/cli";

export function buildSuffix(): string {
    const digest = installedLauncherDigest(import.meta.url, PARENT_PACKAGE_NAME);
    return digest === undefined ? "" : ` (eidnara-host SHA-256 ${digest})`;
}

/** Bounds redacted version text so a peer cannot flood the terminal or the JSON result. */
const MAX_VERSION_TEXT_LEN = 128;

/**
 * What a `start` or a `restart` says where the daemon that it has just started from this install's own payload names
 * another wire word than this package's, for which `status` answers `incompatible_daemon`. Such a daemon is not "from
 * before an upgrade": the packages in the install directory are of two builds, and no restart ends that.
 */
export const TWO_BUILDS_INSTALLED =
    "This command started the daemon that this install directory holds, and the `eidnara` of the same directory does " +
    "not take that daemon for its own: the packages in the directory are of two builds. `eidnara daemon restart` " +
    "does not help. Load all five packages of one release, have `package.json` name all five, remove `node_modules` " +
    "and `package-lock.json`, run `npm install`, and then run `eidnara daemon stop`.";

interface DaemonPolicy {
    start(): Promise<DaemonResultV1>;
    stop(): Promise<DaemonResultV1>;
    restart(): Promise<DaemonResultV1>;
    status(): Promise<DaemonResultV1>;
    doctor(): Promise<DaemonResultV1>;
    /** What the refusal of `result` knew beside its reason. It can name a path, so the JSON object holds none. */
    obstacle?(result: DaemonResultV1): string | undefined;
    /** The directory in which the start or restart of `result` begins a new store. The JSON object holds none here either. */
    newStore?(result: DaemonResultV1): string | undefined;
}

export interface DaemonCommandDependencies {
    createPolicy: (
        env: Record<string, string | undefined>,
        action: LifecycleCommand,
    ) => DaemonPolicy;
    stdout: (line: string) => void;
    stderr: (line: string) => void;
    env: Record<string, string | undefined>;
}

const defaultDependencies: DaemonCommandDependencies = {
    createPolicy: (env, action) =>
        createManagedLifecyclePolicy({
            mode: action === "status" || action === "doctor" ? "observational" : "mutating",
            declaringModuleUrl: import.meta.url,
            parentPackageName: PARENT_PACKAGE_NAME,
            env,
        }),
    stdout: (line) => console.log(line),
    stderr: (line) => console.error(line),
    env: process.env,
};

function usage(): string {
    return "Usage: eidnara daemon <start|stop|restart|status|doctor> [--json]";
}

function parseArgs(args: string[]): { action: LifecycleCommand; json: boolean } | null {
    if (args.length < 1 || args.length > 2) return null;
    const [action, option] = args;
    if (action === undefined || !ACTIONS.has(action as LifecycleCommand)) return null;
    if (option !== undefined && option !== "--json") return null;
    return { action: action as LifecycleCommand, json: option === "--json" };
}

async function invoke(policy: DaemonPolicy, action: LifecycleCommand): Promise<DaemonResultV1> {
    switch (action) {
        case "start":
            return policy.start();
        case "stop":
            return policy.stop();
        case "restart":
            return policy.restart();
        case "status":
            return policy.status();
        case "doctor":
            return policy.doctor();
    }
}

/**
 * The answer of a restart that would lose the address of the daemon's Bedrock calls, and is not made: it takes the
 * environment of this terminal, which can lack the user's gateway. The native restart refuses other credentials with
 * the same reason. A daemon without an address of its own, or one that does not tell, is restarted.
 */
function lostBedrock(
    running: DaemonResultV1 | undefined,
    env: Record<string, string | undefined>,
): DaemonResultV1 | undefined {
    if (!running?.bedrock_endpoint) return undefined;
    // One that the daemon does not show cannot be compared, so the terminal may lack it.
    const canBeLost =
        running.bedrock_endpoint === NOT_SHOWN ||
        bedrockEndpointReport(running.bedrock_endpoint, env)?.differs;
    if (!canBeLost) return undefined;
    return {
        ...running,
        command: "restart",
        ok: false,
        reason: "harness_unavailable",
        remediation: null,
        effects: { stop_committed: false, start_committed: false },
    };
}

function redactResult(
    result: DaemonResultV1,
    env: Record<string, string | undefined>,
): DaemonResultV1 {
    const root = resolveLifecycleDataRoot(env);
    const sensitiveRoots = "root" in root ? sensitiveRootsFor(root.root, env) : [];
    const redact = (value: string | null): string | null => {
        if (value === null) return null;
        try {
            // Version text may embed a sensitive root mid-string, so redaction replaces every occurrence.
            let redacted = value;
            for (const sensitiveRoot of sensitiveRoots) {
                // A filesystem root such as `/` names nothing private and would
                // match every separator, including the one in `eidnara-host/0.1.0`.
                if (parse(sensitiveRoot).root === sensitiveRoot) continue;
                redacted = redacted.split(sensitiveRoot).join("<data-root>");
            }
            redacted = sanitizeDiagnosticText(redacted).replace(TERMINAL_CONTROL_CHARS, " ");
            return redacted.length > MAX_VERSION_TEXT_LEN
                ? redacted.slice(0, MAX_VERSION_TEXT_LEN)
                : redacted;
        } catch {
            return "<REDACTED>";
        }
    };
    return {
        ...result,
        versions: {
            release: redact(result.versions.release),
            // Although `proof` is typed as a literal, it comes from peer data and must be redacted before casting.
            proof: redact(result.versions.proof) as DaemonResultV1["versions"]["proof"],
            daemon: redact(result.versions.daemon),
            ...(result.versions.wire === undefined ? {} : { wire: redact(result.versions.wire) }),
            context: redact(result.versions.context),
            local_embeddings: redact(result.versions.local_embeddings),
            model_execution: redact(result.versions.model_execution),
        },
    };
}

function renderDaemonCheck(check: DaemonResultV1["checks"][number]): string {
    const remediation = check.remediation === null ? "" : ` remediation=${check.remediation}`;
    return `${check.id}: ${check.status} (${check.reason})${remediation}`;
}

/** The warning for a daemon that runs, by its lock and its record, and gave no report of its own. */
function isMissingReport(check: DaemonResultV1["checks"][number]): boolean {
    return check.reason === "host_status_unobserved";
}

export interface DaemonStorageCheck {
    status: "pass" | "warn" | "fail" | "info";
    message: string;
    /** The reason that `message` names. */
    reason?: DaemonReason;
    /** The fault is that of the package beside this command, which a plugin need not share. */
    ofPackage?: true;
    /** What the same report says of the summarizer's models. */
    summarizerFailures?: DaemonResultV1["summarizer_failures"];
    /** What the same report says of a limit on open files that is too low. */
    openFiles?: DaemonResultV1["open_files"];
    /** What the same report says of the messages that wait to be read for memory, of every project. */
    captureQueue?: DaemonResultV1["memory_capture"];
}

/** What the policy knew of a refusal, escaped for a terminal, because a path in the text can hold a control character. */
function obstacleOf(policy: DaemonPolicy, result: DaemonResultV1): string | undefined {
    const known = policy.obstacle?.(result);
    return known && shownPlainText(known, Number.POSITIVE_INFINITY);
}

type DoctorReport = DaemonResultV1 & { obstacle?: string | undefined };

/** `runDaemonDoctor` checks the managed daemon selected by the process environment. */
export async function runDaemonDoctor(): Promise<DoctorReport> {
    const policy = defaultDependencies.createPolicy(defaultDependencies.env, "doctor");
    const result = await policy.doctor();
    return { ...result, obstacle: obstacleOf(policy, result) };
}

/** The line for a daemon of which there is no report: a failure where none can start. */
function unreportedDaemon(result: DoctorReport): DaemonStorageCheck {
    const { state, reason, obstacle } = result;
    const remediation = adviceBeside(reason, result.remediation, obstacle);
    const found = `Daemon ${state} (${reason}).`;
    if (reason === "not_running")
        return {
            status: "info",
            reason,
            message: `${found} A harness starts it when a session needs it. Where one said that it did not start, its notice names the reason.`,
        };
    if (remediation === "wait_and_retry") return { status: "info", reason, message: found };
    // Neither warning names the daemon's state, because without an answer of the daemon the state is a guess from the directories that exist.
    if (reason === "native_probe_unavailable")
        return {
            status: "warn",
            reason,
            message:
                obstacle ??
                `The daemon's state could not be read (${reason}), as behind an upgrade. If Eidnara is off, close every harness. After an update of Eidnara alone with the daemon left running, run \`eidnara daemon restart\` with the HOME, XDG variables, API keys, AWS and proxy variables that the harness has; it keeps the harness release the daemon was started with. In every other case, or where the restart answers \`harness_unavailable\`, run \`eidnara daemon stop\`. Then open the harness again.`,
        };
    const advice = remediation === null ? "" : `Remediation: ${remediation}.`;
    const known = obstacle ?? unconfirmedDaemon(state, reason);
    if (known === undefined && /^(native_payload_|unsupported_install_layout)/.test(reason))
        return {
            status: "warn",
            reason,
            message: `The package beside this command cannot be used (${reason}). A harness starts the daemon from the one beside its plugin. ${advice}`,
            ofPackage: true,
        };
    const refused = `No daemon can start (${reason}).`;
    const message = [refused, known, advice].filter(Boolean).join(" ");
    return { status: "fail", reason, message };
}

/**
 * The storage check of the daemon's report, or the warning that a running daemon gave none, or why there is no
 * report. `daemonStorageCheck` resolves to `undefined` if `doctor()` throws or its promise rejects, and for a
 * daemon that is well and has no storage check.
 */
export async function daemonStorageCheck(
    doctor: () => Promise<DoctorReport> = runDaemonDoctor,
    env: Record<string, string | undefined> = process.env,
): Promise<DaemonStorageCheck | undefined> {
    let result: DoctorReport;
    try {
        result = await doctor();
    } catch {
        return undefined;
    }
    const check =
        result.checks.find((entry) => entry.id === "readiness.storage") ??
        result.checks.find(isMissingReport);
    // What another build's daemon says of its store is no answer for a harness of this install, which that daemon keeps out.
    const isAnother = !result.ok && unconfirmedDaemon(result.state, result.reason) !== undefined;
    if (isAnother) return unreportedDaemon(result);
    if (check === undefined) return result.ok ? undefined : unreportedDaemon(result);
    const lead = isMissingReport(check) ? "The daemon runs but gave no report. " : "";
    const certificates = result.network?.left_out[EXTRA_CA_VARIABLE];
    const endpoint = bedrockEndpointReport(result.bedrock_endpoint, env);
    const troubled = certificates !== undefined || endpoint?.differs === true;
    const beside = [
        ...(certificates === undefined ? [] : [certificatesNotice(certificates)]),
        ...(endpoint === undefined ? [] : [endpoint.text]),
    ];
    return {
        status:
            check.status === "skip"
                ? "info"
                : check.status === "pass" && troubled
                  ? "warn"
                  : check.status,
        reason: check.reason,
        message: [`${lead}Daemon check ${renderDaemonCheck(check)}`, beside.join(" ")]
            .filter(Boolean)
            .join(". "),
        ...(result.summarizer_failures === undefined
            ? {}
            : { summarizerFailures: result.summarizer_failures }),
        ...(result.open_files === undefined ? {} : { openFiles: result.open_files }),
        ...(result.memory_capture === undefined ? {} : { captureQueue: result.memory_capture }),
    };
}

export type DaemonStorageObservation = () => Promise<DaemonStorageCheck | undefined>;

/** The first call reads the daemon; every later call returns that same observation. */
export function observeDaemonStorage(
    doctor: () => Promise<DoctorReport> = runDaemonDoctor,
): DaemonStorageObservation {
    let observed: Promise<DaemonStorageCheck | undefined> | undefined;
    return () => {
        observed ??= daemonStorageCheck(doctor);
        return observed;
    };
}

export const EXPLICIT_CONNECTION_STORAGE: DaemonStorageCheck = {
    status: "info",
    message: "Daemon storage is not checked for an explicit connection (host.connection_file).",
};

/**
 * A harness configured with `host.connection_file` connects to the daemon identified by that file. The package beside
 * this command is the plugin's too in an install as the README describes it, so where that one cannot be used, the
 * plugin at `pluginRoot` is asked for its own. A plugin that nobody can locate leaves the warning as it is.
 */
export async function harnessStorageCheck(
    observe: DaemonStorageObservation,
    connectionFile: string | undefined,
    pluginRoot: () => string | undefined,
): Promise<DaemonStorageCheck | undefined> {
    if (connectionFile !== undefined) return EXPLICIT_CONNECTION_STORAGE;
    const check = await observe();
    if (check?.ofPackage === undefined) return check;
    const root = pluginRoot();
    const reason = root === undefined ? undefined : payloadRefusal(root);
    if (reason === undefined) return check;
    const remediation = remediationForReason(reason);
    const advice = remediation === null ? "" : ` Remediation: ${remediation}.`;
    return {
        status: "fail",
        reason,
        message: `The daemon package that the plugin needs is missing or damaged (${reason}), so no daemon can start.${advice}`,
    };
}

export function renderDaemonHuman(
    result: DaemonResultV1,
    obstacle?: string,
    dataRoot?: string,
    /** The daemon is one that this command started from this install: the words for one from before an upgrade do not fit. */
    startedHere = false,
): string {
    // Without the daemon's own report nothing vouches for `healthy`.
    const reason =
        result.reason === "healthy" && result.checks.some(isMissingReport)
            ? "no report"
            : result.reason;
    // The state of a daemon at which nobody could look is a guess from the directories that exist.
    const isGuess = result.reason === "native_probe_unavailable" && obstacle !== undefined;
    const lines = [`Daemon ${result.command}: ${isGuess ? "unknown" : result.state} (${reason})`];
    if (dataRoot !== undefined) lines.push(`Data root: ${dataRoot}`);
    // A restart with a damaged package gives the same state and reason, and leaves the running daemon in service.
    const unconfirmed =
        !startedHere && result.command !== "restart" && !result.ok
            ? unconfirmedDaemon(result.state, result.reason)
            : undefined;
    const known = unconfirmed ?? obstacle;
    if (known !== undefined) lines.push(known);
    const remediation = adviceBeside(result.reason, result.remediation, obstacle);
    if (remediation !== null) {
        lines.push(`Remediation: ${remediation}`);
    }
    if (result.effects !== null) {
        lines.push(
            `Effects: stop_committed=${result.effects.stop_committed} start_committed=${result.effects.start_committed}`,
        );
    }
    if (result.readiness !== null) {
        for (const component of ["transport", "storage", "local_embeddings"] as const) {
            const readiness = result.readiness[component];
            if (readiness !== undefined) {
                lines.push(`Readiness ${component}: ${readiness.state} (${readiness.reason})`);
            }
        }
        lines.push(
            `AWS credentials: ${formatAwsCredentialsHealth(result.aws_credentials ?? UNKNOWN_AWS_CREDENTIALS)}`,
        );
        for (const [harness, { models }] of Object.entries(result.summarizer_failures ?? {})) {
            const failed = models.map(({ position, cause }) => `model ${position} (${cause})`);
            lines.push(
                `Summarizer: last try failed for ${harness}, by the place in the model chain: ${failed.join(", ")}`,
            );
        }
        if (result.open_files !== undefined) lines.push(openFilesText(result.open_files));
        if (result.memory_capture !== undefined) {
            lines.push(...captureQueueLines(result.memory_capture));
        }
        // Unobserved kernel readiness renders as `unknown` so the line is never omitted.
        const kernel = result.readiness.kernel;
        lines.push(
            kernel === undefined
                ? "Readiness kernel: unknown"
                : `Readiness kernel: ${kernel.state} (${kernel.reason})`,
        );
    }
    for (const check of result.checks) {
        lines.push(`Check ${renderDaemonCheck(check)}`);
    }
    const versions = Object.entries(result.versions)
        .filter((entry): entry is [string, string] => entry[1] !== null)
        .map(([name, value]) => `${name}=${value}`);
    if (versions.length > 0) {
        lines.push(`Versions: ${versions.join(" ")}`);
    }
    return lines.join("\n");
}

export async function runDaemonCommand(
    args: string[],
    dependencies: DaemonCommandDependencies = defaultDependencies,
): Promise<number> {
    const parsed = parseArgs(args);
    if (parsed === null) {
        dependencies.stderr(usage());
        return 2;
    }

    let result: DaemonResultV1;
    let obstacle: string | undefined;
    let kept: DaemonResultV1 | undefined;
    let replaced: DaemonResultV1 | undefined;
    let twoBuilds = false;
    try {
        const policy = dependencies.createPolicy(dependencies.env, parsed.action);
        if (parsed.action === "restart") {
            replaced = await policy.status().catch(() => undefined);
            kept = lostBedrock(replaced, dependencies.env);
        }
        result = kept ?? (await invoke(policy, parsed.action));
        const startedHere =
            !kept &&
            result.ok &&
            ((parsed.action === "start" && result.reason === "started") ||
                (parsed.action === "restart" && result.effects?.start_committed === true));
        // The started daemon's own wire word stands in the start's result; the same word is what `status` judges by.
        const wire = result.versions.wire;
        if (startedHere && typeof wire === "string" && !evaluateWire(wire).ok) {
            result = {
                ...result,
                ok: false,
                reason: "incompatible_daemon",
                remediation: "reinstall_eidnara",
            };
            twoBuilds = true;
        }
        if (!parsed.json) {
            // Only the policy's own refusal has this state. The launcher gives the reason for other causes too and does not
            // say which, and a restart that is not made was refused by none of them.
            const policyRefusedAwsSource =
                result.reason === "harness_unavailable" && result.state === "unavailable";
            const cause = policyRefusedAwsSource ? harnessHint(dependencies.env) : "";
            obstacle =
                shownPlainText(cause, Number.POSITIVE_INFINITY) || obstacleOf(policy, result);
            const begun = policy.newStore?.(result);
            if (begun) obstacle = newStoreNotice(begun, Number.POSITIVE_INFINITY);
        }
    } catch {
        dependencies.stderr(
            `Daemon ${parsed.action} failed before a lifecycle result could be formed.`,
        );
        return 1;
    }

    let rendered: string;
    let ok: boolean;
    try {
        const redacted = redactResult(result, dependencies.env);
        const doctor = parsed.action === "doctor";
        const endpoint =
            doctor || kept
                ? bedrockEndpointReport(redacted.bedrock_endpoint, dependencies.env)
                : undefined;
        // For a person at this terminal, who has to tell one root from another: the path in full, where `redactResult` masks
        // it. It stands wherever a root resolves, also one that a later check refuses, and is no part of the result.
        const root =
            parsed.action === "status" ? resolveLifecycleDataRoot(dependencies.env) : undefined;
        const dataRoot = root?.ok ? shownFilePath(root.root, Number.POSITIVE_INFINITY) : undefined;
        const lines = [
            renderDaemonHuman(
                redacted,
                twoBuilds ? TWO_BUILDS_INSTALLED : obstacle,
                dataRoot,
                twoBuilds,
            ),
        ];
        if (kept) {
            lines.push(
                "The daemon was not restarted: a restart takes this terminal's environment, and the daemon's address for " +
                    (kept.bedrock_endpoint === NOT_SHOWN
                        ? "Bedrock could be lost. Run `eidnara daemon stop`, and start again where that address is set."
                        : "Bedrock would be lost. Run it in a terminal that has that address."),
            );
        }
        if (endpoint) lines.push(endpoint.text);
        if (doctor && redacted.network) {
            lines.push(...networkLines(redacted.network, dependencies.env));
        }
        const loss = result.effects?.start_committed && restartLoss(replaced, dependencies.env);
        if (loss) lines.push(loss);
        const otherBuild = ["incompatible_daemon", "incompatible_module"];
        const unread = [
            replaced?.bedrock_endpoint === undefined && "Bedrock address",
            replaced?.network === undefined && "network settings",
        ].filter(Boolean);
        if (result.ok && otherBuild.includes(replaced?.reason ?? "") && unread.length > 0) {
            lines.push(
                `The daemon that ran before was of another Eidnara build and did not tell its ${unread.join(" and ")}. ` +
                    "The daemon has this terminal's now.",
            );
        }
        rendered = parsed.json ? JSON.stringify(redacted) : lines.join("\n");
        ok = redacted.ok;
    } catch {
        dependencies.stderr(
            `Daemon ${parsed.action} produced a result that could not be rendered safely.`,
        );
        return 1;
    }
    dependencies.stdout(rendered);
    return ok ? 0 : 1;
}
