import { existsSync } from "node:fs";
import { dirname } from "node:path";
import {
    loadProjectTierAdmission,
    loadUserTierConfigDetailed,
    loadUserTierConfigText,
} from "@eidnara/opencode/config";
import { resolveEidnaraProjectConfigPath } from "@eidnara/opencode/config/config-paths";
import {
    describeFoldAuthority,
    foldAuthorityOf,
    normalizeSummarizerChain,
} from "@eidnara/opencode/config/fold-authority";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import {
    type CompactionPatch,
    type ConflictResult,
    conflictDisposition,
    DCP_CONFLICT_REASON,
    detectConflicts,
    hasOmoPlugin,
    openCodeConfigLayerPaths,
    pluginEntriesOutside,
} from "@eidnara/opencode/shared/conflict-detector";
import {
    type ConflictRepair,
    collectOmoConfigPaths,
    OMO_HOOKS_REPAIR,
    planConflictEdits,
} from "@eidnara/opencode/shared/conflict-fixer";
import {
    appendJsoncArrayValues,
    removeJsoncArrayEntries,
    setJsoncValue,
} from "@eidnara/opencode/shared/jsonc-edit";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { stringify as stringifyJsonc } from "comment-json";
import productionInputs from "../../../../release/production-inputs.lock.json";
import {
    installedPluginEntry,
    isDevPathPluginEntry,
    matchesPluginEntry,
    packageNameSources,
} from "../adapters/opencode";
import { type AgentBlockKind, pruneInvalidAgentFields } from "../lib/agent-config";
import { type EidnaraModes, projectModeWarning, readEidnaraModes } from "../lib/eidnara-modes";
import {
    describeStop,
    type PlannedFile,
    resolveTarget,
    stoppedPartWay,
    writePlanned,
} from "../lib/file-plan";
import {
    assertJsoncConfigsParseable,
    readJsoncConfigForUpdate,
    readJsoncLenient,
    readJsoncTextForUpdate,
} from "../lib/jsonc-config";
import { askForModels, pickModel } from "../lib/model-picker";
import { detectOpenCode } from "../lib/opencode-detect";
import { getAvailableModels, getOpenCodeVersion } from "../lib/opencode-helpers";
import { type ConfigPaths, detectConfigPaths } from "../lib/paths";
import { log, type PromptIO, type PromptLog, promptIO } from "../lib/prompts";
import { compareVersionStrings } from "../lib/version";

const PLUGIN_NAME = "@eidnara/opencode";
const DCP_PLUGIN_NAME = "@tarquinen/opencode-dcp";
/** Mirrors the `@opencode-ai/plugin` peer dependency in `packages/opencode-plugin/package.json`. */
export const OPENCODE_MINIMUM_VERSION = "1.15.0";
/** The OpenCode release whose binary the daemon's harness closure pins. */
export const QUALIFIED_OPENCODE_VERSION: string = productionInputs.harnesses.opencode.version;

/** Doctor's failure and setup's warning for an OpenCode `version` other than the pinned release. */
export function unpinnedOpenCodeMessage(version: string): string {
    return `OpenCode ${version} is not OpenCode ${QUALIFIED_OPENCODE_VERSION}, the release the daemon's harness closure pins; the daemon runs OpenCode model calls only with that release's binary. Install opencode-ai@${QUALIFIED_OPENCODE_VERSION} with npm, then run \`eidnara daemon stop\` if a daemon is running so the plugin starts one with it.`;
}

function resolveWriterModes(
    sharedConfigPath: string,
    directory: string,
    log: PromptLog,
): EidnaraModes {
    const modes = readEidnaraModes(sharedConfigPath);
    if (!modes.enabled) {
        log.warn(
            `Eidnara is disabled (\`enabled: false\`) in ${sharedConfigPath}; setup keeps that setting and leaves OpenCode's compaction settings as they are.`,
        );
    }
    const projectConfigPath = resolveEidnaraProjectConfigPath(directory);
    const warning = projectModeWarning(
        projectConfigPath,
        modes,
        "OpenCode's native settings follow the shared config, and Eidnara memory is off in this project. Adjust one of the configs if that is not intended.",
    );
    if (warning !== undefined) log.warn(warning);
    return modes;
}

export interface PluginFileOptions {
    /** Take opencode-dcp out of the list as well. */
    removeDcp?: boolean;
    /** The `compaction` keys to write and their values; keys it omits are left as found. */
    compaction?: CompactionPatch;
    /** Another config that registers this plugin. OpenCode would load one entry here beside it twice. */
    registeredBy?: string;
}

/** A file with a `plugin` list. */
export interface PlannedPluginFile extends PlannedFile {
    /** What the write does to this plugin's entries, as done or as planned. */
    describe(done: boolean): string;
}

/**
 * The file at `path` with this plugin registered, in one text with every other change that it gets. It
 * writes nothing. OpenCode resolves a package-name entry such as `@eidnara/opencode` from the npm
 * registry, where this package is not published, so every such entry goes. A local entry that names this
 * package is kept, and with one here, or with `registeredBy`, none is added.
 */
export function planPluginFile(
    path: string,
    { removeDcp = false, compaction = {}, registeredBy }: PluginFileOptions = {},
): PlannedPluginFile {
    const file = resolveTarget(path);
    const { text: before, value } = readJsoncTextForUpdate(file);
    if (value.plugin !== undefined && !Array.isArray(value.plugin)) {
        // An edit would replace a hand-written scalar or object wholesale.
        throw new Error(
            `Refusing to overwrite ${path}: "plugin" must be an array of plugin entries, found ${JSON.stringify(value.plugin)}`,
        );
    }
    const plugins: unknown[] = Array.isArray(value.plugin) ? value.plugin : [];
    const own = plugins.find((entry) => isDevPathPluginEntry(entry, dirname(path)));
    const named = plugins.filter((entry) => matchesPluginEntry(entry, PLUGIN_NAME));
    const adds = own === undefined && registeredBy === undefined ? installedPluginEntry() : null;

    let after = before ?? "{}\n";
    for (const name of removeDcp ? [PLUGIN_NAME, DCP_PLUGIN_NAME] : [PLUGIN_NAME]) {
        after = removeJsoncArrayEntries(after, ["plugin"], (entry) =>
            matchesPluginEntry(entry, name),
        ).text;
    }
    if (adds !== null) after = appendJsoncArrayValues(after, ["plugin"], [adds]);
    if (isRecord(value.compaction)) {
        for (const [key, target] of Object.entries(compaction)) {
            after = setJsoncValue(after, ["compaction", key], target);
        }
    } else if (Object.keys(compaction).length > 0) {
        after = setJsoncValue(after, ["compaction"], compaction);
    }
    if (before === null) after = `${JSON.stringify(JSON.parse(after), null, 2)}\n`;

    const describe = (done: boolean): string => {
        const say = (past: string, base: string) => (done ? past : base);
        const gone = named.map(pluginEntryName).join(", ");
        if (adds !== null) {
            return gone === ""
                ? `${say("Added", "add")} ${adds} to ${path}`
                : `${say("Replaced", "replace")} ${gone} with ${adds} in ${path}`;
        }
        if (gone !== "") return `${say("Removed", "remove")} ${gone} from ${path}`;
        if (own !== undefined) {
            return `${say("Kept", "keep")} the entry ${pluginEntryName(own)} of ${path}`;
        }
        const verb = before === null ? say("Created", "create") : say("Left", "leave");
        return `${verb} ${path} without an Eidnara entry, since ${registeredBy} has one`;
    };
    return { path, file, before, after, describe };
}

/** OpenCode's own file, and the terminal's, for which no other file can stand in. */
function planPluginFiles(
    paths: Pick<ConfigPaths, "opencodeConfig" | "tuiConfig">,
    options: Pick<PluginFileOptions, "removeDcp" | "compaction"> = {},
): { host: PlannedPluginFile; tui: PlannedPluginFile } {
    const elsewhere = pluginEntriesOutside(process.cwd(), paths.opencodeConfig);
    // A package-name entry in another layer loads nothing, so only a local entry counts.
    const registeredBy = elsewhere.find(({ entry, baseDir }) =>
        isDevPathPluginEntry(entry, baseDir),
    )?.source;
    return {
        host: planPluginFile(paths.opencodeConfig, { ...options, registeredBy }),
        tui: planPluginFile(paths.tuiConfig),
    };
}

/**
 * Every file of one setup, in an order in which somebody folds behind each write. Nothing is undone, so a
 * run that ends between two writes leaves the user with what is written by then.
 *
 * Where Eidnara shall fold, its summarizer chain comes first, which leaves OpenCode's compaction as it is:
 * beside `compaction.auto=true` the plugin turns itself off. That goes off with the plugin's entry, and in a
 * project's file behind it. The hooks of oh-my-opencode and opencode-dcp go ahead of the two while OpenCode
 * folds. Where its compaction is off already those hooks can be all that folds, so they go behind.
 * Where OpenCode shall fold, its compaction goes on first and the chain goes behind it. The terminal's file
 * decides nothing about folding and is the last.
 */
function planWrites(
    eidnara: PlannedFile,
    { host, tui }: { host: PlannedFile; tui: PlannedFile },
    repair: ConflictRepair | null,
    eidnaraFolds: boolean,
): { files: PlannedFile[]; actions: string[] } {
    const { edits, actions } = planConflictEdits(
        process.cwd(),
        repair ?? { conflicts: {}, compactionPatch: {} },
        new Map([[host.file, host.after]]),
    );
    const others = [...edits].flatMap(([file, { path, from, text, setsAuto }]) =>
        file === host.file ? [] : [{ path, file, before: from, after: text, setsAuto }],
    );
    const opencode = { ...host, after: edits.get(host.file)?.text ?? host.after };
    const switches = others.filter(({ setsAuto }) => setsAuto);
    const hooks = others.filter(({ setsAuto }) => !setsAuto);
    const openCodeFolds = detectConflicts(process.cwd()).nativeCompaction.auto;
    const ordered = !eidnaraFolds
        ? [opencode, ...switches, eidnara, ...hooks]
        : openCodeFolds
          ? [eidnara, ...hooks, opencode, ...switches]
          : [eidnara, opencode, ...switches, ...hooks];
    return { files: [...ordered, tui], actions };
}

function pluginEntryName(entry: unknown): string {
    if (typeof entry === "string") return entry;
    if (Array.isArray(entry) && typeof entry[0] === "string") return entry[0];
    return String(entry);
}

/** The opencode-dcp entry of the file at `configPath`, by its name there. */
function dcpEntryOf(configPath: string): string | undefined {
    const { plugin } = readJsoncLenient(configPath).value;
    const entry = Array.isArray(plugin)
        ? plugin.find((each) => matchesPluginEntry(each, DCP_PLUGIN_NAME))
        : undefined;
    return entry === undefined ? undefined : pluginEntryName(entry);
}

/** `keep` records an explicit refusal, which the broader conflict-fix pass must honor. */
type DcpDecision = "absent" | "remove" | "keep";

async function resolveDcpConflictBeforeSetup(
    configPath: string,
    { log, confirm }: Pick<PromptIO, "log" | "confirm">,
): Promise<DcpDecision> {
    const entry = dcpEntryOf(configPath);
    if (entry === undefined) return "absent";

    log.warn(`Found conflicting plugin: ${entry}`);
    log.message(
        "opencode-dcp (Dynamic Context Pruning) and Eidnara both manage context.\n" +
            "Running both simultaneously will cause unpredictable behavior.",
    );
    const shouldRemove = await confirm("Remove opencode-dcp from your config?", true);
    if (!shouldRemove) {
        log.warn("Skipped — you may experience context management conflicts");
    }
    return shouldRemove ? "remove" : "keep";
}

/**
 * Drop the DCP conflict from a detection result so a later "apply automatic
 * fixes" answer cannot remove a plugin the user chose to keep.
 */
export function withoutDcpConflict(result: ConflictResult): ConflictResult {
    const conflicts = { ...result.conflicts, dcpPlugin: false };
    return {
        ...result,
        disposition: conflictDisposition(conflicts),
        reasons: result.reasons.filter((reason) => reason !== DCP_CONFLICT_REASON),
        conflicts,
    };
}

export const EIDNARA_FOLDS_COMPACTION: CompactionPatch = { auto: false, prune: false };
export const NATIVE_FOLDS_COMPACTION: CompactionPatch = { auto: true };

/** `keep` leaves every summarizer chain key as found; `remove` deletes all four. */
export type SummarizerChoice =
    | { kind: "model"; model: string }
    | { kind: "keep" }
    | { kind: "remove" };

const SUMMARIZER_CHAIN_KEYS = [
    "model",
    "fallback_models",
    "module_model",
    "module_fallback_models",
] as const;

export interface EidnaraConfigOptions {
    summarizer: SummarizerChoice;
    context_researcherEnabled: boolean;
    context_researcherModel: string | null;
    claudeMax: boolean;
}

/** Returns the exact text setup would write to `configPath`. */
export function proposeEidnaraConfig(configPath: string, options: EidnaraConfigOptions): string {
    const config = readJsoncConfigForUpdate(configPath);
    const summarizerModel = options.summarizer.kind === "model" ? options.summarizer.model : null;

    if (!config.$schema) {
        config.$schema =
            "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json";
    }

    if (options.summarizer.kind === "remove" && isRecord(config.history_summarizer)) {
        for (const key of SUMMARIZER_CHAIN_KEYS) delete config.history_summarizer[key];
    }
    if (summarizerModel) {
        const history_summarizer = asPlainRecord(config.history_summarizer);
        history_summarizer.model = summarizerModel;
        // `module_model` takes precedence over `model` in the summarizer chain, so the picked model
        // replaces it.
        delete history_summarizer.module_model;
        delete history_summarizer.module_fallback_models;
        delete history_summarizer.disable;
        delete history_summarizer.enabled;
        warnPrunedAgentFields(
            configPath,
            "history_summarizer",
            pruneInvalidAgentFields("history_summarizer", history_summarizer),
        );
        config.history_summarizer = history_summarizer;
    }

    const context_researcher = asPlainRecord(config.context_researcher);
    delete context_researcher.enabled;
    if (options.context_researcherEnabled) {
        delete context_researcher.disable;
        if (options.context_researcherModel) {
            context_researcher.model = options.context_researcherModel;
        }
    } else {
        context_researcher.disable = true;
    }
    warnPrunedAgentFields(
        configPath,
        "context-researcher",
        pruneInvalidAgentFields("context-researcher", context_researcher),
    );
    config.context_researcher = context_researcher;

    if (options.claudeMax) {
        config.cache_ttl = withClaudeMaxCacheTtl(config.cache_ttl, [
            summarizerModel,
            options.context_researcherModel,
        ]);
    }

    return `${stringifyJsonc(config, null, 2)}\n`;
}

/**
 * A parseable config can still hold a schema-invalid block such as `"history_summarizer": "old-model"`; config loading logs "invalid agent configuration, ignoring" for it, and the writer starts fresh the same way.
 * A plain object is returned as is because comment-json keeps a block's comments as symbol-keyed metadata that a spread copy loses.
 */
function asPlainRecord(value: unknown): Record<string, unknown> {
    return isRecord(value) ? value : {};
}

/**
 * Normalize a scalar `cache_ttl` into `{ default: existing }` before adding
 * per-model overrides. Selected Anthropic models receive the same 59m TTL as
 * the fixed overrides.
 */
export function withClaudeMaxCacheTtl(
    existing: unknown,
    selectedModels: readonly (string | null)[] = [],
): Record<string, string> {
    // The schema types every `cache_ttl` value as a string; a non-string value would fail the whole record.
    // An existing record is pruned in place so comment-json's comment metadata survives.
    const record = typeof existing === "string" ? { default: existing } : asPlainRecord(existing);
    for (const [key, value] of Object.entries(record)) {
        if (typeof value !== "string" || value.length === 0) delete record[key];
    }
    const cacheTtl = record as Record<string, string>;
    if (!cacheTtl.default) cacheTtl.default = "5m";
    cacheTtl["anthropic/claude-sonnet-4-6"] = "59m";
    cacheTtl["anthropic/claude-opus-4-6"] = "59m";
    for (const model of selectedModels) {
        if (model?.startsWith("anthropic/")) cacheTtl[model] = "59m";
    }
    return cacheTtl;
}

function warnPrunedAgentFields(configPath: string, kind: AgentBlockKind, removed: string[]): void {
    if (removed.length === 0) return;
    log.warn(
        `Dropped invalid ${kind} field${removed.length > 1 ? "s" : ""} ${removed.join(", ")} from ${configPath}; the plugin would otherwise ignore the whole ${kind} block.`,
    );
}

/** Chosen models count too: `pickModel` accepts manual entry when discovery returns nothing. */
export function hasAnthropicModel(models: readonly (string | null)[]): boolean {
    return models.some((model) => model?.startsWith("anthropic/") ?? false);
}

/**
 * `detectConflicts` and `fixConflicts` skip unparseable files, so these repair targets are checked before any write.
 * Only the effective member of each project `.jsonc`/`.json` pair is listed,
 * matching the file OpenCode loads, so a stale shadowed sibling cannot block setup.
 * OMO files count only when a conflict repair can reach them; the caller
 * decides that from the enabled mode, the OMO plugin entry, and the
 * first-time branch.
 */
/**
 * Shared Eidnara config can come from Pi; only OpenCode config establishes an OpenCode setup.
 * Every layer the host loads counts (user, `OPENCODE_CONFIG`, project files, inline
 * `OPENCODE_CONFIG_CONTENT`), because `detectConflicts` reads DCP and OMO entries from all of them.
 */
export function hasExistingOpenCodeSetup(
    paths: Pick<ConfigPaths, "opencodeConfigFormat" | "tuiConfigFormat">,
    directory: string,
): boolean {
    return (
        paths.opencodeConfigFormat !== "none" ||
        paths.tuiConfigFormat !== "none" ||
        openCodeConfigLayerPaths(directory).some((path) => existsSync(path)) ||
        Boolean(process.env.OPENCODE_CONFIG_CONTENT?.trim())
    );
}

/**
 * Reports the conflicts a re-detection still finds after a repair. The fixer edits only files
 * that exist and that its editor accepts, so an accepted repair can leave a conflict in place (an
 * OMO plugin entry with no OMO config file, or a config the editor refused). Returns whether any
 * conflict remains.
 */
export function reportRemainingConflicts(
    remaining: ConflictResult,
    output: Pick<typeof log, "warn" | "message"> = log,
): boolean {
    if (remaining.disposition === "none") return false;
    output.warn(
        remaining.disposition === "disable"
            ? "Conflicts remain after the automatic fixes; Eidnara stays disabled until they are resolved:"
            : "Conflicts remain after the automatic fixes; Eidnara runs with a warning until they are resolved:",
    );
    for (const reason of [...remaining.reasons, ...remaining.unresolved]) {
        output.message(`  • ${reason}`);
    }
    output.message(
        "For oh-my-opencode without a config file, add `disabled_hooks` (context-window-monitor, preemptive-compaction, anthropic-context-window-limit-recovery) to its config, then rerun setup.",
    );
    return true;
}

export function preflightConfigPaths(
    paths: ConfigPaths & { eidnaraConfig: string },
    directory: string,
    options: { omoRepairReachable: boolean },
): string[] {
    // Every OpenCode layer the host loads and that exists (the other user sibling, `OPENCODE_CONFIG`,
    // project files) is checked, since a malformed one breaks the host whether or not setup writes it.
    const loadedLayers = openCodeConfigLayerPaths(directory).filter(
        (path) => path !== paths.opencodeConfig && existsSync(path),
    );
    return [
        paths.opencodeConfig,
        paths.eidnaraConfig,
        paths.tuiConfig,
        ...loadedLayers,
        ...(options.omoRepairReachable ? collectOmoConfigPaths(directory) : []),
    ];
}

export interface SetupDependencies {
    io: PromptIO;
    /** Runs behind each write, with the path of the file. */
    afterWrite?: (path: string) => void;
}

export async function runSetup(
    dryRun = false,
    { io, afterWrite }: SetupDependencies = { io: promptIO },
): Promise<number> {
    const { log } = io;
    const confirm = (message: string, defaultYes?: boolean) => io.confirm(message, defaultYes);
    io.intro("Eidnara — Setup");
    if (dryRun) {
        log.warn("Dry run — no files will be written and no config will be changed.");
    }

    const s = io.spinner();
    s.start("Checking OpenCode installation");

    const detection = detectOpenCode();
    if (detection.kind === "none") {
        s.stop("OpenCode not found");
        const shouldContinue = await confirm(
            "OpenCode not found on PATH. Continue setup anyway?",
            false,
        );
        if (!shouldContinue) {
            log.info("Install OpenCode: https://opencode.ai");
            io.outro("Setup cancelled");
            return 1;
        }
    } else if (detection.kind === "desktop") {
        s.stop("OpenCode Desktop detected (CLI not installed)");
        log.info(
            "Model auto-discovery needs the OpenCode CLI; you will enter models manually. Install the CLI to auto-populate: https://opencode.ai",
        );
    } else if (dryRun) {
        s.stop(`OpenCode found at ${detection.binary}`);
        log.info(
            "A dry run does not start OpenCode, so its version is not checked and you type the id of a model.",
        );
    } else {
        const version = getOpenCodeVersion(detection.binary);
        s.stop(
            version === null
                ? "OpenCode detected (its version could not be read)"
                : `OpenCode ${version} detected`,
        );
        const versionWarning =
            version === null
                ? `The OpenCode version could not be read, so setup cannot check it against OpenCode ${QUALIFIED_OPENCODE_VERSION}, the release the daemon's harness closure pins.`
                : compareVersionStrings(version, OPENCODE_MINIMUM_VERSION) < 0
                  ? `OpenCode ${version} is older than the required ${OPENCODE_MINIMUM_VERSION}; the plugin may fail to load.`
                  : version !== QUALIFIED_OPENCODE_VERSION
                    ? unpinnedOpenCodeMessage(version)
                    : undefined;
        if (versionWarning !== undefined) {
            log.warn(versionWarning);
            const proceed = await confirm("Continue with setup anyway?", false);
            if (!proceed) {
                io.outro(
                    version === null
                        ? `Setup cancelled: make \`${detection.binary} --version\` print its version on a line of its own, or put opencode-ai@${QUALIFIED_OPENCODE_VERSION} first on PATH, and try again.`
                        : `Setup cancelled: install opencode-ai@${QUALIFIED_OPENCODE_VERSION} and try again.`,
                );
                return 1;
            }
        }
    }

    const detected = detectConfigPaths();
    if (detected.eidnaraConfig === undefined) {
        log.error(
            "No user configuration directory: set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.",
        );
        io.outro("Setup stopped.");
        return 1;
    }
    // The guard above narrows the user config path for every write and preflight that follows.
    const paths = { ...detected, eidnaraConfig: detected.eidnaraConfig };
    const hadExistingSetup = hasExistingOpenCodeSetup(paths, process.cwd());
    // With Eidnara disabled nothing conflicts, so no conflict repair is offered in that mode.
    const modes = resolveWriterModes(paths.eidnaraConfig, process.cwd(), log);
    const omoConfigs = collectOmoConfigPaths(process.cwd());
    const omoReachableWhenEnabled =
        hasOmoPlugin(process.cwd()) || (omoConfigs.length > 0 && !hadExistingSetup);

    // The preflight is read-only, so a dry run performs it too and predicts the refusal a real run would make.
    let eidnaraFile: string;
    let preview: ReturnType<typeof planPluginFiles>;
    try {
        assertJsoncConfigsParseable(
            preflightConfigPaths(paths, process.cwd(), {
                omoRepairReachable: modes.enabled && omoReachableWhenEnabled,
            }),
        );
        eidnaraFile = resolveTarget(paths.eidnaraConfig);
        preview = planPluginFiles(paths);
    } catch (error) {
        log.error(error instanceof Error ? error.message : String(error));
        io.outro("Setup stopped: nothing was changed. Put that right and rerun setup.");
        return 1;
    }

    let allModels: string[] = [];
    if (detection.kind === "cli" && !dryRun) {
        // OpenCode fetches a plugin that it is given by package name ahead of its answer, so while an entry
        // names ours so, it is asked without its plugins. The entry itself is replaced further down.
        const namesPackage = pluginEntriesOutside(process.cwd()).some(({ entry }) =>
            matchesPluginEntry(entry, PLUGIN_NAME),
        );
        allModels = await askForModels(
            io,
            "OpenCode",
            "change files of its own and install packages",
            () => getAvailableModels(detection.binary, undefined, namesPackage),
        );
        if (allModels.length > 0 && namesPackage) {
            log.info(
                `OpenCode was asked without its plugins, since its configuration names ${PLUGIN_NAME} by package name. Models that another plugin adds are not in the list.`,
            );
        }
    }

    const existingChain = normalizeSummarizerChain(
        loadUserTierConfigDetailed(paths.eidnaraConfig).config.history_summarizer,
    );
    const summarizer = await pickSummarizer(io, allModels, existingChain);
    const summarizerModel = summarizer.kind === "model" ? summarizer.model : null;

    const context_researcherEnabled = await confirm("Enable context_researcher?", false);
    let context_researcherModel: string | null = null;
    if (context_researcherEnabled) {
        context_researcherModel = await pickModel(io, allModels, "context-researcher");
        log.success(`ContextResearcher: ${context_researcherModel}`);
    }

    const hasAnthropic = hasAnthropicModel([
        ...allModels,
        summarizerModel,
        context_researcherModel,
    ]);
    let claudeMax = false;
    if (hasAnthropic) {
        log.message(
            "Claude Max/Pro subscribers get extended prompt caching (up to 1 hour).\n" +
                "This lets Eidnara defer context operations much longer, saving money.",
        );
        claudeMax = await confirm("Do you have a Claude Max or Pro subscription?", false);
        if (claudeMax) {
            log.success("Cache TTL set to 59m for Anthropic models");
        }
    }

    // The fold authority comes from the exact document setup writes, validated the way the plugin
    // loads it, before any conflict question or host edit.
    const source = readSourceText(eidnaraFile);
    const proposal = proposeEidnaraConfig(eidnaraFile, {
        summarizer,
        context_researcherEnabled,
        context_researcherModel,
        claudeMax,
    });
    const proposed = loadUserTierConfigText(paths.eidnaraConfig, proposal);
    const authority = foldAuthorityOf(proposed);
    const enabled = proposed.config.enabled !== false;
    const firstTimeOmoRepair = enabled && omoConfigs.length > 0 && !hadExistingSetup;
    const omoRepairReachable = enabled && omoReachableWhenEnabled;
    log.info(`Fold authority: ${describeFoldAuthority(authority)}`);
    const projectAdmission = loadProjectTierAdmission(process.cwd());
    const rejection =
        authority.kind === "unresolved"
            ? `the proposed user Eidnara config does not load: ${authority.reason}`
            : projectAdmission.status === "unresolved"
              ? `the project Eidnara config does not load: ${projectAdmission.reason}`
              : null;
    if (rejection !== null || authority.kind === "unresolved") {
        log.error(`Setup edits no host setting because ${rejection}`);
        io.outro("Setup stopped — fix the Eidnara config and rerun setup.");
        return 1;
    }
    if (omoRepairReachable && !modes.enabled) {
        try {
            assertJsoncConfigsParseable(omoConfigs);
        } catch (error) {
            log.error(error instanceof Error ? error.message : String(error));
            io.outro("Setup stopped — fix the malformed config and rerun setup.");
            return 1;
        }
    }
    if (dryRun) {
        log.message(`[dry-run] proposed ${paths.eidnaraConfig}:\n${proposal}`);
    }

    const dcpDecision: DcpDecision =
        dryRun || !enabled
            ? "absent"
            : await resolveDcpConflictBeforeSetup(paths.opencodeConfig, io);
    const removeDcp = dcpDecision === "remove";
    const eidnaraFolds = authority.kind === "eidnara";
    const compactionTarget: CompactionPatch = !enabled
        ? {}
        : eidnaraFolds
          ? EIDNARA_FOLDS_COMPACTION
          : NATIVE_FOLDS_COMPACTION;

    let conflictFix: ConflictResult | null = null;
    // When the user declines conflict fixes, setup preserves OpenCode's compaction flags if `compactionAuto`, `compactionPrune`, or `noFoldAuthority` is true.
    let keepNativeCompaction = false;
    if (hadExistingSetup && enabled) {
        const detected = detectConflicts(process.cwd(), { compactionEnabled: eidnaraFolds });
        const conflicts = dcpDecision === "keep" ? withoutDcpConflict(detected) : detected;
        if (conflicts.disposition !== "none") {
            log.warn(
                conflicts.disposition === "disable"
                    ? "Found conflicting configuration that can disable Eidnara:"
                    : "Found configuration that leaves the session without a fold authority:",
            );
            for (const reason of [...conflicts.reasons, ...conflicts.unresolved]) {
                log.message(`  • ${reason}`);
            }

            if (dryRun) {
                log.message("[dry-run] would offer to apply automatic conflict fixes");
            } else if (
                await confirm(
                    "Apply automatic conflict fixes to your OpenCode and OMO config files?",
                    true,
                )
            ) {
                conflictFix = conflicts;
            } else {
                const { compactionAuto, compactionPrune, noFoldAuthority } = conflicts.conflicts;
                keepNativeCompaction = compactionAuto || compactionPrune || noFoldAuthority;
                log.warn(
                    keepNativeCompaction
                        ? "Skipped automatic conflict fixes: the fold authority stays as configured and OpenCode's compaction settings stay as they are"
                        : "Skipped automatic conflict fixes: the plugin and hook conflicts stay as they are, and setup still writes its compaction settings",
                );
            }
        }
    }
    const hostCompaction = keepNativeCompaction ? {} : compactionTarget;

    if (dryRun) {
        log.message(
            `[dry-run] would ${preview.host.describe(false)}; ${describeCompactionWrite(hostCompaction)}`,
        );
        const dcp = enabled ? dcpEntryOf(paths.opencodeConfig) : undefined;
        if (dcp !== undefined) {
            log.message(`[dry-run] would ask to remove ${dcp} from ${paths.opencodeConfig}`);
        }
        log.message(
            `[dry-run] would write Eidnara config to ${paths.eidnaraConfig} (${describeFoldAuthority(authority)})`,
        );
        log.message(`[dry-run] would ${preview.tui.describe(false)}`);
    }

    // Existing users receive the OMO hook fixes in the `hadExistingSetup` conflict pass above.
    let disableOmoHooks = false;
    if (firstTimeOmoRepair) {
        log.warn(`Found oh-my-opencode config: ${omoConfigs.join(", ")}`);
        log.message(
            "These hooks may conflict:\n" +
                "  • context-window-monitor\n" +
                "  • preemptive-compaction\n" +
                "  • anthropic-context-window-limit-recovery",
        );

        if (dryRun) {
            log.message("[dry-run] would offer to disable conflicting oh-my-opencode hooks");
        } else if (await confirm("Disable these hooks in oh-my-opencode?", true)) {
            disableOmoHooks = true;
        } else {
            log.warn("Skipped — you may experience context management conflicts");
        }
    }

    let repairIncomplete = false;
    if (!dryRun && readSourceText(eidnaraFile) !== source) {
        log.error(
            `${paths.eidnaraConfig} changed while setup was running; setup wrote nothing so that edit is kept.`,
        );
        io.outro("Setup stopped — rerun setup to build a proposal from the current file.");
        return 1;
    }
    const finalProjectAdmission = dryRun
        ? projectAdmission
        : loadProjectTierAdmission(process.cwd());
    if (finalProjectAdmission.status === "unresolved") {
        log.error(
            `Setup edits no host setting because the project Eidnara config does not load: ${finalProjectAdmission.reason}`,
        );
        io.outro("Setup stopped — fix the Eidnara config and rerun setup.");
        return 1;
    }
    if (!dryRun) {
        try {
            // Made from the files as they stand now, since a file can change while prompts are open.
            const plugins = planPluginFiles(paths, { removeDcp, compaction: hostCompaction });
            const { files, actions } = planWrites(
                {
                    path: paths.eidnaraConfig,
                    file: eidnaraFile,
                    before: source,
                    after: proposal,
                },
                plugins,
                conflictFix ?? (disableOmoHooks ? OMO_HOOKS_REPAIR : null),
                eidnaraFolds,
            );
            writePlanned(files, afterWrite);
            log.success(plugins.host.describe(true));
            if (removeDcp) log.success("Removed opencode-dcp from plugin list");
            log.info(describeCompactionWrite(hostCompaction));
            for (const action of actions) log.success(action);
            if (conflictFix && actions.length === 0) {
                log.info("No additional conflict changes were needed");
            }
            log.success(`Config written to ${paths.eidnaraConfig}`);
            log.success(plugins.tui.describe(true));
        } catch (error) {
            log.error(error instanceof Error ? error.message : String(error));
            if (stoppedPartWay(error)) reportReadBack(paths, proposal, hostCompaction, log);
            io.outro(describeStop(error));
            return 1;
        }
        // The editor refuses some parseable files (duplicate keys, for one), so an accepted repair
        // can write nothing; re-detection reports what the files still hold.
        if (
            enabled &&
            reportRemainingConflicts(
                detectConflicts(process.cwd(), { compactionEnabled: eidnaraFolds }),
                { warn: log.warn, message: log.message },
            )
        ) {
            repairIncomplete = true;
        }
        if (reportReadBack(paths, proposal, hostCompaction, log)) {
            log.info("Written, restart required: OpenCode reads these files at startup.");
        } else {
            repairIncomplete = true;
        }
    }

    for (const source of packageNameSources(paths, process.cwd())) {
        log.warn(
            `${source} names ${PLUGIN_NAME} by package name, which OpenCode looks for in the npm registry. Setup leaves it as it is: take that entry out by hand.`,
        );
    }

    const summary = [
        `Plugin: ${PLUGIN_NAME}`,
        `Fold authority: ${describeFoldAuthority(authority)}`,
        `Compaction: ${describeCompactionWrite(hostCompaction)}`,
        summarizer.kind === "model"
            ? `HistorySummarizer: ${summarizer.model}`
            : summarizer.kind === "keep"
              ? "HistorySummarizer: existing chain kept"
              : "HistorySummarizer: none",
        context_researcherEnabled
            ? `ContextResearcher: enabled${context_researcherModel ? ` (${context_researcherModel})` : ""}`
            : "ContextResearcher: disabled",
    ].join("\n");

    io.note(summary, dryRun ? "Configuration (dry run — not written)" : "Configuration");

    if (dryRun) {
        io.outro("Dry run complete — nothing was written.");
        return 0;
    }

    if (repairIncomplete) {
        io.outro(
            "Setup finished with warnings — resolve the remaining conflicts, then restart OpenCode.",
        );
        return 1;
    }
    io.outro("Written; restart OpenCode to apply the changes.");

    return 0;
}

function readSourceText(path: string): string | null {
    return existsSync(path) ? readRegularFileSync(path) : null;
}

function describeCompactionWrite(compaction: CompactionPatch): string {
    if (compaction.auto === false) {
        return "OpenCode compaction.auto=false and compaction.prune=false (Eidnara folds; OpenCode's compaction would interfere)";
    }
    if (compaction.auto === true) {
        return "OpenCode compaction.auto=true, compaction.prune left as found (OpenCode's native compaction folds; prune is OpenCode's own tool-output policy)";
    }
    return "OpenCode compaction settings left unchanged";
}

function reportReadBack(
    paths: Pick<ConfigPaths, "opencodeConfig"> & { eidnaraConfig: string },
    proposal: string,
    compaction: CompactionPatch,
    log: PromptLog,
): boolean {
    const written = foldAuthorityOf(loadUserTierConfigDetailed(paths.eidnaraConfig));
    const host = readJsoncLenient(paths.opencodeConfig).value.compaction;
    const hostFields = isRecord(host) ? host : {};
    const hostMatches = Object.entries(compaction).every(
        ([key, value]) => hostFields[key] === value,
    );
    const eidnaraMatches = readSourceText(paths.eidnaraConfig) === proposal;
    log.message(
        `Read back: ${shownFilePath(paths.eidnaraConfig)} → ${describeFoldAuthority(written)}; ${shownFilePath(paths.opencodeConfig)} → compaction.auto=${String(hostFields.auto ?? "unset")}, compaction.prune=${String(hostFields.prune ?? "unset")}`,
    );
    if (eidnaraMatches && hostMatches) return true;
    log.warn(
        "The files do not both hold the proposed settings; the next OpenCode start runs with the read-back values above. Rerun setup, or run `eidnara doctor`.",
    );
    return false;
}

async function pickSummarizer(
    io: PromptIO,
    allModels: string[],
    existingChain: readonly string[],
): Promise<SummarizerChoice> {
    const choice = await io.selectOne("History summarizer", [
        { label: "Choose a summarizer model", value: "model", recommended: true },
        {
            label:
                existingChain.length > 0
                    ? `Keep the existing summarizer chain (${existingChain.join(", ")})`
                    : "Keep the existing summarizer settings (no model is configured)",
            value: "keep",
        },
        {
            label: "No summarizer: remove every summarizer model field",
            value: "remove",
        },
    ]);
    if (choice === "keep") return { kind: "keep" };
    if (choice === "remove") return { kind: "remove" };
    const model = await pickModel(io, allModels, "history_summarizer");
    io.log.success(`HistorySummarizer: ${model}`);
    return { kind: "model", model };
}
