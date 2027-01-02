import { execSync, spawnSync } from "node:child_process";
import { existsSync, lstatSync } from "node:fs";
import { createRequire } from "node:module";
import { basename, dirname, resolve } from "node:path";
import {
    type loadPluginConfigDetailed,
    loadSessionConfigDetailed,
    sessionConfigRoot,
    sessionOwnFile,
} from "@eidnara/opencode/config";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
    fileUnderOwnHome,
    homeFault,
} from "@eidnara/opencode/config/config-paths";
import {
    checkNesting,
    describeFoldAuthority,
    type FoldAuthority,
    findTierFile,
    foldAuthorityOf,
    normalizeSummarizerChain,
    readTierFile,
    screenUserTier,
} from "@eidnara/opencode/config/fold-authority";
import { keysWithoutEffectText } from "@eidnara/opencode/config/keys-without-effect";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { substituteConfigVariables } from "@eidnara/opencode/config/variable";
import { triedMessagesText } from "@eidnara/opencode/shared/capture-queue";
import {
    type ConflictResult,
    detectConflicts,
    openCodeConfigLayerPaths,
    projectConfigDisabled,
} from "@eidnara/opencode/shared/conflict-detector";
import { fixConflicts } from "@eidnara/opencode/shared/conflict-fixer";
import {
    DAEMON_RESTART_STEP,
    RESTART_OTHER_INSTANCES_STEP,
} from "@eidnara/opencode/shared/fold-authority-status";
import { doctorProjectLines, noProjectWarning } from "@eidnara/opencode/shared/memory-project";
import { openFilesText } from "@eidnara/opencode/shared/open-files";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { lastFailedRun, summarizerDoctorText } from "@eidnara/opencode/shared/summarizer-failure";
import { parse } from "comment-json";
import {
    hasToken,
    isDevPathPluginEntry,
    isLocalPathPluginEntry,
    otherPluginInstall,
    type PluginKind,
    pluginSpec,
    shownRoot,
    sidebarOf,
} from "../adapters/opencode";
import {
    collectDiagnostics,
    readProjectOpenCodeConfigs,
    registeredPluginRoot,
    resolveUserLevelPaths,
} from "../lib/diagnostics-opencode";
import { endWithoutFailure } from "../lib/doctor-end";
import { DISABLED_KEEPS_OUT } from "../lib/eidnara-modes";
import { confirmPublicIssue, publicIssueArguments, readReport, titleOf } from "../lib/issue-body";
import { parseJsoncObject } from "../lib/jsonc-config";
import { EXCLUDE_SESSION_RECORDS } from "../lib/log-records";
import { bundleIssueReport } from "../lib/logs-opencode";
import { detectOpenCodeInstallations } from "../lib/opencode-detect";
import {
    describeOpenCodeInstallations,
    type OpenCodeInstallationReport,
} from "../lib/opencode-helpers";
import { openCodePluginLists, takenEntries } from "../lib/opencode-plugin-lists";
import { describePastedText, describeSwitchesOff } from "../lib/pasted-text";
import { getEidnaraLogPath, userConfigFiles, userConfigPaths } from "../lib/paths";
import {
    confirm,
    intro,
    isPromptCancelledError,
    log,
    outro,
    selectOne,
    spinner,
    text,
} from "../lib/prompts";
import { copiedRelease, storeFromBeforeText } from "../lib/runner-copy";
import { escapeControls, printableLine } from "../lib/terminal-text";
import { compareVersionStrings } from "../lib/version";
import {
    keylessModelNotice,
    uncallableModelWarning,
    waitingExtractionWarning,
    waitsWhileOffNotice,
} from "../lib/waiting-extraction";
import {
    buildSuffix,
    type DaemonStorageObservation,
    harnessStorageCheck,
    observeDaemonStorage,
} from "./daemon";
import {
    goesOnWithCopy,
    OPENCODE_MINIMUM_VERSION,
    QUALIFIED_OPENCODE_VERSION,
    unpinnedOpenCodeMessage,
} from "./setup-opencode";

const PLUGIN_NAME = "@eidnara/opencode";

function nativeEnablementOnly(result: ConflictResult): ConflictResult {
    return {
        ...result,
        conflicts: {
            compactionAuto: false,
            compactionPrune: false,
            noFoldAuthority: result.conflicts.noFoldAuthority,
            dcpPlugin: false,
            omoPreemptiveCompaction: false,
            omoContextWindowMonitor: false,
            omoAnthropicRecovery: false,
        },
        compactionPatch: result.compactionPatch.auto === true ? { auto: true } : {},
    };
}

/** A load failure is an unresolved authority, which leaves every host setting as found. */
function resolveFoldAuthorityForDoctor(cwd: string): {
    enabled: boolean;
    authority: FoldAuthority;
    /** What the load gave, for the line on pasted blocks; `undefined` where it threw. */
    loaded: ReturnType<typeof loadPluginConfigDetailed> | undefined;
} {
    try {
        const loaded = loadSessionConfigDetailed(cwd);
        return {
            enabled: loaded.config.enabled !== false,
            authority: foldAuthorityOf(loaded),
            loaded,
        };
    } catch (error) {
        return {
            enabled: true,
            authority: {
                kind: "unresolved",
                reason: error instanceof Error ? error.message : String(error),
            },
            loaded: undefined,
        };
    }
}

/** Whether OpenCode's own auto-compaction is off by its files and variables. `false` too where nobody can look. */
function nativeAutoCompactionOff(cwd: string): boolean {
    try {
        return !detectConflicts(cwd, { compactionEnabled: false }).nativeCompaction.auto;
    } catch {
        return false;
    }
}

function configuredConnectionFile(cwd: string): string | undefined {
    try {
        return loadSessionConfigDetailed(cwd).config.host?.connection_file;
    } catch {
        return undefined;
    }
}

function getSelfVersion(): string {
    const req = createRequire(import.meta.url);
    for (const relPath of ["../../package.json", "../package.json"]) {
        try {
            const pkg = req(relPath) as { version?: unknown };
            if (typeof pkg.version === "string" && pkg.version.length > 0) return pkg.version;
        } catch {
            // try next
        }
    }
    return "0.0.0";
}

function isGhInstalled(): boolean {
    try {
        execSync("gh --version", { env: process.env, stdio: "pipe" });
        return true;
    } catch {
        return false;
    }
}

function openBrowser(url: string): void {
    const options = { env: process.env, stdio: "ignore" } as const;
    try {
        if (process.platform === "darwin") {
            const child = spawnSync("open", [url], options);
            if (child.status === 0) return;
        } else if (process.platform === "linux") {
            const child = spawnSync("xdg-open", [url], options);
            if (child.status === 0) return;
        } else if (process.platform === "win32") {
            const child = spawnSync("cmd", ["/c", "start", "", url], options);
            if (child.status === 0) return;
        }
    } catch {
        // Best-effort only.
    }
}

/** The model chain that `loaded` configures. A configuration that does not load or is refused has a chain that nobody knows, which is not one without models. */
function configuredChain(
    loaded: ReturnType<typeof loadPluginConfigDetailed> | undefined,
): string[] | undefined {
    return loaded === undefined || loaded.admission.status === "unresolved"
        ? undefined
        : normalizeSummarizerChain(loaded.config.history_summarizer);
}

/** Why the last try to summarize a session of OpenCode failed, by the daemon's report. */
function summarizerFailureText(
    storage: Awaited<ReturnType<DaemonStorageObservation>>,
    loaded: ReturnType<typeof loadPluginConfigDetailed> | undefined,
): string | undefined {
    return summarizerDoctorText(storage?.summarizerFailures, "OpenCode", configuredChain(loaded));
}

async function runIssueFlow(cwd: string, observe: DaemonStorageObservation): Promise<number> {
    intro("Eidnara Issue Report");

    const title = titleOf(
        await text("Issue title", {
            placeholder: "Short summary of the problem",
            validate: (value) => (titleOf(value) ? undefined : "Title is required"),
        }),
    );
    const description = await text("Issue description", {
        placeholder: "Describe what happened, what you expected, and repro steps",
        validate: (value) => (value.trim() ? undefined : "Description is required"),
    });

    const s = spinner();
    s.start("Collecting diagnostics");

    try {
        let report = await collectDiagnostics(cwd);
        s.stop("Diagnostics collected");

        // A lone discovered session still filters: the append-only log can hold older sessions' records.
        let sessionFilter: string | null = report.recentSessions[0]?.sessionId ?? null;
        if (report.recentSessions.length === 0) {
            // Without a discovered session, cross-session records are excluded unless the user opts in.
            const includeAll = await confirm(
                report.sessionDiscovery === "unavailable"
                    ? "The OpenCode session database could not be read, so log records cannot be attributed to this session. Include records from every session in the report?"
                    : "No OpenCode sessions were found, so log records cannot be attributed to this session. Include records from every session in the report?",
                false,
            );
            if (!includeAll) sessionFilter = EXCLUDE_SESSION_RECORDS;
        }
        if (report.recentSessions.length > 1) {
            const choice = await selectOne(
                "Which session is this issue about? (filters log lines from other sessions)",
                [
                    ...report.recentSessions.map((session, index) => {
                        const displayTitle = printableLine(session.title, 50) || "(no title)";
                        return {
                            label: `${displayTitle} — ${session.sessionId}${index === 0 ? " (most recent)" : ""}`,
                            value: session.sessionId,
                        };
                    }),
                    {
                        label: "All sessions (no filtering)",
                        value: "__all__",
                    },
                ],
            );
            sessionFilter = choice === "__all__" ? null : choice;
        }

        // Every section tells of one directory: that of the selected session, where OpenCode gives it to the plugin, or
        // else the current one.
        const directory =
            report.recentSessions.find((session) => session.sessionId === sessionFilter)
                ?.directory ?? cwd;
        if (directory !== cwd) {
            s.start(`Collecting diagnostics for ${directory}`);
            report = await collectDiagnostics(directory);
            s.stop("Diagnostics collected for the selected session");
        }

        s.start("Bundling issue report");
        // This can take seconds.
        const storage = await harnessStorageCheck(
            observe,
            configuredConnectionFile(directory),
            () => registeredPluginRoot(directory),
        );
        const chain = configuredChain(resolveFoldAuthorityForDoctor(directory).loaded);
        const bundled = await bundleIssueReport(report, description, title, {
            sessionFilter,
            startedIn: cwd,
            daemon: {
                storage,
                chain,
                lastFailedRun: lastFailedRun(storage?.summarizerFailures, "OpenCode", chain),
            },
        });
        s.stop(`Report written to ${bundled.path}`);

        const agreed = await confirmPublicIssue({ confirm, log }, bundled);
        if (agreed !== undefined && isGhInstalled()) {
            const result = spawnSync("gh", publicIssueArguments(agreed.title), {
                input: agreed.body,
                encoding: "utf-8",
                env: process.env,
                stdio: ["pipe", "pipe", "pipe"],
            });

            if (result.status === 0) {
                log.success(result.stdout.trim());
                outro("Issue submitted — thanks for the report!");
                return 0;
            }

            log.warn(result.stderr.trim() || "gh issue create failed");
        } else if (agreed !== undefined) {
            log.warn("gh CLI not found — falling back to browser");
        }

        // Behind a no the file can have been changed as well.
        const { title: byHand } = agreed ?? readReport(bundled.path) ?? {};
        const url = `https://github.com/ahrav/eidnara/issues/new?${byHand === undefined ? "" : `title=${encodeURIComponent(byHand)}&`}template=bug_report.yml`;
        log.info(
            `Open this URL and paste the contents of ${bundled.path} into the Diagnostics field:`,
        );
        log.info(url);
        // A declined submission leaves the report on disk without launching anything.
        if (agreed !== undefined) {
            openBrowser(url);
        }
        outro("Issue report ready");
        return 0;
    } catch (error) {
        if (isPromptCancelledError(error)) throw error;
        s.stop("Diagnostic collection failed");
        log.error(error instanceof Error ? error.message : String(error));
        outro("Issue report failed");
        return 1;
    }
}

function logOpenCodeInstallationTable(installations: OpenCodeInstallationReport[]): void {
    log.info("OpenCode installations:");
    log.info("  marker   | path | version | source");
    for (const installation of installations) {
        log.info(
            `  ${installation.active ? "[active]" : "        "} | ${installation.path} | ${installation.version} | ${installation.source}`,
        );
    }
}

function isUnverifiableLocalPluginEntry(entry: unknown, baseDir: string, kind: PluginKind) {
    return (
        isLocalPathPluginEntry(entry) &&
        pluginSpec(entry)?.includes("context") === true &&
        !isDevPathPluginEntry(entry, baseDir, kind)
    );
}

export async function runDoctor(
    options: {
        force?: boolean;
        issue?: boolean;
        cwd?: string;
        daemonStorage?: DaemonStorageObservation;
    } = {},
): Promise<number> {
    const cwd = options.cwd ?? process.cwd();
    if (options.issue) {
        return runIssueFlow(cwd, options.daemonStorage ?? observeDaemonStorage());
    }

    // Eidnara's own files are the plugin's, which it reads at the checkout's root; OpenCode's stand under `cwd`.
    const root = sessionConfigRoot(cwd);
    intro("Eidnara Doctor");
    const storage = await harnessStorageCheck(
        options.daemonStorage ?? observeDaemonStorage(),
        configuredConnectionFile(cwd),
        () => registeredPluginRoot(cwd),
    );

    let fixed = 0;
    let passCount = 0;
    let warnCount = 0;
    let failCount = 0;
    // Failures that a `--force` repair verifiably cleared; the exit code excludes them.
    let repairedCount = 0;
    // The words are doctor's for Pi: a screen reader says no sign, and a search finds a word.
    const pass = (msg: string) => {
        log.success(`PASS ${msg}`);
        passCount++;
    };
    const warn = (msg: string) => {
        log.warn(`WARN ${msg}`);
        warnCount++;
    };
    const fail = (msg: string) => {
        log.error(`FAIL ${msg}`);
        failCount++;
    };

    // The doctor only reports plugin entries; `setup` owns every write to these files.
    // `undefined` says that the file holds no entry, which `reportPluginEntries` tells of all files at once.
    const reportPluginEntry = (
        configPath: string,
        configName: string,
        what: string,
        registeredInAnotherLayer = false,
    ): boolean | undefined => {
        let config: Record<string, unknown>;
        try {
            config = parse(readRegularFileSync(configPath)) as Record<string, unknown>;
        } catch (error) {
            fail(
                `Could not parse ${configName} to verify the ${what} entry: ${error instanceof Error ? error.message : String(error)}`,
            );
            // The file can hold the value that counts, so `--force` turns nothing off on the word of the others. The sidebar's
            // files are looked into behind the repair.
            openCodeSupported = false;
            unsupportedReason = `${configName} could not be parsed`;
            return false;
        }
        const kind: PluginKind = what === "Plugin" ? "server" : "tui";
        const list = lists.find((it) => it.kind === kind && it.source === resolve(configPath));
        if (list === undefined) return undefined;
        if (list.fault === "text")
            fail(
                `Could not parse ${configName} to verify the ${what} entry, or read a file that it names by {file:...}`,
            );
        if (list.fault !== undefined) return false;
        const { plugin } = kind === "tui" ? sidebarOf(config) : config;
        const rawPlugins: unknown[] = Array.isArray(plugin) ? plugin : [];
        const baseDir = dirname(configPath);
        if (rawPlugins.some((entry) => isUnverifiableLocalPluginEntry(entry, baseDir, kind))) {
            warn(
                `An unverifiable local ${what} path in ${configName} was ignored because its package name is not Eidnara`,
            );
        }
        const local = list.entries.filter((entry) => entry.root !== undefined);
        const byName = list.entries.find((entry) => entry.root === undefined);
        if (byName !== undefined) {
            fail(
                local.length === 0
                    ? `${what} is registered in ${configName} by the package name ${byName.spec}, which OpenCode installs from the npm registry; ${PLUGIN_NAME} is not published there, so OpenCode does not load it`
                    : `${configName} lists ${what} by the package name ${byName.spec} beside ${local[0].spec}; OpenCode tries to install the package name from the npm registry, where ${PLUGIN_NAME} is not published`,
            );
            log.info(`  Run 'setup' to register the installed ${PLUGIN_NAME} package`);
            // Setup replaces the entry in the files that it writes, and in no other.
            const isOfSetup = [paths.opencodeConfig, paths.tuiConfig].includes(configPath);
            if (!isOfSetup || hasToken(byName.spec))
                log.info(`  Take the package name out of ${configName} by hand`);
            return local.length > 0 || registeredInAnotherLayer;
        }
        if (local.length === 0) return undefined;
        // An entry counts as registered also where nothing is built, and where it is of another install than this CLI.
        const others = local.map((entry) =>
            entry.state === "unbuilt" ? undefined : otherPluginInstall(entry),
        );
        const plain = local.filter((_, at) => others[at] === undefined);
        const mine = plain.find(({ state }) => state === "loads") ?? plain[0];
        if (mine !== undefined)
            pass(`${what} registered in ${configName} (${escapeControls(mine.spec)})`);
        const effect =
            what === "Plugin"
                ? "its sessions run without memory and folds"
                : "its sidebar is of the other build";
        for (const other of others.flatMap((other) => other || []))
            warn(
                `${what} registered in ${configName} names ${other.registered}, and this CLI is of the install that has ${PLUGIN_NAME} at ${other.own}. OpenCode loads the entry; where the two are of two builds, ${effect}. Take the entry out of ${configName} and run \`eidnara setup --harness opencode\``,
            );
        return true;
    };
    const reportPluginEntries = (
        files: typeof opencodeFiles,
        what: string,
        registeredInAnotherLayer = false,
    ): boolean => {
        // Files of two directories can have one name, so each is named by its path.
        const nameOf = files.length === 1 ? basename : shownFilePath;
        const found = files.flatMap(({ path, present }) =>
            present ? [reportPluginEntry(path, nameOf(path), what, registeredInAnotherLayer)] : [],
        );
        // What is wrong with an entry or a file has been told already.
        if (found.some((entry) => entry !== undefined)) return found.includes(true);
        const names = files.map((file) => nameOf(file.path)).join(" or ");
        if (registeredInAnotherLayer) {
            pass(`${what} registered in another loaded OpenCode config layer (not in ${names})`);
            return true;
        }
        fail(`${what} ${PLUGIN_NAME} is not registered in ${names}`);
        log.info(`  Run 'setup' to register the ${what}`);
        return false;
    };

    // OpenCode Desktop, an unreadable version, a release below the plugin minimum, and a
    // release other than the one the daemon's harness closure pins leave doctor without a
    // verified replacement for the native managers a repair would turn off.
    // `unsupportedReason` names which case applies.
    let openCodeSupported = true;
    let unsupportedReason = "";
    const installationReports = describeOpenCodeInstallations(detectOpenCodeInstallations());
    const activeInstallation = installationReports[0];
    if (!activeInstallation) {
        fail("OpenCode is not installed or not in PATH");
        log.info("Doctor checked ~/.opencode/bin/opencode and each entry in $PATH.");
        log.info(
            "If `which opencode` succeeds outside doctor, your wrapper or shim may not be readable by Node — please share that wrapper in the issue.",
        );
        outro("Doctor failed — install OpenCode first");
        return 1;
    }
    if (installationReports.length > 1) {
        logOpenCodeInstallationTable(installationReports);
    }
    if (activeInstallation.kind === "desktop") {
        // Desktop exposes no version probe, so its compatibility stays unverified.
        openCodeSupported = false;
        unsupportedReason = `OpenCode Desktop reports no version, so its compatibility with ${PLUGIN_NAME} cannot be verified (install the OpenCode CLI to check it)`;
        pass(
            installationReports.length > 1
                ? "OpenCode Desktop selected for plugin checks (CLI not installed)"
                : "OpenCode Desktop detected (CLI not installed)",
        );
    } else if (activeInstallation.version === "unknown") {
        openCodeSupported = false;
        unsupportedReason = "the OpenCode CLI version could not be read";
        fail(`OpenCode CLI was found at ${activeInstallation.path} but could not be executed`);
    } else {
        pass(
            installationReports.length > 1
                ? `OpenCode ${activeInstallation.version} installed (active install marked above)`
                : `OpenCode ${activeInstallation.version} installed`,
        );
        if (compareVersionStrings(activeInstallation.version, OPENCODE_MINIMUM_VERSION) < 0) {
            openCodeSupported = false;
            unsupportedReason = `this OpenCode is older than ${OPENCODE_MINIMUM_VERSION}`;
            fail(
                `OpenCode ${activeInstallation.version} is older than the required ${OPENCODE_MINIMUM_VERSION}; the plugin may fail to load. Upgrade OpenCode.`,
            );
        } else {
            pass(`OpenCode version meets minimum ${OPENCODE_MINIMUM_VERSION} requirement`);
            const isPinned = activeInstallation.version === QUALIFIED_OPENCODE_VERSION;
            const copied = isPinned
                ? undefined
                : copiedRelease("opencode", configuredConnectionFile(root));
            if (copied !== undefined) {
                pass(goesOnWithCopy(activeInstallation.version, copied));
            } else if (!isPinned) {
                openCodeSupported = false;
                unsupportedReason = `the daemon's harness closure pins OpenCode ${QUALIFIED_OPENCODE_VERSION}`;
                fail(unpinnedOpenCodeMessage(activeInstallation.version));
            } else {
                pass(
                    `OpenCode reports version ${QUALIFIED_OPENCODE_VERSION}, the release the daemon's harness closure pins`,
                );
            }
        }
    }

    log.info(`Eidnara CLI v${getSelfVersion()}${buildSuffix()}`);

    // A UID without a passwd entry and no `HOME` has no user-level paths; the
    // project-level checks below still run against `cwd`.
    const userLevel = resolveUserLevelPaths();
    const paths = userLevel.configPaths;
    const userPathsAvailable = userLevel.error === undefined;
    const users = userConfigPaths(paths);
    const opencodeFiles = userConfigFiles("opencode", users);
    const tuiFiles = userConfigFiles("tui", users);
    const lists = openCodePluginLists(cwd);
    const pathsOf = (files: typeof tuiFiles) => files.map((file) => file.path).join(" or ");

    if (!userPathsAvailable) {
        fail(
            `User-level configuration paths are unavailable (${userLevel.error}); checking project-level configuration only`,
        );
    } else if (!opencodeFiles.some((file) => file.present)) {
        fail(`No opencode.json found at ${pathsOf(opencodeFiles)}`);
    } else {
        for (const file of opencodeFiles) if (file.present) pass(`OpenCode config: ${file.path}`);
    }

    // Both loader tiers are checked; a project-only config is a supported layout. A link can come or go while the path is
    // made, which then names the folded place, so a fault on either side of that counts, as for the loaders.
    const before = homeFault();
    const userTierBase = eidnaraUserConfigBasePath() ?? null;
    if (userTierBase === null && userPathsAvailable) {
        fail(
            "User-level Eidnara config path is unavailable (HOME and XDG_CONFIG_HOME are unset or not absolute)",
        );
    }
    // Under a home that no reader reads there is no user's file, and the loader's warning says why.
    const fault = before ?? homeFault();
    const eidnaraConfigTiers = (
        [
            ...(userTierBase !== null && !fault
                ? [{ label: "user", base: userTierBase, isProjectConfig: false } as const]
                : []),
            { label: "project", base: eidnaraProjectConfigBasePath(root), isProjectConfig: true },
        ] as const
    ).flatMap((tier) => {
        const path = findTierFile(tier.base);
        return path === undefined
            ? []
            : [{ label: tier.label, path, isProjectConfig: tier.isProjectConfig }];
    });

    // The daemon still goes by a session's own file below the root, as the loader's warning says.
    const ownFile = sessionOwnFile(cwd, root);
    const loads = eidnaraConfigTiers.length > 0 || ownFile !== undefined || fault;
    if (!loads) {
        warn(`No eidnara.jsonc found — using defaults`);
        log.info("  Run 'setup' to create one with model recommendations");
    }
    for (const tier of eidnaraConfigTiers) {
        const fileName = basename(tier.path);
        pass(`Eidnara ${tier.label} config: ${shownFilePath(tier.path)}`);
        let failed = "cannot be read";
        try {
            const { rawText, rejections } = readTierFile(tier.path, tier.label);
            if (rejections.length > 0) throw new Error(rejections.join("; "));
            failed = "parse failed";
            checkNesting(rawText, 1);
            const substituted = substituteConfigVariables({
                // The keys that take literals alone go out first, as in the loader.
                text: tier.isProjectConfig ? rawText : screenUserTier(rawText).text,
                configPath: tier.path,
                isProjectConfig: tier.isProjectConfig,
            }).text;
            checkNesting(substituted);
            const { plain } = parseJsoncObject(substituted);
            const isWhole = tier.isProjectConfig || !screenUserTier(rawText).unread;
            const behind = isWhole ? "" : " only behind the replacement of its tokens";
            pass(`Eidnara ${tier.label} ${fileName} parses as valid JSONC${behind}`);
            const withoutEffect = tier.isProjectConfig ? undefined : keysWithoutEffectText(plain);
            if (withoutEffect !== undefined) warn(withoutEffect);
        } catch (err) {
            fail(
                `Eidnara ${tier.label} ${fileName} ${failed}: ${err instanceof Error ? err.message : String(err)}`,
            );
        }
        const off = describeSwitchesOff(tier.path, tier.label);
        if (off !== undefined) log.info(off);
    }
    const ownOff = ownFile === undefined ? undefined : describeSwitchesOff(ownFile, "project");
    if (ownOff !== undefined) log.info(ownOff);
    // The load can warn of a name in that last file, of which it takes no setting.
    if (loads || fileUnderOwnHome()) {
        try {
            const result = loadSessionConfigDetailed(cwd).config;
            const warnings = result.configWarnings ?? [];
            if (warnings.length > 0) {
                // The issue report carries no loader warnings, so the doctor is where they surface.
                for (const warning of warnings.slice(0, 4)) warn(warning);
                if (warnings.length > 4) {
                    warn(`... and ${warnings.length - 4} more config warning(s)`);
                }
            } else {
                pass("Eidnara config loads successfully");
            }
        } catch (err) {
            fail(
                `Could not load Eidnara config: ${err instanceof Error ? err.message : String(err)}`,
            );
            // The load that failed gave no warning.
            if (fault) warn(fault.sentence);
        }
    }

    // OpenCode merges the project's `opencode.json(c)` with the user config, so a plugin
    // registered only there is loaded as well; setup honors the same layout.
    const projectOpencode = readProjectOpenCodeConfigs(cwd);
    for (const parseError of projectOpencode.parseErrors) {
        fail(`Could not parse a project opencode config: ${parseError}`);
    }
    // The host merges the files of `openCodeConfigLayerPaths` and `OPENCODE_CONFIG_CONTENT`, so a
    // registration in any of them counts even when the user files lack the entry.
    const ofServers = takenEntries(lists, "server");
    const registeredInLoadedLayers = ofServers.some(({ root }) => root !== undefined);
    const isLoaded = ofServers.some(({ state }) => state === "loads");
    let serverPluginRegistered = false;
    if (opencodeFiles.some((file) => file.present)) {
        serverPluginRegistered = reportPluginEntries(
            opencodeFiles,
            "Plugin",
            registeredInLoadedLayers,
        );
    } else if (registeredInLoadedLayers) {
        const [list] = lists.filter(
            (it) => it.kind === "server" && !it.fault && it.entries.some((e) => e.root),
        );
        pass(`Plugin registered in a loaded OpenCode config layer (${shownFilePath(list.source)})`);
        serverPluginRegistered = true;
    }

    const told = [...opencodeFiles, ...tuiFiles].map(({ path }) => resolve(path));
    const isNamed = projectOpencode.parseErrors.length > 0 ? projectOpencode.paths : [];
    const faulty = lists.filter((list) => list.fault !== undefined);
    for (const { source, kind, fault } of faulty) {
        const what = kind === "server" ? "Plugin" : "TUI sidebar plugin";
        const name = shownFilePath(source);
        if (fault !== "text") {
            const form = fault === "entry" ? "has an entry of a form" : "is a value";
            fail(
                `${what} list in ${name} ${form} that OpenCode refuses, so OpenCode loads nothing of the ${kind === "server" ? "file" : "list"}. An entry is a text, or an array of a text and an object of options.`,
            );
        } else if (!told.concat(isNamed).includes(source))
            fail(
                `Could not parse ${name} to verify the ${what} entry, or read a file that it names by {file:...}`,
            );
    }
    const ofServer = faulty.filter(({ kind }) => kind === "server");
    const refused = [...ofServer, ...faulty].find(({ fault }) => fault !== "text");
    const held = refused ?? ofServer[0];
    if (held !== undefined) {
        const name = shownFilePath(held.source);
        openCodeSupported = false;
        unsupportedReason = refused
            ? `OpenCode refuses ${name}`
            : `${name} could not be parsed, or a file that it names by {file:...} could not be read`;
    }
    const unbuilt = lists.flatMap(({ kind, entries }) =>
        entries.flatMap(({ root, spec, state }) =>
            root && state === "unbuilt"
                ? `${shownRoot(spec, root)} names \`${PLUGIN_NAME}\`, and no built ${kind === "server" ? "plugin" : "sidebar"} stands there: OpenCode loads nothing of it. Build it, or take the entry out.`
                : [],
        ),
    );
    for (const line of new Set(unbuilt)) warn(line);
    // Nobody would fold behind a repair that turns OpenCode's compaction off beside no entry that loads. In a file that the
    // detector does not read, such as one above this directory, the entry can hold for this project alone, or stand beside
    // another word on compaction.
    const files = userPathsAvailable ? openCodeConfigLayerPaths(cwd) : [];
    const readByDetector = [...files.map((path) => resolve(path)), "OPENCODE_CONFIG_CONTENT"];
    const near = lists.filter(({ source }) => readByDetector.includes(source));
    const isLoadedHere = takenEntries(near, "server").some(({ state }) => state === "loads");
    if (serverPluginRegistered && !isLoadedHere && openCodeSupported) {
        openCodeSupported = false;
        unsupportedReason = isLoaded
            ? "the entry that loads the plugin stands in a file alone whose compaction settings doctor does not read"
            : ofServers.some(({ state }) => state === "unbuilt")
              ? "no built plugin stands at an entry of OpenCode's configuration"
              : "doctor cannot tell whether OpenCode loads the plugin by its entry";
    }

    const { enabled, authority, loaded } = resolveFoldAuthorityForDoctor(cwd);
    for (const line of doctorProjectLines(cwd, loaded?.config.allow_home_project)) log.info(line);
    const noProject = noProjectWarning(cwd, loaded);
    if (noProject !== undefined) warn(noProject);
    const compactionEnabled = authority.kind === "eidnara";
    log.info(`Fold authority: ${describeFoldAuthority(authority)}`);
    log.info(
        `A running Eidnara daemon applies a changed fold authority at a session's next quiescent bind; while another OpenCode instance holds the session, ${RESTART_OTHER_INSTANCES_STEP}. If an OpenCode instance started the daemon from a different configuration root, ${DAEMON_RESTART_STEP}.`,
    );
    let conflictResult: ReturnType<typeof detectConflicts> | null = null;
    let conflictDetectionError: string | null = null;
    if (enabled && authority.kind !== "unresolved") {
        try {
            conflictResult = detectConflicts(cwd, { compactionEnabled });
        } catch (error) {
            // `detectConflicts` reads `~/.omo`, which has no home to resolve against here.
            conflictDetectionError = error instanceof Error ? error.message : String(error);
        }
    }

    /** The conflicts that stand when doctor is through, so those behind a repair. */
    let standing = conflictResult;

    // Doctor uses the file-based compaction check because it has no OpenCode server handle.
    log.info(
        "Compaction check: file-based; the running server's resolved config may differ — `opencode debug config` is authoritative",
    );

    for (const source of conflictResult?.unresolved ?? []) {
        warn(`Not repairable by a config file edit: ${source}`);
    }
    if (authority.kind === "unresolved") {
        fail(
            `The Eidnara configuration does not load, so the fold authority is unresolved and OpenCode's compaction settings are left as they are: ${authority.reason}`,
        );
        if (enabled && nativeAutoCompactionOff(cwd)) {
            warn(
                "OpenCode's auto-compaction is off in its configuration as well, so a new session has no compaction at all until the Eidnara configuration is right and OpenCode is started anew",
            );
        }
    } else if (conflictDetectionError !== null) {
        fail(`Conflict detection unavailable: ${conflictDetectionError}`);
    } else if (conflictResult === null) {
        pass(
            "Eidnara is disabled (enabled: false); doctor leaves OpenCode's compaction settings, DCP, and OMO hooks as found",
        );
        log.info(DISABLED_KEEPS_OUT);
    } else if (conflictResult.disposition !== "none") {
        const disabling = conflictResult.disposition === "disable";
        if (!disabling) {
            warn(
                "No compaction manager is active: Eidnara compaction is off and OpenCode auto-compaction is disabled",
            );
        }
        for (const reason of conflictResult.reasons) {
            if (disabling) fail(`Conflict: ${reason}`);
            else warn(`Conflict: ${reason}`);
        }
        // Disabling native compaction needs a local server plugin entry and a supported OpenCode
        // (`openCodeSupported`, which includes the closure pin); turning `compaction.auto` back
        // on under native folds needs neither, so that repair still runs.
        const blocked =
            disabling && options.force && (!serverPluginRegistered || !openCodeSupported);
        // With a server's configuration that OpenCode refuses it does not start. Beside a sidebar's it does, so the repair that
        // gives a session its compaction back still runs there.
        const { noFoldAuthority } = conflictResult.conflicts;
        const isHeld = refused !== undefined && (refused.kind === "server" || !noFoldAuthority);
        if (options.force && isHeld) {
            fail(
                `Leaving conflicts in place: ${unsupportedReason}, and doctor writes nothing beside it.`,
            );
        } else if (blocked) {
            fail(
                !serverPluginRegistered
                    ? `Leaving conflicts in place: doctor found no local ${PLUGIN_NAME} entry in the loaded OpenCode config, so nothing would replace native compaction. Run 'setup' first.`
                    : `Leaving conflicts in place: ${unsupportedReason}, so Eidnara may not run to replace native compaction.`,
            );
        }
        if (options.force && !isHeld) {
            const repair = blocked ? nativeEnablementOnly(conflictResult) : conflictResult;
            try {
                const actions = fixConflicts(cwd, repair);
                for (const action of actions) {
                    pass(`Fixed: ${action}`);
                    fixed++;
                }
                if (actions.length > 0) {
                    warn("Restart OpenCode for conflict fixes to take effect");
                }
            } catch (error) {
                // `fixConflicts` can partially repair files before failing; the second
                // `detectConflicts` reports the on-disk state.
                fail(
                    `Conflict repair failed: ${error instanceof Error ? error.message : String(error)}`,
                );
            }
            const remaining = detectConflicts(cwd, { compactionEnabled });
            standing = remaining;
            if (disabling) {
                repairedCount = conflictResult.reasons.filter(
                    (reason) => !remaining.reasons.includes(reason),
                ).length;
            }
            for (const reason of [...remaining.reasons, ...remaining.unresolved]) {
                warn(`Still unresolved after repair: ${reason}`);
            }
        } else if (!options.force) {
            log.info("  Run 'doctor --force' to repair these conflicts");
        }
    } else if (!compactionEnabled) {
        pass(
            "No conflicts detected (compaction, DCP, OMO hooks) — OpenCode's native compaction folds (compaction.auto=true)",
        );
    } else {
        pass("No conflicts detected (compaction, DCP, OMO hooks)");
    }
    const inOpenCode = !isLoaded
        ? "doctor found no entry in OpenCode's configuration that loads Eidnara"
        : projectConfigDisabled()
          ? "OPENCODE_DISABLE_PROJECT_CONFIG is set, and OpenCode's sessions save nothing under it"
          : standing?.disposition === "disable"
            ? "a conflict named above turns Eidnara off"
            : undefined;
    log.info(describePastedText(loaded, inOpenCode));
    const waiting = waitingExtractionWarning(loaded, inOpenCode);
    if (waiting !== undefined) warn(waiting);
    const waitsWhileOff = waitsWhileOffNotice(loaded, inOpenCode);
    if (waitsWhileOff !== undefined) log.info(waitsWhileOff);
    const keyless = keylessModelNotice(loaded?.config ?? {}, process.env, "OpenCode");
    if (keyless !== undefined) log.info(keyless);
    const uncallable = uncallableModelWarning(loaded?.config ?? {}, "OpenCode");
    if (uncallable !== undefined) warn(uncallable);

    const isSidebarElsewhere = takenEntries(lists, "tui").some(({ root }) => root !== undefined);
    if (userPathsAvailable && !isSidebarElsewhere && !tuiFiles.some((file) => file.present)) {
        fail(
            `TUI sidebar plugin ${PLUGIN_NAME} is not registered (no tui.json at ${pathsOf(tuiFiles)})`,
        );
        log.info("  Run 'setup' to register the TUI sidebar plugin");
    } else if (userPathsAvailable) {
        reportPluginEntries(tuiFiles, "TUI sidebar plugin", isSidebarElsewhere);
    }

    const logPath = getEidnaraLogPath("opencode");
    if (existsSync(logPath)) {
        // A path that exists but is not a readable regular file (a directory or FIFO named by
        // EIDNARA_LOG_PATH) means the plugin cannot append to it, so the check fails.
        try {
            // `lstat` sees a symlink as a link, which the runtime logger refuses, so it fails here too.
            const logStat = lstatSync(logPath);
            if (!logStat.isFile()) throw new Error("not a regular file");
            const sizeKb = (logStat.size / 1024).toFixed(0);
            log.info(`Log file: ${logPath} (${sizeKb} KB)`);
        } catch (error) {
            fail(
                `Log file ${logPath} exists but could not be read: ${error instanceof Error ? error.message : String(error)}`,
            );
        }
    } else {
        log.info(`Log file: ${logPath} (not yet created)`);
    }

    // Dumps are grouped by project so users can identify each project's dumps.
    const diagnostics = await collectDiagnostics(cwd);
    const dumpBuckets = diagnostics.history_summarizerDumps.byProject;
    if (dumpBuckets.length > 0) {
        const totalCount = dumpBuckets.reduce((sum, b) => sum + b.count, 0);
        const sessionCount = dumpBuckets.length;
        warn(
            `HistorySummarizer debug dumps: ${totalCount} file(s) across ${sessionCount} project(s)`,
        );
        for (const bucket of dumpBuckets) {
            log.info(`  [${bucket.directory}] ${bucket.count} file(s)`);
            for (const dump of bucket.recent.slice(0, 3)) {
                const age = dump.ageMinutes;
                const ageStr = age < 60 ? `${age}m ago` : `${Math.round(age / 60)}h ago`;
                log.info(`    ${dump.name} (${ageStr})`);
            }
            if (bucket.count > 3) {
                log.info(`    ... and ${bucket.count - 3} more`);
            }
        }
    }
    const legacy = diagnostics.history_summarizerDumps.legacyDumps;
    if (legacy.count > 0) {
        log.info(
            `Legacy history_summarizer dumps (pre-v0.18.x): ${legacy.count} file(s) in ${legacy.dir}`,
        );
    }

    if (paths.omoConfig) {
        log.info(`OMO config found: ${paths.omoConfig}`);
    }

    if (storage?.status === "pass") pass(storage.message);
    else if (storage?.status === "warn") warn(storage.message);
    else if (storage?.status === "fail") fail(storage.message);
    else if (storage !== undefined) log.info(storage.message);
    const noSummaries = summarizerFailureText(storage, loaded);
    if (noSummaries !== undefined) warn(noSummaries);
    if (storage?.openFiles !== undefined) warn(openFilesText(storage.openFiles));
    const tried = triedMessagesText(storage?.captureQueue);
    if (tried !== undefined) warn(tried.doctor);
    const store = storeFromBeforeText(loaded);
    if (store !== undefined && storage?.status !== "fail") log.info(store);

    console.log("");
    log.message(`Summary: PASS ${passCount} / WARN ${warnCount} / FAIL ${failCount}`);
    const unresolved = failCount - repairedCount;
    if (unresolved === 0 && fixed === 0) {
        outro(endWithoutFailure(warnCount, "Everything looks good! ✨"));
        return 0;
    }
    if (unresolved === 0) {
        outro(`Fixed ${fixed} issue(s). Restart OpenCode to apply.`);
        return 0;
    }
    if (fixed > 0) {
        outro(
            `Fixed ${fixed} issue(s); ${unresolved} issue(s) still need manual attention. Restart OpenCode to apply the fixes.`,
        );
    } else {
        outro(`Found ${unresolved} issue(s) that need manual attention.`);
    }
    return 1;
}
