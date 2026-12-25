import { existsSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";
import { resolveEidnaraProjectConfigPath } from "@eidnara/opencode/config/config-paths";
import { normalizeSummarizerChain } from "@eidnara/opencode/config/fold-authority";
import { piModelRefToCanonical } from "@eidnara/opencode/shared/harness-provider-map";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { ensurePiPackageEntry, previewPiPackageEntry } from "../adapters/pi";
import type { PluginEntryResult } from "../adapters/types";
import { type AgentBlockKind, pruneInvalidAgentFields } from "../lib/agent-config";
import { writeFileAtomic } from "../lib/atomic-write";
import { projectModeWarning, readEidnaraModes } from "../lib/eidnara-modes";
import { assertJsoncConfigsParseable } from "../lib/jsonc-config";
import {
    isSameModel,
    pickModel,
    pickSummarizer,
    pickSummarizerModel,
    type SummarizerChoice,
} from "../lib/model-picker";
import { askPastedText, setPastedText } from "../lib/pasted-text";
import { getPiAgentDir, getPiUserExtensionsPath, getSharedUserConfigPath } from "../lib/paths";
import {
    detectPiBinary,
    getAvailableModels,
    getPiVersion,
    PI_MINIMUM_VERSION,
    PI_PACKAGE_NAME,
} from "../lib/pi-helpers";
import type { PromptIO } from "../lib/prompts";
import { standaloneVersion } from "../lib/semver";
import { standingResearcher } from "../lib/standing-researcher";
import {
    assertUserConfigUnchanged,
    editedText,
    takeUserConfig,
    type UserConfig,
} from "../lib/user-config";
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

export interface RunSetupOptions {
    prompts?: PromptIO;
    env?: SetupEnvironment;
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

const versionWarning = (version: string): string =>
    `Pi ${version} is older than the required ${PI_MINIMUM_VERSION}.\n` +
    `${PI_PACKAGE_NAME} declares \`@earendil-works/pi-coding-agent\` ^${PI_MINIMUM_VERSION} as its peer range, ` +
    `so older Pi installs may not load this extension.\n` +
    `Run \`pi update --self\` (or \`npm install -g @earendil-works/pi-coding-agent@latest\`) before continuing.`;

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

export function writeEidnaraConfig(
    configPath: string,
    options: {
        /** `undefined` leaves the summarizer block as found. */
        history_summarizerModel?: string;
        /** The answer on pasted blocks; `undefined` leaves the key as found. */
        pastedText?: boolean;
        context_researcherEnabled: boolean;
        context_researcherModel?: string;
        context_researcherThinkingLevel?: string;
        onInvalidAgentFields?: (kind: AgentBlockKind, fields: string[]) => void;
        /** The file as it was taken, to edit in place; without it the file is read. */
        user?: UserConfig;
    },
): void {
    const user = options.user ?? takeUserConfig(configPath);
    const config = user.document;
    ensureDir(dirname(configPath));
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
    // comment-json keeps a section's comments as symbol-keyed metadata on the
    // parsed object; a spread copy would drop them from the rewritten file.
    if (options.history_summarizerModel !== undefined) {
        const history_summarizer = isRecord(config.history_summarizer)
            ? config.history_summarizer
            : {};
        history_summarizer.model = piModelRefToCanonical(options.history_summarizerModel);
        delete history_summarizer.thinking_level;
        // The module chain would shadow the picked model and the regular fallbacks.
        delete history_summarizer.module_model;
        delete history_summarizer.module_fallback_models;
        delete history_summarizer.disable;
        delete history_summarizer.enabled;
        reportInvalid("history_summarizer", compactObject(history_summarizer));
        config.history_summarizer = history_summarizer;
    }
    setPastedText(config, options.pastedText);

    const context_researcher = isRecord(config.context_researcher) ? config.context_researcher : {};
    if (options.context_researcherEnabled) {
        context_researcher.model = options.context_researcherModel
            ? piModelRefToCanonical(options.context_researcherModel)
            : undefined;
        context_researcher.thinking_level = options.context_researcherThinkingLevel;
    }
    context_researcher.disable = options.context_researcherEnabled ? undefined : true;
    context_researcher.enabled = undefined;
    reportInvalid("context-researcher", compactObject(context_researcher));
    config.context_researcher = context_researcher;
    writeFileAtomic(configPath, editedText(user));
}

/**
 * GitHub Copilot reasoning models need an explicit thinking level: the
 * Copilot API injects "minimal" as the default and then rejects it (400).
 * Other providers resolve their own default, so the prompt is skipped.
 */
async function pickCopilotThinkingLevel(
    prompts: PromptIO,
    model: string,
): Promise<string | undefined> {
    if (!model.startsWith("github-copilot/")) return undefined;
    prompts.log.warn(
        `GitHub Copilot reasoning models require an explicit thinking level.\n` +
            `Without it, Copilot injects "minimal" as a default — which it then rejects with a 400 error.`,
    );
    return prompts.selectOne("Select thinking level for context-researcher", [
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

/** Setup for Pi writes a model, so without a chain to keep it asks for one straight away. */
async function pickPiSummarizer(
    prompts: PromptIO,
    allModels: string[],
    existingChain: readonly string[],
): Promise<SummarizerChoice | undefined> {
    if (existingChain.length > 0) return pickSummarizer(prompts, allModels, existingChain, false);
    const model = await pickSummarizerModel(prompts, allModels);
    return model === undefined ? undefined : { kind: "model", model };
}

export async function runSetup(options: RunSetupOptions = {}): Promise<number> {
    const prompts = options.prompts ?? (await getDefaultPrompts());
    const env = options.env ?? DEFAULT_ENV;
    const dryRun = options.dryRun === true;

    prompts.intro("Eidnara for Pi: Setup");
    if (dryRun) {
        prompts.log.warn("Dry run — no files will be written and no package will be registered.");
    }

    const spinner = prompts.spinner();
    spinner.start("Checking Pi installation");
    const binary = env.detectPiBinary();
    if (!binary) {
        spinner.stop("Pi not found");
        prompts.log.warn("Could not find `pi` on PATH or in standard user install directories.");
        prompts.log.message("Install Pi first, then rerun setup.");
        prompts.outro("Setup stopped: install Pi and try again.");
        return 1;
    }

    // Only a line that is nothing but a version counts, so a wrapper warning that quotes
    // another tool's version cannot pass as the host's; anything else is unverified.
    const version = standaloneVersion(env.getPiVersion(binary.path));
    spinner.stop(
        version ? `Pi ${version} detected at ${binary.path}` : `Pi detected at ${binary.path}`,
    );

    const settingsPath = env.paths.getPiUserExtensionsPath();
    // Ahead of the first question: without a package to register, every answer would be for nothing.
    const missing = previewPiPackageEntry(settingsPath);
    if (missing.packageMissing) {
        prompts.log.error(missing.message);
        prompts.outro("Setup stopped: install the missing package, then rerun setup.");
        return 1;
    }

    const versionTooOld =
        version !== null && compareVersionStrings(version, PI_MINIMUM_VERSION) < 0;
    // An unreadable version leaves the minimum unverified, so it takes the same confirmation as an old one.
    if (version === null || versionTooOld) {
        prompts.log.warn(
            version !== null
                ? versionWarning(version)
                : `Pi did not report a version, so the required ${PI_MINIMUM_VERSION} cannot be verified.`,
        );
        const proceed = await prompts.confirm(
            "Continue with setup anyway? (subagents may fail at runtime)",
            false,
        );
        if (!proceed) {
            // A non-zero code keeps the dispatcher from printing next steps after nothing was written.
            prompts.outro(
                version !== null
                    ? "Setup cancelled: upgrade Pi and try again."
                    : "Setup cancelled: check the Pi installation and try again.",
            );
            return 1;
        }
    }

    spinner.start("Fetching available Pi models");
    const allModels = env.getAvailableModels(binary.path);
    spinner.stop(`Found ${allModels.length} model choices`);

    const configPath = env.paths.getPiUserConfigPath();
    if (configPath === undefined) {
        prompts.log.error(
            "No user configuration directory: set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.",
        );
        prompts.outro("Setup stopped.");
        return 1;
    }
    const configureHost = await prompts.confirm("Configure Pi to load Eidnara?", true);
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
    const preview = configureHost ? previewPiPackageEntry(settingsPath) : undefined;
    if (preview?.ok === false) {
        prompts.log.error(preview.message);
        prompts.outro(`Setup stopped: ${settingsPath} stays as it is.`);
        return 1;
    }
    if (preview && dryRun) {
        prompts.log.message(`[dry-run] ${preview.message}`);
    } else if (!configureHost) {
        prompts.log.warn("Skipped Pi package registration.");
    }

    // Taken once, ahead of the questions on what it holds: the answers are written over the text that they went by.
    let user: UserConfig;
    try {
        user = takeUserConfig(configPath);
    } catch (error) {
        prompts.log.error(error instanceof Error ? error.message : String(error));
        prompts.outro("Setup stopped: fix the malformed config and rerun setup.");
        return 1;
    }
    // From the text and not from the loaders, which give no chain for a file with a key that they do not know.
    const existingChain = normalizeSummarizerChain(user.document.history_summarizer);
    const summarizer = await pickPiSummarizer(prompts, allModels, existingChain);
    if (summarizer === undefined) return 1;
    const history_summarizerModel = summarizer.kind === "model" ? summarizer.model : undefined;
    const pastedText = await askPastedText(
        prompts,
        user,
        history_summarizerModel === undefined
            ? undefined
            : piModelRefToCanonical(history_summarizerModel),
    );

    const standing = standingResearcher(user.document);
    const context_researcherEnabled = await prompts.confirm(
        "Enable context_researcher for /eidnara-aug?",
        standing.enabled,
    );
    const context_researcherModel = context_researcherEnabled
        ? await pickModel(prompts, allModels, "context-researcher", standing.model)
        : undefined;
    let context_researcherThinkingLevel: string | undefined;
    if (context_researcherModel !== undefined) {
        // A level that stands beside the same model was chosen for it.
        const kept =
            standing.model !== undefined && isSameModel(standing.model, context_researcherModel)
                ? standing.thinkingLevel
                : undefined;
        context_researcherThinkingLevel =
            kept ?? (await pickCopilotThinkingLevel(prompts, context_researcherModel));
    }

    const eidnara = readEidnaraModes(configPath, { summarizerModel: history_summarizerModel });
    if (!eidnara.enabled) {
        prompts.log.warn(
            `Eidnara is disabled (\`enabled: false\`) in ${configPath}; setup keeps that setting.`,
        );
    }
    const projectConfigPath = resolveEidnaraProjectConfigPath(process.cwd());
    const projectWarning = projectModeWarning(
        projectConfigPath,
        eidnara,
        "Eidnara memory is off in this project. Adjust one of the configs if that is not intended.",
    );
    if (projectWarning !== undefined) prompts.log.warn(projectWarning);

    let registration: PluginEntryResult | undefined;
    try {
        if (dryRun) {
            prompts.log.message(`[dry-run] would write Eidnara config to ${configPath}`);
        } else {
            assertUserConfigUnchanged(user, env.paths.getPiUserConfigPath());
            if (configureHost) {
                registration = ensurePiPackageEntry(settingsPath);
                if (!registration.ok) throw new Error(registration.message);
                prompts.log.success(registration.message);
            }
            writeEidnaraConfig(configPath, {
                history_summarizerModel,
                pastedText,
                context_researcherEnabled,
                context_researcherModel,
                context_researcherThinkingLevel,
                onInvalidAgentFields: (kind, fields) =>
                    prompts.log.warn(
                        `Dropped invalid ${kind} field${fields.length > 1 ? "s" : ""} ${fields.join(", ")} from ${configPath}; the plugin would otherwise ignore the whole ${kind} block.`,
                    ),
                user,
            });
            prompts.log.success(`Config written to ${configPath}`);
        }
    } catch (error) {
        prompts.log.error(error instanceof Error ? error.message : String(error));
        if (registration?.undo) {
            try {
                registration.undo();
            } catch (rollbackError) {
                prompts.log.error(
                    rollbackError instanceof Error ? rollbackError.message : String(rollbackError),
                );
                prompts.outro(
                    "Setup stopped: undo the Pi plugin registration by hand, then rerun setup.",
                );
                return 1;
            }
        }
        prompts.outro(
            registration?.undo
                ? "Setup stopped: rolled back Pi changes."
                : "Setup stopped: nothing was changed.",
        );
        return 1;
    }

    const thinkingSuffix = (level: string | undefined): string =>
        level ? ` (thinking: ${level})` : "";
    const summary = [
        `Pi plugin: ${configureHost ? settingsPath : "skipped"}`,
        `Eidnara config: ${configPath}`,
        `HistorySummarizer: ${history_summarizerModel ?? "existing chain kept"}`,
        context_researcherEnabled
            ? `ContextResearcher: ${context_researcherModel}${thinkingSuffix(context_researcherThinkingLevel)}`
            : "ContextResearcher: disabled",
    ].join("\n");

    prompts.note(summary, dryRun ? "Configuration (dry run — not written)" : "Configuration");
    prompts.outro(
        dryRun
            ? "Dry run complete — nothing was written."
            : "Start a Pi session and try /eidnara-aug",
    );
    return 0;
}
