import { resolveEidnaraProjectConfigPath } from "@eidnara/opencode/config/config-paths";
import { piModelRefToCanonical } from "@eidnara/opencode/shared/harness-provider-map";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { stringify as stringifyJsonc } from "comment-json";
import { type PiRegistration, planPiRegistration } from "../adapters/pi";
import { type AgentBlockKind, pruneInvalidAgentFields } from "../lib/agent-config";
import { projectModeWarning, readEidnaraModes } from "../lib/eidnara-modes";
import { describeStop, type PlannedFile, resolveTarget, writePlanned } from "../lib/file-plan";
import { assertJsoncConfigsParseable, readJsoncTextForUpdate } from "../lib/jsonc-config";
import { askForModels, pickModel } from "../lib/model-picker";
import { getPiAgentDir, getPiUserExtensionsPath, getSharedUserConfigPath } from "../lib/paths";
import {
    detectPiBinary,
    getAvailableModels,
    getPiVersion,
    PI_MINIMUM_VERSION,
    PI_OFFLINE_SINCE,
    PI_PACKAGE_NAME,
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

export interface RunSetupOptions {
    prompts?: PromptIO;
    env?: SetupEnvironment;
    /**
     * When true, run the interactive wizard without writing files or registering plugins; print planned changes instead.
     */
    dryRun?: boolean;
    /** Runs behind each write, with the path of the file. */
    afterWrite?: (path: string) => void;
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

/** The shared config with the chosen models. It writes nothing. */
function planEidnaraConfig(
    configPath: string,
    options: {
        history_summarizerModel: string;
        history_summarizerThinkingLevel?: string;
        context_researcherEnabled: boolean;
        context_researcherModel?: string;
        context_researcherThinkingLevel?: string;
        onInvalidAgentFields?: (kind: AgentBlockKind, fields: string[]) => void;
    },
): PlannedFile {
    const file = resolveTarget(configPath);
    const { text: before, value: config } = readJsoncTextForUpdate(file);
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
    const history_summarizer = isRecord(config.history_summarizer) ? config.history_summarizer : {};
    history_summarizer.model = piModelRefToCanonical(options.history_summarizerModel);
    history_summarizer.thinking_level = options.history_summarizerThinkingLevel;
    delete history_summarizer.disable;
    delete history_summarizer.enabled;
    reportInvalid("history_summarizer", compactObject(history_summarizer));
    config.history_summarizer = history_summarizer;

    const context_researcher = isRecord(config.context_researcher) ? config.context_researcher : {};
    context_researcher.model =
        options.context_researcherEnabled && options.context_researcherModel
            ? piModelRefToCanonical(options.context_researcherModel)
            : undefined;
    context_researcher.thinking_level = options.context_researcherEnabled
        ? options.context_researcherThinkingLevel
        : undefined;
    context_researcher.disable = options.context_researcherEnabled ? undefined : true;
    context_researcher.enabled = undefined;
    reportInvalid("context-researcher", compactObject(context_researcher));
    config.context_researcher = context_researcher;
    const after = `${stringifyJsonc(config, null, 2)}\n`;
    return { path: configPath, file, before, after };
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
    const { dryRun = false, afterWrite } = options;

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
    const version = standaloneVersion(env.getPiVersion(binary.path, dryRun ? "none" : "known"));
    spinner.stop(
        version ? `Pi ${version} detected at ${binary.path}` : `Pi detected at ${binary.path}`,
    );

    const settingsPath = env.paths.getPiUserExtensionsPath();
    const versionTooOld =
        version !== null && compareVersionStrings(version, PI_MINIMUM_VERSION) < 0;
    // An unreadable version leaves the minimum unverified, so it takes the same confirmation as an old one.
    if (version === null || versionTooOld) {
        prompts.log.warn(
            version !== null
                ? versionWarning(version)
                : `The version of this Pi is not known, so the required ${PI_MINIMUM_VERSION} cannot be verified. Setup asks only a Pi that lies in Pi's own package; \`pi --version\` tells you.`,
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

    const configPath = env.paths.getPiUserConfigPath();
    if (configPath === undefined) {
        prompts.log.error(
            "No user configuration directory: set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.",
        );
        prompts.outro("Setup stopped.");
        return 1;
    }
    const configureHost = await prompts.confirm("Configure Pi to load Eidnara?", true);
    let preview: PiRegistration | undefined;
    // Read-only, and ahead of the questions on models: a refusal there is one that a dry run makes too.
    try {
        // Settings that Pi is not to be registered in are no target, so they may be malformed.
        assertJsoncConfigsParseable(configureHost ? [settingsPath, configPath] : [configPath]);
        resolveTarget(configPath);
        if (configureHost) preview = planPiRegistration(settingsPath);
    } catch (error) {
        prompts.log.error(error instanceof Error ? error.message : String(error));
        prompts.outro("Setup stopped: nothing was changed. Put that right and rerun setup.");
        return 1;
    }
    if (preview === undefined) {
        prompts.log.warn("Skipped Pi package registration.");
    } else if (dryRun) {
        prompts.log.message(`[dry-run] ${preview.describe(false)}`);
    }

    let allModels: string[] = [];
    if (dryRun) {
        prompts.log.info("A dry run does not start Pi, so you type the id of a model.");
    } else if (version === null || compareVersionStrings(version, PI_OFFLINE_SINCE) < 0) {
        prompts.log.info(
            `Setup starts no Pi for a list of its models that is older than ${PI_OFFLINE_SINCE} or of unknown version, since that could install packages. You type the id of a model.`,
        );
    } else {
        allModels = await askForModels(
            prompts,
            "Pi",
            "change files of its own, its settings and saved keys among them",
            () => env.getAvailableModels(binary.path),
        );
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

    let registration: PiRegistration | undefined;
    if (dryRun) {
        prompts.log.message(`[dry-run] would write Eidnara config to ${configPath}`);
    } else {
        try {
            const config = planEidnaraConfig(configPath, {
                history_summarizerModel,
                history_summarizerThinkingLevel,
                context_researcherEnabled,
                context_researcherModel,
                context_researcherThinkingLevel,
                onInvalidAgentFields: (kind, fields) =>
                    prompts.log.warn(
                        `Dropped invalid ${kind} field${fields.length > 1 ? "s" : ""} ${fields.join(", ")} from ${configPath}; the plugin would otherwise ignore the whole ${kind} block.`,
                    ),
            });
            // Made from the file as it stands now, since it can change while prompts are open.
            registration = configureHost ? planPiRegistration(settingsPath) : undefined;
            // The models come first: until the entry is there, Pi folds its sessions itself.
            writePlanned(registration ? [config, registration] : [config], afterWrite);
            prompts.log.success(`Config written to ${configPath}`);
            if (registration) prompts.log.success(`${registration.describe(true)}.`);
        } catch (error) {
            prompts.log.error(error instanceof Error ? error.message : String(error));
            prompts.outro(describeStop(error));
            return 1;
        }
    }

    const thinkingSuffix = (level: string | undefined): string =>
        level ? ` (thinking: ${level})` : "";
    const summary = [
        `Pi plugin: ${configureHost ? settingsPath : "skipped"}`,
        `Eidnara config: ${configPath}`,
        `HistorySummarizer: ${history_summarizerModel}${thinkingSuffix(history_summarizerThinkingLevel)}`,
        context_researcherEnabled
            ? `ContextResearcher: ${context_researcherModel}${thinkingSuffix(context_researcherThinkingLevel)}`
            : "ContextResearcher: disabled",
    ].join("\n");

    prompts.note(summary, dryRun ? "Configuration (dry run — not written)" : "Configuration");
    if (dryRun) {
        prompts.outro("Dry run complete: nothing was written.");
    } else if (!registration) {
        prompts.outro(
            `Only ${configPath} was written, and Pi's settings stay as they are. To register Eidnara in Pi, run setup again.`,
        );
    } else if (registration.off) {
        prompts.outro(
            `Written. Pi runs without Eidnara as long as its entry in ${settingsPath} turns the extension off.`,
        );
    } else {
        prompts.outro(
            "Written. Restart your Pi session and try /eidnara-aug. Verify with: eidnara doctor --harness pi",
        );
    }
    return 0;
}
