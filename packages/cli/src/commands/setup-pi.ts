import { loadSessionAdmission, loadUserTierConfigText } from "@eidnara/opencode/config";
import { resolveEidnaraProjectConfigPath } from "@eidnara/opencode/config/config-paths";
import { normalizeSummarizerChain } from "@eidnara/opencode/config/fold-authority";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { detectConflicts } from "@eidnara/opencode/shared/conflict-detector";
import {
    piModelRefToCanonical,
    resolveModelRefForPi,
} from "@eidnara/opencode/shared/harness-provider-map";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { KEEP_ANSWER, SETUP_FOR_OPENCODE } from "@eidnara/opencode/shared/setup-answers";
import { compareVersionStrings, PI_MINIMUM_VERSION } from "@eidnara/opencode/shared/version";
import { ensurePiPackageEntry, previewPiPackageEntry } from "../adapters/pi";
import type { PluginEntryResult } from "../adapters/types";
import {
    type AgentBlockKind,
    droppedAgentFields,
    pruneInvalidAgentFields,
    removeModuleChain,
} from "../lib/agent-config";
import { pluginRegisteredInLoadedLayers } from "../lib/diagnostics-opencode";
import { DISABLED_KEEPS_OUT, projectModeWarning, readEidnaraModes } from "../lib/eidnara-modes";
import { isSameModel, pickSummarizer, removeSummarizerChain } from "../lib/model-picker";
import { askPastedText, setPastedText } from "../lib/pasted-text";
import { getPiAgentDir, getPiUserExtensionsPath, getSharedUserConfigPath } from "../lib/paths";
import {
    detectPiBinary,
    getAvailableModels,
    getPiVersion,
    PI_PACKAGE_NAME,
    piRemoveCommand,
} from "../lib/pi-helpers";
import { offerPi, type RunnerSteps, runnerSteps } from "../lib/pi-runner";
import type { PromptIO } from "../lib/prompts";
import { storeFromBeforeText } from "../lib/runner-copy";
import { standaloneVersion } from "../lib/semver";
import {
    keepResearcher,
    missingLevelNotice,
    pickResearcher,
    standingResearcher,
} from "../lib/standing-researcher";
import {
    assertUserConfigUnchanged,
    editedText,
    oversizeOf,
    takeUserConfig,
    type UserConfig,
    writeUserConfig,
} from "../lib/user-config";
import { endSetup, proposedWithoutModelWarning } from "../lib/waiting-extraction";

export interface SetupEnvironment {
    detectPiBinary: () => { path: string } | null;
    getPiVersion: typeof getPiVersion;
    getAvailableModels: typeof getAvailableModels;
    paths: {
        getPiAgentConfigDir: typeof getPiAgentDir;
        getPiUserConfigPath: typeof getSharedUserConfigPath;
        getPiUserExtensionsPath: typeof getPiUserExtensionsPath;
    };
    /** What fetches a Pi for the daemon's own calls. Without it setup asks nothing about one. */
    runner?: RunnerSteps;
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
    runner: runnerSteps(),
};

const versionWarning = (version: string): string =>
    `Pi ${version} is older than the required ${PI_MINIMUM_VERSION}.\n` +
    `${PI_PACKAGE_NAME} declares \`@earendil-works/pi-coding-agent\` ^${PI_MINIMUM_VERSION} as its peer range, ` +
    `so older Pi installs may not load this extension.\n` +
    `Run \`pi update --self\` (or \`npm install -g @earendil-works/pi-coding-agent@latest\`) before continuing.`;

/** What stands behind a cancel where the package was registered ahead of setup, as the README has it. */
function stillLoads(where: string | undefined): string {
    if (where === undefined) return "";
    const remove = piRemoveCommand(where);
    const how = remove ? `run \`${remove}\`` : "delete its entry from packages[] in Pi's settings";
    return ` This Pi loads Eidnara all the same, and while capture is on, what is said in it waits in Eidnara's store. To take Eidnara out of Pi, ${how}.`;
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

/**
 * The spelling of `ref` that both harnesses read, where Pi reads that as the same provider. A `google-antigravity`
 * model stays as it was picked: Pi would run `google/<model>` by another provider.
 */
function sharedModelRef(ref: string): string {
    const canonical = piModelRefToCanonical(ref);
    return resolveModelRefForPi(canonical) === resolveModelRefForPi(ref) ? canonical : ref;
}

/** Returns the exact text setup would write to `configPath`. */
export function proposeEidnaraConfig(
    configPath: string,
    options: {
        /** `undefined` leaves the summarizer block as found, but for the next field. */
        history_summarizerModel?: string;
        /** Takes every summarizer model out. */
        history_summarizerRemoved?: boolean;
        /** The answer on pasted blocks; `undefined` leaves the key as found. */
        pastedText?: boolean;
        /** Leaves the block of the researcher as found; the three fields below then say nothing. */
        context_researcherKept?: boolean;
        context_researcherEnabled: boolean;
        context_researcherModel?: string;
        context_researcherThinkingLevel?: string;
        onInvalidAgentFields?: (kind: AgentBlockKind, fields: string[]) => void;
        onModuleChainRemoved?: (notice: string) => void;
        /** The file as it was taken, to edit in place; without it the file is read. */
        user?: UserConfig;
    },
): string {
    const user = options.user ?? takeUserConfig(configPath);
    const config = user.document;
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
    if (options.history_summarizerRemoved)
        removeSummarizerChain(config, configPath, options.onModuleChainRemoved);
    if (options.history_summarizerModel !== undefined) {
        const history_summarizer = isRecord(config.history_summarizer)
            ? config.history_summarizer
            : {};
        history_summarizer.model = piModelRefToCanonical(options.history_summarizerModel);
        delete history_summarizer.thinking_level;
        removeModuleChain(history_summarizer, configPath, options.onModuleChainRemoved);
        delete history_summarizer.disable;
        delete history_summarizer.enabled;
        reportInvalid("history_summarizer", compactObject(history_summarizer));
        config.history_summarizer = history_summarizer;
    }
    setPastedText(config, options.pastedText);

    if (options.context_researcherKept) {
        keepResearcher(config);
    } else {
        const context_researcher = isRecord(config.context_researcher)
            ? config.context_researcher
            : {};
        if (options.context_researcherEnabled) {
            context_researcher.model = options.context_researcherModel
                ? sharedModelRef(options.context_researcherModel)
                : undefined;
            context_researcher.thinking_level = options.context_researcherThinkingLevel;
        }
        context_researcher.disable = options.context_researcherEnabled ? undefined : true;
        context_researcher.enabled = undefined;
        reportInvalid("context-researcher", compactObject(context_researcher));
        config.context_researcher = context_researcher;
    }
    return editedText(user);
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

/**
 * What the config at `configPath` makes of OpenCode, which reads it too, where OpenCode loads Eidnara: both would compact,
 * and Eidnara is off there then, or neither does. A config that does not load gives no fold, and beside a project config
 * that does not, the setup for OpenCode would stop as well.
 */
function openCodesCompaction(configPath: string): string | undefined {
    const { enabled, compactionEnabled } = readEidnaraModes(configPath);
    if (!enabled) return undefined;
    try {
        const directory = process.cwd();
        if (loadSessionAdmission(directory).status !== "admitted") return undefined;
        if (!pluginRegisteredInLoadedLayers(directory)) return undefined;
        const { conflicts } = detectConflicts(directory, { compactionEnabled });
        if (conflicts.compactionAuto)
            return `OpenCode reads the same Eidnara config, and its own compaction is on. With a summarizer in that config Eidnara stays off in OpenCode. Run ${SETUP_FOR_OPENCODE} as well.`;
        if (conflicts.noFoldAuthority)
            return `OpenCode reads the same Eidnara config, and its own compaction is off. Without a summarizer nothing compacts a session there. Run ${SETUP_FOR_OPENCODE} as well and answer \`${KEEP_ANSWER}\`.`;
    } catch {
        // The setup for OpenCode says what is wrong there.
    }
    return undefined;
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
    // Ahead of the first question: without a package to register, or with settings that Pi does not load, every answer
    // would be for nothing.
    const found = previewPiPackageEntry(settingsPath);
    if (found.packageMissing || found.refusedByPi) {
        prompts.log.error(found.message);
        prompts.outro(
            found.packageMissing
                ? "Setup stopped: install the missing package, then rerun setup."
                : `Setup stopped: ${settingsPath} stays as it is. Correct it, then rerun setup.`,
        );
        return 1;
    }

    const configPath = env.paths.getPiUserConfigPath();
    if (configPath === undefined) {
        prompts.log.error(
            "No user configuration directory: set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.",
        );
        prompts.outro("Setup stopped.");
        return 1;
    }
    // Taken once, ahead of the first question: the answers are written over the text that they went by.
    let user: UserConfig;
    try {
        user = takeUserConfig(configPath);
    } catch (error) {
        prompts.log.error(error instanceof Error ? error.message : String(error));
        prompts.outro(
            "Setup stopped: put the user configuration right as said above and rerun setup.",
        );
        return 1;
    }

    const store = storeFromBeforeText(loadUserTierConfigText(configPath, user.text ?? "{}"));
    if (store !== undefined) prompts.log.info(store);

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
                    ? `Setup cancelled: upgrade Pi and try again.${stillLoads(found.loaded)}`
                    : "Setup cancelled: check the Pi installation and try again.",
            );
            return 1;
        }
    }

    spinner.start("Fetching available Pi models");
    const allModels = env.getAvailableModels(binary.path);
    spinner.stop(`Found ${allModels.length} model choices`);

    const configureHost = await prompts.confirm("Configure Pi to load Eidnara?", true);
    // The settings are a target only when registration is on. The preview writes nothing and runs in a dry run too, so
    // that one predicts the refusal a real run would make.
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

    // From the text and not from the loaders, which give no chain for a file with a key that they do not know.
    const existing = user.document.history_summarizer;
    // Ahead of the answers, which are put into this very object.
    const stood = normalizeSummarizerChain(existing).length > 0;
    const summarizer = await pickSummarizer(prompts, allModels, existing, "pi");
    const history_summarizerModel = summarizer.kind === "model" ? summarizer.model : undefined;
    const pastedText = await askPastedText(
        prompts,
        user,
        history_summarizerModel === undefined
            ? summarizer.kind === "remove"
                ? null
                : undefined
            : piModelRefToCanonical(history_summarizerModel),
    );

    const standing = standingResearcher(user.document);
    // The model of the file is offered beside the list, and without a list the user types one.
    const offered = [...allModels, standing.model ?? ""];
    const canBeAntigravity =
        allModels.length === 0 || offered.some((model) => model.startsWith("google-antigravity/"));
    const researcher = await pickResearcher(prompts, allModels, standing, {
        enable: "Enable context_researcher for /eidnara-aug?",
        withoutModel: "Pi runs none and OpenCode runs it with its own",
        ofModels: canBeAntigravity ? "; OpenCode has no google-antigravity provider" : undefined,
    });
    const context_researcherModel = researcher.kind === "model" ? researcher.model : undefined;
    let context_researcherThinkingLevel: string | undefined;
    if (context_researcherModel !== undefined) {
        // A level that stands beside the same model was chosen for it.
        const kept =
            standing.model !== undefined && isSameModel(standing.model, context_researcherModel)
                ? standing.thinkingLevel
                : undefined;
        context_researcherThinkingLevel =
            kept ?? (await pickCopilotThinkingLevel(prompts, context_researcherModel));
    } else if (researcher.kind === "keep") {
        const levelless = missingLevelNotice(standing, configPath);
        if (levelless !== undefined) prompts.log.warn(levelless);
    }

    const eidnara = readEidnaraModes(configPath, { summarizerModel: history_summarizerModel });
    if (!eidnara.enabled) {
        prompts.log.warn(
            `Eidnara is disabled (\`enabled: false\`) in ${configPath}; setup keeps that setting.`,
        );
        prompts.log.info(DISABLED_KEEPS_OUT);
    }
    const projectConfigPath = resolveEidnaraProjectConfigPath(
        resolveProjectRootDirectory(process.cwd()),
    );
    const projectWarning = projectModeWarning(
        projectConfigPath,
        eidnara,
        "Eidnara memory is off in this project. Adjust one of the configs if that is not intended.",
    );
    if (projectWarning !== undefined) prompts.log.warn(projectWarning);

    let registration: PluginEntryResult | undefined;
    let settings: Parameters<typeof offerPi>[1] = {};
    let proposed: ReturnType<typeof loadUserTierConfigText>;
    try {
        const proposal = proposeEidnaraConfig(configPath, {
            history_summarizerModel,
            history_summarizerRemoved: summarizer.kind === "remove",
            pastedText,
            context_researcherKept: researcher.kind === "keep",
            context_researcherEnabled: researcher.kind === "model",
            context_researcherModel,
            context_researcherThinkingLevel,
            onInvalidAgentFields: (kind, fields) =>
                prompts.log.warn(droppedAgentFields(configPath, kind, fields)),
            onModuleChainRemoved: (notice) => prompts.log.warn(notice),
            user,
        });
        const oversize = oversizeOf(configPath, proposal);
        if (oversize !== undefined) throw new Error(`${oversize}. Shorten it, then rerun setup.`);
        proposed = loadUserTierConfigText(configPath, proposal);
        settings = proposed.config;
        const withoutModel = proposedWithoutModelWarning(proposed);
        if (withoutModel !== undefined) prompts.log.warn(withoutModel);
        if (dryRun) {
            prompts.log.message(`[dry-run] would write Eidnara config to ${configPath}`);
        } else {
            assertUserConfigUnchanged(user, env.paths.getPiUserConfigPath());
            if (configureHost) {
                registration = ensurePiPackageEntry(settingsPath);
                if (!registration.ok) throw new Error(registration.message);
                prompts.log.success(registration.message);
            }
            const written = writeUserConfig(user, proposal, env.paths.getPiUserConfigPath());
            if (written) prompts.log.success(`Config written to ${configPath}`);
            else prompts.log.info(`${configPath} holds your answers already and stays as it is.`);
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
    const researcherLine = {
        keep: `kept as it stands${standing.model ? ` (${standing.model})` : ", without a model"}`,
        off: "disabled",
        model: `${context_researcherModel}${thinkingSuffix(context_researcherThinkingLevel)}`,
    }[researcher.kind];
    const summarizerLine = {
        keep: stood ? "existing chain kept" : "kept as it stands, without a model",
        remove: "none, every model of it is taken out",
        model: history_summarizerModel,
    }[summarizer.kind];
    const summary = [
        `Pi plugin: ${configureHost ? settingsPath : "skipped"}`,
        `Eidnara config: ${configPath}`,
        `HistorySummarizer: ${summarizerLine}`,
        `ContextResearcher: ${researcherLine}`,
    ].join("\n");

    prompts.note(summary, dryRun ? "Configuration (dry run — not written)" : "Configuration");
    const isFirstChain = summarizer.kind === "model" && !stood;
    const isLastChain = summarizer.kind === "remove" && stood;
    // A dry run writes no chain, and one that is saved while it asks is not its own.
    const inOpenCode =
        !dryRun && (isFirstChain || isLastChain) ? openCodesCompaction(configPath) : undefined;
    if (inOpenCode !== undefined) prompts.log.warn(inOpenCode);
    if (configureHost && env.runner !== undefined)
        await offerPi(prompts, settings, { path: binary.path, version }, env.runner, dryRun);
    // Pi has no `/eidnara-aug` where Eidnara is off, and refuses it for a researcher that is off or kept without a model.
    const canAugment =
        eidnara.enabled &&
        (researcher.kind === "model" ||
            (researcher.kind === "keep" && standing.model !== undefined));
    endSetup(
        prompts,
        user.document,
        dryRun
            ? "Dry run complete — nothing was written."
            : `Start a Pi session${canAugment ? " and try /eidnara-aug" : ""}`,
        { harness: "Pi", models: allModels },
        proposed,
    );
    return 0;
}
