import { existsSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";
import { loadProjectTierAdmission, loadUserTierConfigText } from "@eidnara/opencode/config";
import { resolveEidnaraProjectConfigPath } from "@eidnara/opencode/config/config-paths";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { piModelRefToCanonical } from "@eidnara/opencode/shared/harness-provider-map";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { stringify as stringifyJsonc } from "comment-json";
import type { PluginEntryResult } from "../adapters/types";
import { type AgentBlockKind, pruneInvalidAgentFields } from "../lib/agent-config";
import { writeFileAtomic } from "../lib/atomic-write";
import { type EidnaraModes, eidnaraModesOf, projectModeWarning } from "../lib/eidnara-modes";
import { assertJsoncConfigsParseable, readJsoncConfigForUpdate } from "../lib/jsonc-config";
import { pickModel } from "../lib/model-picker";
import { getPiAgentDir, getPiUserExtensionsPath, getSharedUserConfigPath } from "../lib/paths";
import {
    detectPiBinary,
    getAvailableModels,
    getPiVersion,
    isEidnaraPiPackageEntry,
    PI_MINIMUM_VERSION,
    PI_PACKAGE_SOURCE,
} from "../lib/pi-helpers";
import type { PromptIO } from "../lib/prompts";
import { standaloneVersion } from "../lib/semver";
import { compareVersionStrings } from "../lib/version";

export interface SetupEnvironment {
    detectPiBinary: () => { path: string } | null;
    getPiVersion: typeof getPiVersion;
    getAvailableModels: typeof getAvailableModels;
    paths: {
        getPiAgentConfigDir: typeof getPiAgentDir;
        getPiUserConfigPath: typeof getSharedUserConfigPath;
        getPiUserExtensionsPath: typeof getPiUserExtensionsPath;
    };
}

/** Throw when a restoration did not take effect so the caller reports a partial rollback. */
export type SetupRollback = () => Promise<void>;

export interface PiCompatibleSetupHost {
    displayName: string;
    cliName: string;
    packageSource: string;
    minimumVersion?: string;
    versionWarning?: (version: string, minimum: string) => string;
    /** Convert this host's model selector to the shared canonical config form. */
    modelRefToCanonical?: (ref: string) => string;
    ensurePluginEntry: (settingsPath: string) => Promise<PluginEntryResult>;
    beforeWrite?: (options: {
        binaryPath: string;
        cwd: string;
        prompts: PromptIO;
        dryRun: boolean;
        configureHost: boolean;
        eidnara: EidnaraModes;
    }) => Promise<SetupRollback | false>;
    /**
     * Undo a successful `ensurePluginEntry`. Throw when the undo did not take
     * effect: the caller then skips the native-settings rollback, because
     * restoring native context managers while the plugin stays registered
     * runs two managers side by side.
     */
    rollbackPluginEntry?: (registration: PluginEntryResult) => Promise<void>;
}

export interface RunSetupOptions {
    prompts?: PromptIO;
    env?: SetupEnvironment;
    host?: PiCompatibleSetupHost;
    /**
     * When true, run the interactive wizard without writing files or registering plugins; print planned changes instead.
     */
    dryRun?: boolean;
}

const DEFAULT_ENV: SetupEnvironment = {
    detectPiBinary,
    getPiVersion,
    getAvailableModels,
    paths: {
        getPiAgentConfigDir: getPiAgentDir,
        getPiUserConfigPath: getSharedUserConfigPath,
        getPiUserExtensionsPath,
    },
};

const DEFAULT_HOST: PiCompatibleSetupHost = {
    displayName: "Pi",
    cliName: "pi",
    packageSource: PI_PACKAGE_SOURCE,
    minimumVersion: PI_MINIMUM_VERSION,
    versionWarning: (version, minimum) =>
        `Pi ${version} is older than the required ${minimum}.\n` +
        `${PI_PACKAGE_SOURCE} declares \`@earendil-works/pi-coding-agent\` ^${minimum} as its peer range, ` +
        `so older Pi installs may not load this extension.\n` +
        `Run \`pi update --self\` (or \`npm install -g @earendil-works/pi-coding-agent@latest\`) before continuing.`,
    ensurePluginEntry: async (settingsPath) => {
        const settings = readJsoncConfigForUpdate(settingsPath);
        const packagesFieldExisted = Object.hasOwn(settings, "packages");
        try {
            const added = writePiSettingsPackage(settingsPath);
            return {
                ok: true,
                action: added ? "added" : "already_present",
                message: added
                    ? `Added ${PI_PACKAGE_SOURCE} to ${settingsPath}`
                    : `Eidnara package already present in ${settingsPath}`,
                configPath: settingsPath,
                packagesFieldExisted,
            };
        } catch (error) {
            return {
                ok: false,
                action: "error",
                message: error instanceof Error ? error.message : String(error),
                configPath: settingsPath,
            };
        }
    },
    rollbackPluginEntry: async (registration) => {
        if (registration.action === "added") {
            removePiSettingsPackage(
                registration.configPath,
                PI_PACKAGE_SOURCE,
                (registration as PluginEntryResult & { packagesFieldExisted?: boolean })
                    .packagesFieldExisted === false,
            );
        }
    },
};

function ensureDir(path: string): void {
    if (!existsSync(path)) mkdirSync(path, { recursive: true });
}

async function getDefaultPrompts(): Promise<PromptIO> {
    const { promptIO } = await import("../lib/prompts");
    return promptIO;
}

function compactObject<T extends Record<string, unknown>>(obj: T): T {
    for (const key of Object.keys(obj)) {
        if (obj[key] === undefined) delete obj[key];
    }
    return obj;
}

export function writePiSettingsPackage(
    settingsPath: string,
    packageSource = PI_PACKAGE_SOURCE,
): boolean {
    const settings = readJsoncConfigForUpdate(settingsPath);
    if (settings.packages !== undefined && !Array.isArray(settings.packages)) {
        // Refuse to replace a non-array `packages` value; overwriting it would discard user configuration.
        throw new Error(
            `Refusing to rewrite ${settingsPath}: "packages" is ${typeof settings.packages}, expected an array. Fix it by hand, then rerun setup.`,
        );
    }
    const packages = Array.isArray(settings.packages) ? settings.packages : [];
    // A version-pinned source (`npm:@eidnara/pi@0.1.0`), a local checkout, or the object form of
    // the same package counts as present; a second entry would load the extension twice.
    const present = packages.some(
        (entry) =>
            matchesPackageSource(entry, packageSource) ||
            (packageSource === PI_PACKAGE_SOURCE &&
                isEidnaraPiPackageEntry(entry, dirname(settingsPath))),
    );
    if (present) return false;

    packages.push(packageSource);
    settings.packages = packages;
    writeFileAtomic(settingsPath, `${stringifyJsonc(settings, null, 2)}\n`);
    return true;
}
function matchesPackageSource(entry: unknown, packageSource: string): boolean {
    return (
        typeof entry === "string" &&
        (entry === packageSource || entry.startsWith(`${packageSource}@`))
    );
}

export function removePiSettingsPackage(
    settingsPath: string,
    packageSource = PI_PACKAGE_SOURCE,
    removeFieldWhenEmpty = false,
): boolean {
    const settings = readJsoncConfigForUpdate(settingsPath);
    if (!Array.isArray(settings.packages)) return false;
    const packages = settings.packages;
    // Splicing in place preserves comments that comment-json attaches to
    // remaining entries; `filter` drops them.
    let removed = false;
    for (let index = packages.length - 1; index >= 0; index -= 1) {
        if (packages[index] !== packageSource) continue;
        packages.splice(index, 1);
        removed = true;
    }
    if (!removed) return false;
    if (removeFieldWhenEmpty && packages.length === 0) delete settings.packages;
    writeFileAtomic(settingsPath, `${stringifyJsonc(settings, null, 2)}\n`);
    return true;
}

export function proposePiEidnaraConfig(
    configPath: string,
    options: {
        history_summarizerModel: string;
        history_summarizerThinkingLevel?: string;
        context_researcherEnabled: boolean;
        context_researcherModel?: string;
        context_researcherThinkingLevel?: string;
        modelRefToCanonical?: (ref: string) => string;
        onInvalidAgentFields?: (kind: AgentBlockKind, fields: string[]) => void;
    },
): string {
    const config = readJsoncConfigForUpdate(configPath);
    const reportInvalid = (kind: AgentBlockKind, block: Record<string, unknown>) => {
        const removed = pruneInvalidAgentFields(kind, block);
        if (removed.length > 0) options.onInvalidAgentFields?.(kind, removed);
    };

    if (!config.$schema) {
        config.$schema =
            "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json";
    }

    // Model pickers return harness-native provider IDs. Persist only canonical
    // OpenCode-form IDs so every harness reads the same shared config.
    const toCanonical = options.modelRefToCanonical ?? piModelRefToCanonical;
    // comment-json keeps a section's comments as symbol-keyed metadata on the
    // parsed object; a spread copy would drop them from the rewritten file.
    const history_summarizer = isRecord(config.history_summarizer) ? config.history_summarizer : {};
    history_summarizer.model = toCanonical(options.history_summarizerModel);
    history_summarizer.thinking_level = options.history_summarizerThinkingLevel;
    delete history_summarizer.disable;
    delete history_summarizer.enabled;
    reportInvalid("history_summarizer", compactObject(history_summarizer));
    config.history_summarizer = history_summarizer;

    const context_researcher = isRecord(config.context_researcher) ? config.context_researcher : {};
    context_researcher.model =
        options.context_researcherEnabled && options.context_researcherModel
            ? toCanonical(options.context_researcherModel)
            : undefined;
    context_researcher.thinking_level = options.context_researcherEnabled
        ? options.context_researcherThinkingLevel
        : undefined;
    context_researcher.disable = options.context_researcherEnabled ? undefined : true;
    context_researcher.enabled = undefined;
    reportInvalid("context-researcher", compactObject(context_researcher));
    config.context_researcher = context_researcher;
    return `${stringifyJsonc(config, null, 2)}\n`;
}

function readSourceText(path: string): string | null {
    return existsSync(path) ? readRegularFileSync(path) : null;
}

/**
 * GitHub Copilot reasoning models need an explicit thinking level: the
 * Copilot API injects "minimal" as the default and then rejects it (400).
 * Other providers resolve their own default, so the prompt is skipped.
 */
async function pickCopilotThinkingLevel(
    prompts: PromptIO,
    role: "history_summarizer" | "context-researcher",
    model: string,
): Promise<string | undefined> {
    if (!model.startsWith("github-copilot/")) return undefined;
    prompts.log.warn(
        `GitHub Copilot reasoning models require an explicit thinking level.\n` +
            `Without it, Copilot injects "minimal" as a default — which it then rejects with a 400 error.`,
    );
    return prompts.selectOne(`Select thinking level for ${role}`, [
        {
            label: "medium — good quality, moderate cost (Recommended)",
            value: "medium",
            recommended: true,
        },
        { label: "low — faster, less thorough", value: "low" },
        { label: "high — best quality, slowest", value: "high" },
        { label: "off — no thinking, fastest (not recommended)", value: "off" },
    ]);
}

export async function runSetup(options: RunSetupOptions = {}): Promise<number> {
    const prompts = options.prompts ?? (await getDefaultPrompts());
    const env = options.env ?? DEFAULT_ENV;
    const host = options.host ?? DEFAULT_HOST;
    const dryRun = options.dryRun === true;

    prompts.intro(`Eidnara for ${host.displayName} — Setup`);
    if (dryRun) {
        prompts.log.warn("Dry run — no files will be written and no package will be registered.");
    }

    const spinner = prompts.spinner();
    spinner.start(`Checking ${host.displayName} installation`);
    const binary = env.detectPiBinary();
    if (!binary) {
        spinner.stop(`${host.displayName} not found`);
        prompts.log.warn(
            `Could not find \`${host.cliName}\` on PATH or in standard user install directories.`,
        );
        prompts.log.message(`Install ${host.displayName} first, then rerun setup.`);
        prompts.outro(`Setup stopped — install ${host.displayName} and try again`);
        return 1;
    }

    // Only a line that is nothing but a version counts, so a wrapper warning that quotes
    // another tool's version cannot pass as the host's; anything else is unverified.
    const version = standaloneVersion(env.getPiVersion(binary.path));
    spinner.stop(
        version
            ? `${host.displayName} ${version} detected at ${binary.path}`
            : `${host.displayName} detected at ${binary.path}`,
    );

    const minimum = host.minimumVersion;
    const versionTooOld =
        minimum !== undefined && version !== null && compareVersionStrings(version, minimum) < 0;
    // An unreadable version leaves the minimum unverified, so it takes the same confirmation as an old one.
    const versionUnknown = minimum !== undefined && version === null;
    if (minimum !== undefined && (versionTooOld || versionUnknown)) {
        prompts.log.warn(
            version !== null
                ? (host.versionWarning?.(version, minimum) ??
                      `${host.displayName} ${version} is older than required ${minimum}.`)
                : `${host.displayName} did not report a version, so the required ${minimum} cannot be verified.`,
        );
        const proceed = await prompts.confirm(
            "Continue with setup anyway? (subagents may fail at runtime)",
            false,
        );
        if (!proceed) {
            // A non-zero code keeps the dispatcher from printing next steps after nothing was written.
            prompts.outro(
                version !== null
                    ? `Setup cancelled — upgrade ${host.displayName} and try again.`
                    : `Setup cancelled — check the ${host.displayName} installation and try again.`,
            );
            return 1;
        }
    }

    spinner.start(`Fetching available ${host.displayName} models`);
    const allModels = env.getAvailableModels(binary.path);
    spinner.stop(`Found ${allModels.length} model choices`);

    const settingsPath = env.paths.getPiUserExtensionsPath();
    const configPath = env.paths.getPiUserConfigPath();
    if (configPath === undefined) {
        prompts.log.error(
            "No user configuration directory: set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.",
        );
        prompts.outro("Setup stopped.");
        return 1;
    }
    const configureHost = await prompts.confirm(
        `Configure ${host.displayName} to load Eidnara?`,
        true,
    );
    // The read-only check runs in dry-run mode too, so a dry run predicts the refusal a real run would make.
    try {
        // Validate every target this run will write before writing any of
        // them, so a later invalid target cannot leave a partial setup.
        // The host settings file is a target only when registration is on.
        assertJsoncConfigsParseable(configureHost ? [settingsPath, configPath] : [configPath]);
    } catch (error) {
        prompts.log.error(error instanceof Error ? error.message : String(error));
        prompts.outro("Setup stopped — fix the malformed config and rerun setup.");
        return 1;
    }
    if (configureHost && dryRun) {
        prompts.log.message(
            `[dry-run] would register ${host.packageSource} for ${host.displayName} in ${settingsPath}`,
        );
    } else if (!configureHost) {
        prompts.log.warn(`Skipped ${host.displayName} package registration.`);
    }

    const history_summarizerModel = await pickModel(prompts, allModels, "history_summarizer");
    const history_summarizerThinkingLevel = await pickCopilotThinkingLevel(
        prompts,
        "history_summarizer",
        history_summarizerModel,
    );

    const context_researcherEnabled = await prompts.confirm(
        "Enable context_researcher for /eidnara-aug?",
        false,
    );
    const context_researcherModel = context_researcherEnabled
        ? await pickModel(prompts, allModels, "context-researcher")
        : undefined;
    const context_researcherThinkingLevel = context_researcherModel
        ? await pickCopilotThinkingLevel(prompts, "context-researcher", context_researcherModel)
        : undefined;

    const proposalOptions = {
        history_summarizerModel,
        history_summarizerThinkingLevel,
        context_researcherEnabled,
        context_researcherModel,
        context_researcherThinkingLevel,
        modelRefToCanonical: host.modelRefToCanonical,
        onInvalidAgentFields: (kind: AgentBlockKind, fields: string[]) =>
            prompts.log.warn(
                `Dropped invalid ${kind} field${fields.length > 1 ? "s" : ""} ${fields.join(", ")} from ${configPath}; the plugin would otherwise ignore the whole ${kind} block.`,
            ),
    };
    // Setup derives the modes and the user-tier admission from the same proposal it passes to
    // writeFileAtomic, and checks project-tier admission at the project root resolved from
    // process.cwd().
    let source: string | null;
    let proposal: string;
    try {
        source = readSourceText(configPath);
        proposal = proposePiEidnaraConfig(configPath, proposalOptions);
    } catch (error) {
        prompts.log.error(error instanceof Error ? error.message : String(error));
        prompts.outro("Setup stopped: fix the malformed config and rerun setup.");
        return 1;
    }
    const proposed = loadUserTierConfigText(configPath, proposal);
    const projectAdmission = loadProjectTierAdmission(resolveProjectRootDirectory(process.cwd()));
    const rejection =
        proposed.admission.status === "unresolved"
            ? `the proposed ${configPath} does not load: ${proposed.admission.reason}`
            : projectAdmission.status === "unresolved"
              ? `the project Eidnara config does not load: ${projectAdmission.reason}`
              : null;
    if (rejection !== null) {
        prompts.log.error(`Setup edits no host setting because ${rejection}`);
        prompts.outro("Setup stopped: fix the Eidnara config and rerun setup.");
        return 1;
    }
    const eidnara = eidnaraModesOf(proposed);
    if (!eidnara.enabled) {
        prompts.log.warn(
            `Eidnara is disabled (\`enabled: false\`) in ${configPath}; setup keeps that setting and leaves ${host.displayName}'s native context-manager settings as they are.`,
        );
    }
    const projectConfigPath = resolveEidnaraProjectConfigPath(process.cwd());
    const projectWarning = projectModeWarning(
        projectConfigPath,
        eidnara,
        `${host.displayName}'s native settings follow the shared config, so this project may run neither Eidnara memory nor the native memory manager. Adjust one of the configs if that is not intended.`,
    );
    if (projectWarning !== undefined) prompts.log.warn(projectWarning);
    const rollbackHost =
        (await host.beforeWrite?.({
            binaryPath: binary.path,
            cwd: process.cwd(),
            prompts,
            dryRun,
            configureHost,
            eidnara,
        })) ?? (async () => {});
    if (rollbackHost === false) {
        prompts.outro(`Setup stopped — could not configure ${host.displayName}.`);
        return 1;
    }

    let registration: PluginEntryResult | undefined;
    try {
        if (dryRun) {
            prompts.log.message(`[dry-run] would write Eidnara config to ${configPath}`);
        } else {
            if (configureHost) {
                registration = await host.ensurePluginEntry(settingsPath);
                if (!registration.ok) throw new Error(registration.message);
                prompts.log.success(registration.message);
            }
            if (readSourceText(configPath) !== source) {
                throw new Error(
                    `${configPath} changed while setup was running; setup did not write it, so that edit is kept. Rerun setup to build a proposal from the current file.`,
                );
            }
            ensureDir(dirname(configPath));
            writeFileAtomic(configPath, proposal);
            prompts.log.success(`Config written to ${configPath}`);
        }
    } catch (error) {
        prompts.log.error(error instanceof Error ? error.message : String(error));
        if (registration && !registration.ok && registration.pluginMayBeActive) {
            // The host's registration could not be undone or verified, so its native settings
            // stay as configured for Eidnara; restoring them could run two context managers.
            prompts.log.warn(
                `Left ${host.displayName} native settings as configured for Eidnara: ` +
                    `the Eidnara plugin may still be registered, and restoring them now could run two context managers at once.`,
            );
            prompts.outro(
                `Setup stopped — check the ${host.displayName} plugin state by hand, then rerun setup.`,
            );
            return 1;
        }
        if (registration?.ok && host.rollbackPluginEntry) {
            try {
                await host.rollbackPluginEntry(registration);
            } catch (rollbackError) {
                prompts.log.error(
                    rollbackError instanceof Error ? rollbackError.message : String(rollbackError),
                );
                prompts.log.warn(
                    `Left ${host.displayName} native settings as configured for Eidnara: ` +
                        `restoring them while the Eidnara plugin is still registered would run two context managers at once.`,
                );
                prompts.outro(
                    `Setup stopped — undo the ${host.displayName} plugin registration by hand, then rerun setup.`,
                );
                return 1;
            }
        }
        try {
            await rollbackHost();
        } catch (rollbackError) {
            prompts.log.error(
                rollbackError instanceof Error ? rollbackError.message : String(rollbackError),
            );
            prompts.outro(
                `Setup stopped — ${host.displayName} changes were only partly rolled back; finish the steps above by hand.`,
            );
            return 1;
        }
        prompts.outro(`Setup stopped — rolled back ${host.displayName} changes.`);
        return 1;
    }

    const thinkingSuffix = (level: string | undefined): string =>
        level ? ` (thinking: ${level})` : "";
    const summary = [
        `${host.displayName} plugin: ${configureHost ? settingsPath : "skipped"}`,
        `Eidnara config: ${configPath}`,
        `HistorySummarizer: ${history_summarizerModel}${thinkingSuffix(history_summarizerThinkingLevel)}`,
        context_researcherEnabled
            ? `ContextResearcher: ${context_researcherModel}${thinkingSuffix(context_researcherThinkingLevel)}`
            : "ContextResearcher: disabled",
    ].join("\n");

    prompts.note(summary, dryRun ? "Configuration (dry run — not written)" : "Configuration");
    prompts.outro(
        dryRun
            ? "Dry run complete — nothing was written."
            : `Start a ${host.displayName} session and try /eidnara-aug`,
    );
    return 0;
}
