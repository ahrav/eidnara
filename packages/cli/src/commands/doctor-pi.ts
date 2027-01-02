import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, lstatSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { basename, isAbsolute } from "node:path";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
    homeFault,
} from "@eidnara/opencode/config/config-paths";
import {
    checkNesting,
    emptyChainCause,
    findTierFile,
    normalizeSummarizerChain,
    readTierFile,
    SUMMARIZER_DISABLED,
    SUMMARIZER_DISABLED_NOTICE,
} from "@eidnara/opencode/config/fold-authority";
import { keysWithoutEffectText } from "@eidnara/opencode/config/keys-without-effect";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { triedMessagesText } from "@eidnara/opencode/shared/capture-queue";
import { daemonJobs } from "@eidnara/opencode/shared/credential-notice";
import { anyRelease } from "@eidnara/opencode/shared/harness-closure-fit";
import { fetchedPiPath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { doctorProjectLines, noProjectWarning } from "@eidnara/opencode/shared/memory-project";
import { openFilesText } from "@eidnara/opencode/shared/open-files";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { sanitizeDiagnosticText } from "@eidnara/opencode/shared/redaction";
import { shellQuote } from "@eidnara/opencode/shared/shell-quote";
import { lastFailedRun, summarizerDoctorText } from "@eidnara/opencode/shared/summarizer-failure";
import { loadPiConfig, loadPiConfigDetailed, unreadProjectFileNotice } from "@eidnara/pi/config";

import { ensurePiPackageEntry } from "../adapters/pi";
import { collectDiagnostics } from "../lib/diagnostics-pi";
import { endWithoutFailure } from "../lib/doctor-end";
import { changedMeanwhile } from "../lib/file-snapshot";
import { describeHistorySummarizerDumps } from "../lib/history_summarizer-dumps";
import { otherInstall } from "../lib/installed-package";
import { confirmPublicIssue, publicIssueArguments, readReport, titleOf } from "../lib/issue-body";
import { ConfigParseError, parseJsoncObject, writeEmptyUserConfig } from "../lib/jsonc-config";
import { EXCLUDE_SESSION_RECORDS } from "../lib/log-records";
import { readLogTailLines } from "../lib/log-tail";
import { bundleIssueReport } from "../lib/logs-pi";
import { describePastedText, describeSwitchesOff } from "../lib/pasted-text";
import {
    getEidnaraLogPath,
    getPiAgentDir,
    getPiUserExtensionsPath,
    hasPiAgentDir,
} from "../lib/paths";
import {
    detectPiBinary,
    eidnaraPiPackageEntry,
    getPiVersion,
    installedPiPackage,
    PI_MINIMUM_VERSION,
    PI_PACKAGE_NAME,
    type PiBinaryInfo,
    type PiPackageEntry,
} from "../lib/pi-helpers";
import {
    fetchedPi,
    isRunnersPlatform,
    PINNED_NODE,
    PINNED_PI_RELEASES,
    runnerRoot,
    whyNotPinned,
} from "../lib/pi-runner";
import { readPiSettings } from "../lib/pi-settings";
import { isPromptCancelledError, type PromptIO, promptIO } from "../lib/prompts";
import { copiedRelease, storeFromBeforeText } from "../lib/runner-copy";
import { standaloneVersion } from "../lib/semver";
import { missingLevelNotice } from "../lib/standing-researcher";
import { escapeControls, printableBlock, printableLine } from "../lib/terminal-text";
import { compareVersionStrings } from "../lib/version";
import {
    keylessModelNotice,
    uncallableModelWarning,
    waitingExtractionWarning,
    waitsWhileOffNotice,
} from "../lib/waiting-extraction";
import {
    buildSuffix,
    type DaemonStorageCheck,
    type DaemonStorageObservation,
    harnessStorageCheck,
    observeDaemonStorage,
} from "./daemon";

type CheckStatus = "pass" | "warn" | "fail" | "info";

interface CheckResult {
    status: CheckStatus;
    message: string;
}

interface RepairPlan {
    /** False when Pi is missing, reports no usable version, or is below the floor; the package entry then stays untouched. */
    hostSupported: boolean;
    addPackageEntry: boolean;
    writeUserConfig: boolean;
}

interface HealthReport {
    results: CheckResult[];
    repairPlan: RepairPlan;
    pass: number;
    warn: number;
    fail: number;
}

interface DoctorDeps {
    prompts: PromptIO;
    collectDiagnostics: typeof collectDiagnostics;
    detectPiBinary: () => PiBinaryInfo | null;
    getPiVersion: (piPath: string) => string | null;
    /** The `@eidnara/pi` directory of this install, which the entry that Pi loads is compared with. */
    installedPiPackage: () => string;
    /** The looks at a Pi for the daemon's own Pi calls. */
    runner: {
        whyNotPinned: typeof whyNotPinned;
        root: typeof runnerRoot;
        fetchedPi: typeof fetchedPi;
    };
    selfVersion: () => string;
    now: () => Date;
    /** Where the issue report is written. */
    reportDirectory: () => string;
    execFileSync: typeof execFileSync;
    spawnSync: typeof spawnSync;
}

export interface RunDoctorOptions {
    force?: boolean;
    issue?: boolean;
    cwd?: string;
    prompts?: PromptIO;
    deps?: Partial<DoctorDeps>;
    daemonStorage?: DaemonStorageObservation;
}

const DEFAULT_DEPS: DoctorDeps = {
    prompts: promptIO,
    collectDiagnostics,
    detectPiBinary,
    getPiVersion,
    installedPiPackage,
    runner: { whyNotPinned, root: runnerRoot, fetchedPi },
    selfVersion,
    now: () => new Date(),
    reportDirectory: tmpdir,
    execFileSync,
    spawnSync,
};

function depsFrom(options: RunDoctorOptions): DoctorDeps {
    return {
        ...DEFAULT_DEPS,
        prompts: options.prompts ?? DEFAULT_DEPS.prompts,
        ...options.deps,
    };
}

function selfVersion(): string {
    const req = createRequire(import.meta.url);
    for (const relPath of ["../../package.json", "../package.json"]) {
        try {
            const pkg = req(relPath) as { version?: unknown };
            if (typeof pkg.version === "string") return pkg.version;
        } catch {
            // `req` throws for a candidate path with no readable package.json.
        }
    }
    return "unknown";
}

/** Collapses multi-line output such as a stack trace to one quoted, bounded line. */
function describeVersionOutput(output: string): string {
    const MAX_CHARS = 120;
    const flattened = output.replace(/\s+/g, " ").trim();
    return JSON.stringify(
        flattened.length > MAX_CHARS ? `${flattened.slice(0, MAX_CHARS)}…` : flattened,
    );
}

/** The plugin log can be large, and one at a path that the user chose has no bound, so reads of it are bounded. */
const LOG_TAIL_BYTES = 64 * 1024;
/** Upper bound for one picker row: a project path plus a session id. */
const SESSION_LABEL_MAX_LENGTH = 120;
/** Upper bound for the last log line echoed into the doctor output. */
const LOG_LINE_MAX_LENGTH = 300;

function readLastNonEmptyLine(path: string): string | undefined {
    return readLogTailLines(path, LOG_TAIL_BYTES)
        .map((line) => line.trim())
        .filter(Boolean)
        .at(-1);
}

function add(results: CheckResult[], status: CheckStatus, message: string): void {
    results.push({ status, message });
}

const BY_SETUP =
    "run `eidnara setup --harness pi`, which leaves your Pi and your Node.js as they are";

/**
 * What there is for the daemon's own Pi calls: this Pi, where each file is one that the daemon takes, else what
 * setup fetched, and else the daemon's copy from an earlier session, which goes by its name here. `jobs` are what the daemon does
 * with it.
 */
function addPiRunner(
    results: CheckResult[],
    piPath: string,
    version: string,
    jobs: readonly string[],
    runner: DoctorDeps["runner"],
): void {
    const pi = { path: piPath, version };
    const why = runner.whyNotPinned(pi);
    if (why === undefined) {
        add(
            results,
            "pass",
            `Pi ${version} and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy`,
        );
        return;
    }
    const place = runner.root();
    const fetched = "root" in place ? runner.fetchedPi(fetchedPiPath(place.root), pi) : undefined;
    const newest = PINNED_PI_RELEASES.at(-1);
    // Setup fetches nothing where the daemon could not take it.
    const canFetch = "root" in place && isRunnersPlatform();
    const newer = (has: string) =>
        canFetch && has !== newest ? ` To fetch Pi ${newest} for them, ${BY_SETUP}.` : "";
    if (fetched !== undefined && fetched !== "torn") {
        add(
            results,
            "pass",
            `Setup fetched Pi ${fetched} and Node.js ${PINNED_NODE} for the daemon's own Pi calls, and each file is whole.${newer(fetched)}`,
        );
        return;
    }
    const torn =
        "what setup fetched for them is damaged, or of a release that this Eidnara does not take";
    const cause = `this one does not bring them: ${why}${fetched === undefined ? "" : `, and ${torn}`}`;
    const copied = copiedRelease("pi", undefined);
    if (copied === undefined)
        add(
            results,
            "warn",
            `The daemon's own Pi calls need Pi ${anyRelease(PINNED_PI_RELEASES)} under Node.js ${PINNED_NODE} from nodejs.org, and ${cause}. ` +
                `Without a Pi of its own the daemon does not ${jobs.join(" or ")} for Pi sessions.${canFetch ? ` To fetch one, ${BY_SETUP}.` : ""}`,
        );
    else
        add(
            results,
            "info",
            `The daemon has a copy of Pi ${copied} for its own Pi calls from an earlier session, and compares each file of it as it starts. It gets no other from here, since ${cause}.${newer(copied)}`,
        );
}

/** What the daemon does with a Pi of its own by the settings here, or all that it can do where they do not tell. */
function jobsIn(cwd: string): string[] {
    const EVERY = ["fold history", "sort memories"];
    try {
        const jobs = daemonJobs(loadPiConfigDetailed({ cwd }).config);
        return jobs.length > 0 ? jobs : EVERY;
    } catch {
        return EVERY;
    }
}

function printResult(prompts: PromptIO, result: CheckResult): void {
    const line = `${result.status.toUpperCase()} ${result.message}`;
    if (result.status === "pass") prompts.log.success(line);
    else if (result.status === "info") prompts.log.info(line);
    else if (result.status === "warn") prompts.log.warn(line);
    else console.error(line);
}

function summarize(results: CheckResult[]): Pick<HealthReport, "pass" | "warn" | "fail"> {
    return {
        pass: results.filter((result) => result.status === "pass").length,
        warn: results.filter((result) => result.status === "warn").length,
        fail: results.filter((result) => result.status === "fail").length,
    };
}

function packagesFrom(settings: Record<string, unknown>): unknown[] {
    return Array.isArray(settings.packages) ? settings.packages : [];
}

// Pi resolves a relative `packages[]` path against the settings file's directory.
function asEidnaraEntry(entry: unknown): PiPackageEntry | null {
    return eidnaraPiPackageEntry(entry, getPiAgentDir());
}

/**
 * The `@eidnara/pi` package directory that Pi loads by the user's settings, or `undefined` where nobody can tell: a
 * filter on the extensions of an entry can leave its extension off.
 */
function registeredPiPackage(): string | undefined {
    if (!hasPiAgentDir()) return undefined;
    const settings = readPiSettings(getPiUserExtensionsPath()).value;
    const ours = packagesFrom(settings).filter((entry) => asEidnaraEntry(entry)?.state === "loads");
    const filtered = ours.some((entry) => Object.hasOwn(Object(entry), "extensions"));
    return filtered ? undefined : asEidnaraEntry(ours[0])?.where;
}

/** Why Pi runs without the package that `entry` names, or `null` where it loads it or nobody can look. */
function deadPackageEntryReason(entry: PiPackageEntry): string | null {
    if (entry.state === "loads" || entry.state === "inaccessible") return null;
    const cause =
        entry.state === "gone"
            ? "which is not there, and Pi passes over it without a word"
            : "but this release is not published to the npm registry, so Pi does not load it";
    return `packages[] names ${entry.where}, ${cause}. Run \`eidnara doctor --harness pi --force\` to register the installed package`;
}

function describePackageEntry(entry: unknown): string {
    return typeof entry === "string" ? entry : JSON.stringify(entry);
}

async function runHealthChecks(options: {
    /** The checkout's root. */
    cwd: string;
    /** The directory that doctor runs in, at the root or below it. */
    startedIn: string;
    prompts: PromptIO;
    deps: DoctorDeps;
    quiet?: boolean;
    storage?: DaemonStorageCheck;
}): Promise<HealthReport> {
    const results: CheckResult[] = [];
    const repairPlan: RepairPlan = {
        hostSupported: true,
        addPackageEntry: false,
        writeUserConfig: false,
    };
    const self = options.deps.selfVersion();

    const pi = options.deps.detectPiBinary();
    if (!pi) {
        repairPlan.hostSupported = false;
        add(results, "fail", "Pi binary not found on PATH or at ~/.pi/bin/pi");
    } else {
        const output = options.deps.getPiVersion(pi.path);
        // `getPiVersion` returns the raw `pi --version` output; only a line
        // that is nothing but a version counts, so a warning that quotes some
        // other tool's version cannot pass as Pi's.
        const version = standaloneVersion(output);
        if (output === null) {
            repairPlan.hostSupported = false;
            add(results, "fail", `Pi CLI was found at ${pi.path} but could not be executed`);
        } else if (version === null) {
            repairPlan.hostSupported = false;
            add(
                results,
                "fail",
                `Pi CLI at ${pi.path} printed unrecognized version output: ${describeVersionOutput(output)}`,
            );
        } else if (compareVersionStrings(version, PI_MINIMUM_VERSION) < 0) {
            repairPlan.hostSupported = false;
            add(results, "pass", `Pi ${version} detected at ${pi.path}`);
            add(
                results,
                "fail",
                `Pi ${version} is older than required ${PI_MINIMUM_VERSION}, the floor of the \`@earendil-works/pi-coding-agent\` range ${PI_PACKAGE_NAME} declares; older hosts may not load the extension. Run \`pi update\` (or \`npm install -g @earendil-works/pi-coding-agent@latest\`).`,
            );
        } else {
            add(results, "pass", `Pi ${version} detected at ${pi.path}`);
            add(results, "pass", `Pi version meets minimum ${PI_MINIMUM_VERSION} requirement`);
            const connectionFile = configuredConnectionFile(options.cwd);
            if (connectionFile === undefined) {
                addPiRunner(results, pi.path, version, jobsIn(options.cwd), options.deps.runner);
            } else
                add(
                    results,
                    "info",
                    "Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them",
                );
        }
    }

    const release = standaloneVersion(self) !== null ? `v${self}` : "version unknown";
    add(results, "info", `Eidnara for Pi CLI ${release}${buildSuffix()}`);

    let packages: unknown[] = [];
    if (!hasPiAgentDir()) {
        add(
            results,
            "fail",
            "Pi user-level paths are unavailable: HOME is unset or not absolute and PI_CODING_AGENT_DIR is not set",
        );
    } else if (!existsSync(getPiUserExtensionsPath())) {
        add(results, "fail", `Pi settings not found at ${getPiUserExtensionsPath()}`);
        repairPlan.addPackageEntry = true;
    } else {
        const settingsPath = getPiUserExtensionsPath();
        const parsed = readPiSettings(settingsPath);
        if (parsed.parseError) {
            add(
                results,
                "fail",
                `Could not parse Pi settings ${settingsPath}: ${parsed.parseError}`,
            );
        } else {
            packages = packagesFrom(parsed.value);
            add(results, "pass", `Pi settings found at ${settingsPath}`);
            const entries = packages.flatMap((entry) => {
                const ours = asEidnaraEntry(entry);
                const filter = isRecord(entry) ? entry.extensions : undefined;
                const isEmpty = Array.isArray(filter) && filter.length === 0;
                return ours ? [{ ...ours, filtered: filter !== undefined, isEmpty }] : [];
            });
            const live = entries.filter((entry) => entry.state === "loads");
            // An entry whose filter leaves nothing loads nothing, so the advice goes by the next one.
            const loaded = live.find((entry) => !entry.isEmpty) ?? live[0];
            const dead = entries.flatMap((entry) => deadPackageEntryReason(entry) ?? []);
            const closed = entries.flatMap((entry) =>
                entry.state === "inaccessible" ? [entry] : [],
            );
            if (loaded) {
                add(results, "pass", `${PI_PACKAGE_NAME} is registered at ${loaded.where}`);
                const own = options.deps.installedPiPackage;
                const other = otherInstall(loaded.where, own);
                if (other && !loaded.filtered) {
                    const isOff = entries.some(
                        (entry) =>
                            entry.state === "loads" &&
                            entry.filtered &&
                            otherInstall(entry.where, own) === undefined,
                    );
                    const first = isOff
                        ? "This CLI's entry has a filter on its extensions and may load nothing: take the filter out first. "
                        : "";
                    const shown = escapeControls(loaded.where);
                    const plain = /^[\w@./-]+$/.test(shown);
                    const remove = `with \`pi remove ${plain ? shown : shellQuote(shown)}\``;
                    const out = shown === loaded.where ? remove : "of packages[]";
                    // `pi remove` matches the entry's path as text, so the line names that one and not the real path.
                    add(
                        results,
                        "warn",
                        `${PI_PACKAGE_NAME} at ${shown} is another install than this CLI's, which has it at ${other.own}. Pi loads the entry; where the two are of two builds, its sessions run without memory and folds. ${first}Take it out ${out} and run \`eidnara setup --harness pi\``,
                    );
                }
            } else if (dead.length === 0 && closed.length === 0) {
                add(results, "fail", `${PI_PACKAGE_NAME} is missing from packages[]`);
            }
            for (const reason of dead) add(results, "fail", reason);
            for (const entry of closed) {
                add(
                    results,
                    loaded ? "warn" : "fail",
                    `packages[] names ${entry.where}, which cannot be looked up (${entry.code}), so doctor cannot say whether Pi loads it. Make it readable, or take it out with \`pi remove ${entry.where}\``,
                );
            }
            // Without a loaded entry the writer refuses beside one that it cannot look up.
            repairPlan.addPackageEntry = loaded ? dead.length > 0 : closed.length === 0;
        }
    }

    // Both `.jsonc` and `.json` are loadable config files, and `.jsonc` wins
    // when both exist, so a default `.jsonc` must not be written next to a `.json`.
    // A link can come or go while the path is made, which then names the folded place, so a fault on either side of that
    // counts, as for the loaders.
    const before = homeFault();
    const userConfigBase = eidnaraUserConfigBasePath();
    if (userConfigBase === undefined) {
        // No absolute `HOME` or `XDG_CONFIG_HOME`: there is no user tier to check or create.
        add(
            results,
            "fail",
            "No user Eidnara config path: HOME and XDG_CONFIG_HOME are unset or not absolute",
        );
    }
    // Under a home that no reader reads there is no user's file to check or create, and the load's warning says why.
    const fault = before ?? homeFault();
    for (const [label, base, required] of [
        ...(userConfigBase === undefined || fault ? [] : [["user", userConfigBase, true] as const]),
        ["project", eidnaraProjectConfigBasePath(options.cwd), false] as const,
    ]) {
        const path = findTierFile(base);
        if (path === undefined) {
            if (required) {
                add(results, "warn", `No ${label} eidnara.jsonc found at ${base}.jsonc`);
                repairPlan.writeUserConfig = true;
            } else {
                add(results, "info", `No project Eidnara config found at ${base}.jsonc`);
            }
            continue;
        }
        // The daemon counts a file that it refuses as no missing one, so `--force` writes none beside it.
        const fileName = basename(path);
        let text: string | undefined;
        try {
            const { rawText, rejections } = readTierFile(path, label);
            if (rejections.length > 0) throw new Error(rejections.join("; "));
            checkNesting(rawText);
            text = rawText;
            const { plain } = parseJsoncObject(text);
            add(results, "pass", `${label} ${fileName} is valid JSONC: ${path}`);
            const withoutEffect = label === "user" ? keysWithoutEffectText(plain) : undefined;
            if (withoutEffect !== undefined) add(results, "warn", withoutEffect);
            if (label === "user" && plain.enabled === false)
                add(
                    results,
                    "info",
                    `Eidnara is disabled (enabled: false in ${shownFilePath(path)}): Pi loads none of its tools and commands, and nothing that you type is read for memory.`,
                );
        } catch (error) {
            const reason =
                text === undefined
                    ? `cannot be read: ${error instanceof Error ? error.message : String(error)}`
                    : `is invalid JSONC: ${new ConfigParseError(path, text, error).message}`;
            add(results, "fail", `${label} ${fileName} ${reason}`);
        }
        const off = describeSwitchesOff(path, label);
        if (off !== undefined) add(results, "info", off);
    }
    const unread = unreadProjectFileNotice(options.startedIn);
    if (unread !== undefined) add(results, "warn", unread);

    let loadedConfig: ReturnType<typeof loadPiConfigDetailed> | undefined;
    let refusal: unknown;
    try {
        loadedConfig = loadPiConfigDetailed({ cwd: options.cwd });
    } catch (error) {
        refusal = error;
    }
    if (loadedConfig === undefined) {
        // An unknown key: Pi's extension refuses the same configuration and starts nothing.
        add(
            results,
            "fail",
            `Pi Eidnara config does not load: ${refusal instanceof Error ? refusal.message : String(refusal)}`,
        );
        // The load that failed gave no warning.
        if (fault) add(results, "warn", fault.sentence);
    } else if (loadedConfig.warnings.length > 0) {
        for (const warning of loadedConfig.warnings.slice(0, 4)) add(results, "warn", warning);
        if (loadedConfig.warnings.length > 4) {
            add(
                results,
                "warn",
                `... and ${loadedConfig.warnings.length - 4} more config warning(s)`,
            );
        }
    } else {
        add(results, "pass", "Pi Eidnara config loads successfully");
    }

    // `options.cwd` is the root of the checkout, which every memory surface of Pi goes by.
    const allowsHome = loadedConfig?.config.allow_home_project;
    for (const line of doctorProjectLines(options.cwd, allowsHome)) add(results, "info", line);
    const noProject = noProjectWarning(options.cwd, loadedConfig);
    if (noProject !== undefined) add(results, "warn", noProject);

    const researcher = loadedConfig?.config.context_researcher;
    const levelless =
        researcher && researcher.disable !== true
            ? missingLevelNotice(
                  { model: researcher.model, thinkingLevel: researcher.thinking_level },
                  "your eidnara.jsonc",
              )
            : undefined;
    if (levelless !== undefined) add(results, "warn", levelless);

    // Pi loads the entries in their order, and the first Eidnara of a process is the only one that registers.
    const loading = packages.flatMap((entry) => {
        const eidnara = asEidnaraEntry(entry);
        return eidnara?.state === "loads" ? [eidnara.where] : [];
    });
    const inPi =
        loading.length === 0
            ? "doctor found no entry in Pi's user settings that loads Eidnara"
            : undefined;
    if (emptyChainCause(loadedConfig?.config.history_summarizer) === SUMMARIZER_DISABLED)
        add(results, "info", SUMMARIZER_DISABLED_NOTICE);
    add(results, "info", describePastedText(loadedConfig, inPi));
    const waiting = waitingExtractionWarning(loadedConfig, inPi);
    if (waiting !== undefined) add(results, "warn", waiting);
    const waitsWhileOff = waitsWhileOffNotice(loadedConfig, inPi);
    if (waitsWhileOff !== undefined) add(results, "info", waitsWhileOff);
    const keyless = keylessModelNotice(loadedConfig?.config ?? {});
    if (keyless !== undefined) add(results, "info", keyless);
    const uncallable = uncallableModelWarning(loadedConfig?.config ?? {}, "Pi");
    if (uncallable !== undefined) add(results, "warn", uncallable);
    if (loading.length > 1) {
        add(
            results,
            "fail",
            `Multiple Eidnara entries in Pi packages[]: ${loading.join(", ")}. Pi runs the first of them; take out each one you do not want with \`pi remove <path>\``,
        );
    } else {
        add(results, "pass", "No conflicting Eidnara entries in Pi packages[]");
    }

    const otherExtensions = packages
        .filter((entry) => asEidnaraEntry(entry) === null)
        .map(describePackageEntry);
    if (otherExtensions.length > 0) {
        add(results, "info", `Other Pi extensions registered: ${otherExtensions.join(", ")}`);
    } else {
        add(results, "info", "No other Pi extensions listed in settings.json");
    }

    const logPath = getEidnaraLogPath("pi");
    if (existsSync(logPath)) {
        // A path that exists but cannot be read (permissions, or a directory
        // named by EIDNARA_LOG_PATH) is a broken logging setup, not a doctor crash.
        try {
            // `lstat` sees a symlink as a link, which the runtime logger refuses, so it fails here too.
            const stat = lstatSync(logPath);
            if (!stat.isFile()) throw new Error("not a regular file");
            const sizeKb = (stat.size / 1024).toFixed(0);
            const lastLine = readLastNonEmptyLine(logPath);
            add(results, "info", `Log file: ${logPath} (${sizeKb} KB)`);
            add(
                results,
                "info",
                `Last plugin log line: ${lastLine ? printableLine(sanitizeDiagnosticText(lastLine), LOG_LINE_MAX_LENGTH) : "<empty log>"}`,
            );
        } catch (error) {
            add(
                results,
                "fail",
                `Log file ${logPath} exists but could not be read: ${error instanceof Error ? error.message : String(error)}`,
            );
        }
    } else {
        add(results, "info", `No plugin log file yet at ${logPath}`);
    }

    const diagnosticsForDumps = await collectDiagnostics(options.cwd);
    for (const line of describeHistorySummarizerDumps(
        diagnosticsForDumps.history_summarizerDumps,
    )) {
        add(results, line.status, line.message);
    }

    if (options.storage !== undefined)
        add(results, options.storage.status, options.storage.message);
    const noSummaries = summarizerDoctorText(
        options.storage?.summarizerFailures,
        "Pi",
        configuredChain(loadedConfig),
    );
    if (noSummaries !== undefined) add(results, "warn", noSummaries);
    const openFiles = options.storage?.openFiles;
    if (openFiles !== undefined) add(results, "warn", openFilesText(openFiles));
    const tried = triedMessagesText(options.storage?.captureQueue);
    if (tried !== undefined) add(results, "warn", tried.doctor);
    const store = storeFromBeforeText(loadedConfig);
    if (store !== undefined && options.storage?.status !== "fail") add(results, "info", store);

    if (!options.quiet) {
        for (const result of results) printResult(options.prompts, result);
    }

    return { results, repairPlan, ...summarize(results) };
}

/** The model chain that `loaded` configures. A configuration that does not load or is refused has a chain that nobody knows. */
function configuredChain(
    loaded: ReturnType<typeof loadPiConfigDetailed> | undefined,
): string[] | undefined {
    return loaded === undefined || loaded.admission.status === "unresolved"
        ? undefined
        : normalizeSummarizerChain(loaded.config.history_summarizer);
}

/** `configuredChain` of the configuration that Pi reads in `cwd`. */
function loadedChain(cwd: string): string[] | undefined {
    try {
        return configuredChain(loadPiConfigDetailed({ cwd }));
    } catch {
        return undefined;
    }
}

interface RepairOutcome {
    fixed: number;
    failed: number;
}

function repair(plan: RepairPlan, prompts: PromptIO): RepairOutcome {
    const outcome: RepairOutcome = { fixed: 0, failed: 0 };
    if (plan.addPackageEntry && !plan.hostSupported) {
        // Registering the extension on an unverified host would make Pi load a
        // package it may not support; setup asks before doing the same.
        outcome.failed += 1;
        console.error(
            `FAIL Leaving Pi packages[] untouched: Pi is missing, reports no usable version, or is older than ${PI_MINIMUM_VERSION}, so ${PI_PACKAGE_NAME} may not load. Install or upgrade Pi first.`,
        );
    } else if (plan.addPackageEntry) {
        const settingsPath = getPiUserExtensionsPath();
        const result = ensurePiPackageEntry(
            settingsPath,
            undefined,
            changedMeanwhile(settingsPath, "the doctor", "eidnara doctor --harness pi --force"),
        );
        if (result.ok) {
            prompts.log.success(result.message);
            outcome.fixed += result.action === "already_present" ? 0 : 1;
        } else {
            outcome.failed += 1;
            console.error(`FAIL ${result.message}`);
        }
    }

    if (plan.writeUserConfig) {
        const userConfigBase = eidnaraUserConfigBasePath();
        const standing = userConfigBase === undefined ? undefined : findTierFile(userConfigBase);
        // The directory from which the home goes up can have gone since the checks, and nobody would read the file then.
        if (userConfigBase !== undefined && standing === undefined && !homeFault()) {
            const path = `${userConfigBase}.jsonc`;
            try {
                writeEmptyUserConfig(path);
                prompts.log.success(`Wrote default Eidnara config to ${path}`);
                outcome.fixed += 1;
            } catch (error) {
                outcome.failed += 1;
                console.error(
                    `FAIL Could not write ${path}: ${error instanceof Error ? error.message : String(error)}`,
                );
            }
        }
    }

    return outcome;
}

function ghAvailableAndAuthed(deps: DoctorDeps): boolean {
    try {
        deps.execFileSync("gh", ["--version"], {
            stdio: ["ignore", "pipe", "ignore"],
        });
        deps.execFileSync("gh", ["auth", "status", "--hostname", "github.com"], {
            stdio: ["ignore", "pipe", "ignore"],
        });
        return true;
    } catch {
        return false;
    }
}

async function runIssueFlow(options: {
    cwd: string;
    prompts: PromptIO;
    deps: DoctorDeps;
    /** The storage check of the daemon for a project, and what it tells of the summarizer. */
    storage: (projectRoot: string) => Promise<DaemonStorageCheck | undefined>;
    /** Where Pi reads the configuration of the project of `cwd`. */
    projectRoot: string;
}): Promise<number> {
    options.prompts.intro("Eidnara for Pi Issue Report");
    const title = titleOf(
        await options.prompts.text("Issue title", {
            placeholder: "Short summary of the Pi problem",
            validate: (value) => (titleOf(value) ? undefined : "Title is required"),
        }),
    );
    const description = await options.prompts.text("Issue description", {
        placeholder: "Describe what happened, what you expected, and repro steps",
        validate: (value) => (value.trim() ? undefined : "Description is required"),
    });

    const spinner = options.prompts.spinner();
    spinner.start("Collecting sanitized Pi diagnostics");
    try {
        const report = await options.deps.collectDiagnostics(options.projectRoot);
        spinner.stop("Diagnostics collected");

        // A lone discovered session still filters: the append-only log can hold older sessions' records.
        let sessionFilter: string | null = report.recentSessions[0]?.sessionId ?? null;
        if (report.recentSessions.length === 0) {
            // Without a discovered session, cross-session records are excluded unless the user opts in.
            const includeAll = await options.prompts.confirm(
                report.sessionDiscovery === "unavailable"
                    ? "The Pi sessions directory could not be read, so log records cannot be attributed to this session. Include records from every session in the report?"
                    : "No Pi sessions were found, so log records cannot be attributed to this session. Include records from every session in the report?",
                false,
            );
            if (!includeAll) sessionFilter = EXCLUDE_SESSION_RECORDS;
        }
        if (report.sessionDiscovery === "partial") {
            options.prompts.log.warn(
                "Some Pi session directories could not be read, so the session list may be incomplete.",
            );
        }
        // An incomplete list still gets the picker for a lone session so "All sessions" stays reachable.
        const showPicker =
            report.recentSessions.length > 1 ||
            (report.recentSessions.length === 1 && report.sessionDiscovery === "partial");
        if (showPicker) {
            const choice = await options.prompts.selectOne(
                "Which Pi session is this issue about? (filters log lines from other sessions)",
                [
                    // Session ids and directories come from the filesystem and JSONL headers, so the
                    // label is flattened and bounded before it reaches the terminal.
                    ...report.recentSessions.map((session, index) => ({
                        label: `${printableLine(`${session.directory} — ${session.sessionId}`, SESSION_LABEL_MAX_LENGTH)}${index === 0 ? " (most recent)" : ""}`,
                        value: session.sessionId,
                    })),
                    {
                        label: "All sessions (no filtering)",
                        value: "__all__",
                    },
                ],
            );
            sessionFilter = choice === "__all__" ? null : choice;
        }

        // Every section tells of one project: that of the selected session, or else the current one. A session whose
        // JSONL header carried no absolute `cwd` is labelled with its raw slug, which names no directory.
        const selected = report.recentSessions.find(
            (session) => session.sessionId === sessionFilter,
        );
        const projectRoot =
            selected !== undefined && isAbsolute(selected.directory)
                ? resolveProjectRootDirectory(selected.directory)
                : options.projectRoot;
        let reportForBundle = report;
        if (projectRoot !== options.projectRoot) {
            spinner.start(
                `Collecting diagnostics for ${printableLine(projectRoot, SESSION_LABEL_MAX_LENGTH)}`,
            );
            reportForBundle = await options.deps.collectDiagnostics(projectRoot);
            spinner.stop("Diagnostics collected for the selected session");
        }

        spinner.start("Bundling Pi issue report");
        // This can take seconds.
        const storage = await options.storage(projectRoot);
        const chain = loadedChain(projectRoot);
        const bundled = await bundleIssueReport(reportForBundle, description, title, {
            directory: options.deps.reportDirectory(),
            now: options.deps.now(),
            sessionFilter,
            startedIn: options.cwd,
            daemon: {
                storage,
                chain,
                lastFailedRun: lastFailedRun(storage?.summarizerFailures, "Pi", chain),
            },
        });
        spinner.stop(`Report written to ${bundled.path}`);

        const canPost = ghAvailableAndAuthed(options.deps);
        const agreed = canPost ? await confirmPublicIssue(options.prompts, bundled) : undefined;
        if (agreed !== undefined) {
            const result = options.deps.spawnSync("gh", publicIssueArguments(agreed.title), {
                input: agreed.body,
                encoding: "utf-8",
                stdio: ["pipe", "pipe", "pipe"],
            });
            if (result.status === 0) {
                options.prompts.log.success(String(result.stdout).trim());
                options.prompts.outro("Issue submitted — thanks for the report!");
                return 0;
            }
            options.prompts.log.warn(String(result.stderr).trim() || "gh issue create failed");
        } else if (!canPost) {
            options.prompts.log.warn(
                "gh CLI is unavailable or not authenticated; printing report for manual issue creation",
            );
        }

        // What the user took out of the file, also ahead of a no, is not in this copy. It cannot move the cursor or forge lines.
        const byHand = agreed ?? readReport(bundled.path);
        if (byHand !== undefined)
            console.log(printableBlock(byHand.body.toString("utf8").replace(/\n$/, "")));
        options.prompts.log.info(
            `Open https://github.com/ahrav/eidnara/issues/new and attach ${bundled.path}`,
        );
        options.prompts.outro("Issue report ready");
        return 0;
    } catch (error) {
        if (isPromptCancelledError(error)) throw error;
        spinner.stop("Diagnostic collection failed");
        console.error(error instanceof Error ? error.message : String(error));
        options.prompts.outro("Issue report failed");
        return 1;
    }
}

/** A configuration that does not load names no file here; the health checks fail with the reason. */
function configuredConnectionFile(cwd: string): string | undefined {
    try {
        return loadPiConfig({ cwd }).config.host?.connection_file;
    } catch {
        return undefined;
    }
}

export async function runDoctor(options: RunDoctorOptions = {}): Promise<number> {
    const deps = depsFrom(options);
    const prompts = options.prompts ?? deps.prompts;
    const cwd = options.cwd ?? process.cwd();

    // Pi's extension reads a project's configuration from the root of its checkout, wherever Pi was started.
    const projectRoot = resolveProjectRootDirectory(cwd);
    const observe = options.daemonStorage ?? observeDaemonStorage();
    // A repair can register the package beside this command, so the second pass asks for the plugin anew. The daemon is
    // looked at once.
    const storage = (root: string) =>
        harnessStorageCheck(observe, configuredConnectionFile(root), registeredPiPackage);

    if (options.issue) {
        return runIssueFlow({ cwd, prompts, deps, storage, projectRoot });
    }

    prompts.intro("Eidnara for Pi Doctor");
    const first = await runHealthChecks({
        cwd: projectRoot,
        startedIn: cwd,
        prompts,
        deps,
        storage: await storage(projectRoot),
    });
    console.log("");
    prompts.log.message(`Summary: PASS ${first.pass} / WARN ${first.warn} / FAIL ${first.fail}`);

    if (options.force) {
        const repaired = repair(first.repairPlan, prompts);
        console.log("");
        prompts.log.message(
            repaired.failed > 0
                ? `Repair attempted; ${repaired.fixed} item(s) changed, ${repaired.failed} item(s) failed. Re-running health checks.`
                : `Repair attempted; ${repaired.fixed} item(s) changed. Re-running health checks.`,
        );
        const second = await runHealthChecks({
            cwd: projectRoot,
            startedIn: cwd,
            prompts,
            deps,
            storage: await storage(projectRoot),
        });
        console.log("");
        prompts.log.message(
            `Summary: PASS ${second.pass} / WARN ${second.warn} / FAIL ${second.fail}`,
        );
        if (repaired.failed > 0) {
            prompts.outro("Doctor could not complete the requested repair");
            return 1;
        }
        prompts.outro(
            second.fail > 0
                ? "Doctor found failures after repair"
                : endWithoutFailure(second.warn, "Doctor repair complete"),
        );
        return second.fail > 0 ? 1 : 0;
    }

    prompts.outro(
        first.fail > 0 ? "Doctor found failures" : endWithoutFailure(first.warn, "Doctor complete"),
    );
    return first.fail > 0 ? 1 : 0;
}
