import { existsSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import {
    loadSessionAdmission,
    loadUserTierConfigDetailed,
    loadUserTierConfigText,
    sessionConfigRoot,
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
import { collectOmoConfigPaths, fixConflicts } from "@eidnara/opencode/shared/conflict-fixer";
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
    isLocalPathPluginEntry,
    matchesPluginEntry,
    openCodePlugin,
    otherPluginInstall,
    type PluginKind,
} from "../adapters/opencode";
import {
    type AgentBlockKind,
    droppedAgentFields,
    pruneInvalidAgentFields,
    removeModuleChain,
} from "../lib/agent-config";
import {
    DISABLED_KEEPS_OUT,
    type EidnaraModes,
    projectModeWarning,
    readEidnaraModes,
} from "../lib/eidnara-modes";
import { type FileWrite, trackFiles, type WrittenFiles, writeOverRead } from "../lib/file-snapshot";
import {
    assertJsoncConfigsParseable,
    readJsoncConfigForUpdate,
    readJsoncLenient,
    readJsoncTextForUpdate,
} from "../lib/jsonc-config";
import { pickSummarizer, removeSummarizerChain, type SummarizerChoice } from "../lib/model-picker";
import { detectOpenCode } from "../lib/opencode-detect";
import {
    getAvailableModels,
    getOpenCodeVersion,
    OPENCODE_MODELS_PROBE_TIMEOUT_MS,
} from "../lib/opencode-helpers";
import {
    isPluginEntry,
    openCodePluginLists,
    projectFileOfPlugin,
    takenEntries,
} from "../lib/opencode-plugin-lists";
import { askPastedText, setPastedText } from "../lib/pasted-text";
import { type ConfigPaths, detectConfigPaths, getSharedUserConfigPath } from "../lib/paths";
import { log, type PromptIO, type PromptLog, promptIO } from "../lib/prompts";
import { copiedRelease, storeFromBeforeText } from "../lib/runner-copy";
import { keepResearcher, pickResearcher, standingResearcher } from "../lib/standing-researcher";
import { escapeControls } from "../lib/terminal-text";
import {
    assertUserConfigUnchanged,
    editedText,
    oversizeOf,
    takeUserConfig,
    type UserConfig,
    writeUserConfig,
} from "../lib/user-config";
import { compareVersionStrings } from "../lib/version";
import { endSetup, proposedWithoutModelWarning } from "../lib/waiting-extraction";

const PLUGIN_NAME = "@eidnara/opencode";
const DCP_PLUGIN_NAME = "@tarquinen/opencode-dcp";
/** Mirrors the `@opencode-ai/plugin` peer dependency in `packages/opencode-plugin/package.json`. */
export const OPENCODE_MINIMUM_VERSION = "1.15.0";
/** The OpenCode release whose binary the daemon's harness closure pins. */
export const QUALIFIED_OPENCODE_VERSION: string = productionInputs.harnesses.opencode.version;

/** What setup and doctor say of an OpenCode `version` other than the pinned release where the daemon has its copy of one. */
export const goesOnWithCopy = (version: string, copied: string): string =>
    `This is OpenCode ${version}. The daemon makes its own OpenCode model calls with its copy of OpenCode ${copied} from before.`;

/** Doctor's failure and setup's warning for an OpenCode `version` other than the pinned release. */
export function unpinnedOpenCodeMessage(version: string): string {
    return `OpenCode ${version} is not OpenCode ${QUALIFIED_OPENCODE_VERSION}, the release the daemon's harness closure pins; the daemon runs OpenCode model calls only with that release's binary. Install opencode-ai@${QUALIFIED_OPENCODE_VERSION} with npm, and open OpenCode again.`;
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
        log.info(DISABLED_KEEPS_OUT);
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

export function addPluginToOpenCodeConfig(
    configPath: string,
    _format: "json" | "jsonc" | "none",
    removeDcp = false,
    /** The `compaction` keys to write and their target values; keys it omits are left as found. */
    compaction: CompactionPatch = EIDNARA_FOLDS_COMPACTION,
    /** Another config layer, such as a project's file, holds a local Eidnara entry; it suppresses the global one so OpenCode does not load the plugin twice. */
    registeredElsewhere = false,
    /** The entry to register; see `installedPluginEntry`. */
    pluginEntry: () => string = installedPluginEntry,
): FileWrite | undefined {
    const { text: before, value: existing } = readJsoncTextForUpdate(configPath);
    assertPluginListValue(configPath, existing.plugin);
    if (registeredElsewhere) {
        log.info(
            `Eidnara is already registered in another OpenCode config file; not adding it to ${configPath}.`,
        );
    }
    if (before === null) {
        const created: Record<string, unknown> = registeredElsewhere
            ? {}
            : { plugin: [pluginEntry()] };
        if (Object.keys(compaction).length > 0) {
            created.compaction = { ...compaction };
        }
        return writeOverRead(configPath, before, `${stringifyJsonc(created, null, 2)}\n`);
    }

    let text = before;
    let changed = false;
    const rawPlugins: unknown[] = Array.isArray(existing.plugin) ? existing.plugin : [];
    const retainedPlugins = removeDcp
        ? rawPlugins.filter((plugin) => !matchesPluginEntry(plugin, DCP_PLUGIN_NAME))
        : rawPlugins;

    if (
        retainedPlugins.some(
            (plugin) =>
                isLocalPathPluginEntry(plugin) &&
                pluginEntryName(plugin).includes("context") &&
                !isDevPathPluginEntry(plugin, dirname(configPath)),
        )
    ) {
        log.warn(
            "An unverifiable local OpenCode plugin path was ignored; its package name is not Eidnara.",
        );
    }

    if (Array.isArray(existing.plugin)) {
        if (removeDcp) {
            const result = removeJsoncArrayEntries(text, ["plugin"], (plugin) =>
                matchesPluginEntry(plugin, DCP_PLUGIN_NAME),
            );
            if (result.removed) {
                text = result.text;
                changed = true;
            }
        }

        const isHere = retainedPlugins.some((it) => isDevPathPluginEntry(it, dirname(configPath)));
        const replaced = replacePackageNameEntries(
            text,
            registeredElsewhere || isHere,
            pluginEntry,
        );
        if (replaced !== text) {
            text = replaced;
            changed = true;
        }
    } else if (!registeredElsewhere) {
        text = setJsoncValue(text, ["plugin"], [pluginEntry()]);
        changed = true;
    }

    const targets = Object.entries(compaction);
    if (targets.length > 0) {
        if (!isRecord(existing.compaction)) {
            text = setJsoncValue(text, ["compaction"], { ...compaction });
            changed = true;
        } else {
            for (const [key, value] of targets) {
                if (existing.compaction[key] === value) continue;
                text = setJsoncValue(text, ["compaction", key], value);
                changed = true;
            }
        }
    }

    return changed ? writeOverRead(configPath, before, text) : undefined;
}

/** Writes the keys alone into a project's file, whose entries setup leaves as they are. */
function writeCompaction(file: string, compaction: CompactionPatch): FileWrite | undefined {
    const { text, value } = readJsoncTextForUpdate(file);
    let next = text ?? "{}";
    if (!isRecord(value.compaction)) next = setJsoncValue(next, ["compaction"], {});
    for (const [key, it] of Object.entries(compaction))
        next = setJsoncValue(next, ["compaction", key], it);
    return next === text ? undefined : writeOverRead(file, text, next);
}

export function addPluginToTuiConfig(
    configPath: string,
    _format: "json" | "jsonc" | "none",
    /** The entry to register; see `installedPluginEntry`. */
    pluginEntry: () => string = installedPluginEntry,
    isElsewhere = false,
): FileWrite | undefined {
    const { text, value: existing } = readJsoncTextForUpdate(configPath);
    assertPluginListValue(configPath, existing.plugin);
    if (isElsewhere && !Array.isArray(existing.plugin)) return undefined;
    if (text === null) {
        const created = `${stringifyJsonc({ plugin: [pluginEntry()] }, null, 2)}\n`;
        return writeOverRead(configPath, text, created);
    }

    const rawPlugins: unknown[] = Array.isArray(existing.plugin) ? existing.plugin : [];
    if (
        rawPlugins.some(
            (plugin) =>
                isLocalPathPluginEntry(plugin) &&
                pluginEntryName(plugin).includes("context") &&
                !isDevPathPluginEntry(plugin, dirname(configPath), "tui"),
        )
    ) {
        log.warn(
            "An unverifiable local TUI plugin path was ignored; its package name is not Eidnara.",
        );
    }

    const isHere = rawPlugins.some((it) => isDevPathPluginEntry(it, dirname(configPath), "tui"));
    const next = Array.isArray(existing.plugin)
        ? replacePackageNameEntries(text, isElsewhere || isHere, pluginEntry)
        : setJsoncValue(text, ["plugin"], [pluginEntry()]);
    return next !== text ? writeOverRead(configPath, text, next) : undefined;
}

/**
 * Registers `pluginEntry` in the `plugin` array of `text`.
 * OpenCode resolves a package-name entry such as `@eidnara/opencode` from the npm registry, where
 * this package is not published, so every such entry is removed. With a local entry for this package
 * here or in another file, which is `isRegistered`, no entry is added.
 */
function replacePackageNameEntries(
    text: string,
    isRegistered: boolean,
    pluginEntry: () => string,
): string {
    let next = removeJsoncArrayEntries(text, ["plugin"], (plugin) =>
        matchesPluginEntry(plugin, PLUGIN_NAME),
    ).text;
    if (!isRegistered) {
        next = appendJsoncArrayValues(next, ["plugin"], [pluginEntry()]);
    }
    return next;
}

export function findDcpPluginIndexes(plugins: unknown[]): number[] {
    return plugins
        .map((plugin, index) => (matchesPluginEntry(plugin, DCP_PLUGIN_NAME) ? index : -1))
        .filter((index) => index >= 0);
}

function pluginEntryName(entry: unknown): string {
    if (typeof entry === "string") return entry;
    if (Array.isArray(entry) && typeof entry[0] === "string") return entry[0];
    return String(entry);
}

/** `keep` records an explicit refusal, which the broader conflict-fix pass must honor. */
type DcpDecision = "absent" | "remove" | "keep";

async function resolveDcpConflictBeforeSetup(
    configPath: string,
    format: "json" | "jsonc" | "none",
    { log, confirm }: Pick<PromptIO, "log" | "confirm">,
): Promise<DcpDecision> {
    if (format === "none") return "absent";
    const ocConfig = readJsoncConfigForUpdate(configPath);
    const plugins = Array.isArray(ocConfig.plugin) ? ocConfig.plugin : [];
    const dcpIndexes = findDcpPluginIndexes(plugins);
    if (dcpIndexes.length === 0) return "absent";

    log.warn(`Found conflicting plugin: ${pluginEntryName(plugins[dcpIndexes[0]])}`);
    log.message(
        "opencode-dcp (Dynamic Context Pruning) and Eidnara both manage context.\n" +
            "Eidnara stays off in OpenCode while opencode-dcp is loaded.",
    );
    const shouldRemove = await confirm("Remove opencode-dcp from your config?", false);
    if (!shouldRemove) {
        log.warn("Skipped: Eidnara stays off in OpenCode while opencode-dcp is loaded");
    }
    return shouldRemove ? "remove" : "keep";
}

/** Whether the fixes edit what belongs to another plugin. Enter gives no consent to that. */
function editsAnotherPlugin(
    { conflicts }: ConflictResult,
    dcp: DcpDecision,
    opencodeConfig: string,
): boolean {
    // A yes to the file that was named is none to another one, which the fixes would edit as well.
    const isAgreed =
        dcp === "remove" &&
        findDcpPluginIndexes(pluginEntriesOutside(process.cwd(), opencodeConfig)).length === 0;
    return (
        (conflicts.dcpPlugin && !isAgreed) ||
        conflicts.omoPreemptiveCompaction ||
        conflicts.omoContextWindowMonitor ||
        conflicts.omoAnthropicRecovery
    );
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

export interface EidnaraConfigOptions {
    summarizer: SummarizerChoice;
    /** The answer on pasted blocks; `undefined` leaves the key as found. */
    pastedText?: boolean;
    /** Leaves the block of the researcher as found; `context_researcherModel` is then the model that stands there. */
    context_researcherKept?: boolean;
    context_researcherEnabled: boolean;
    context_researcherModel: string | null;
    claudeMax: boolean;
    onModuleChainRemoved?: (notice: string) => void;
    /** The file as it was taken, to edit in place; without it the file is read. */
    user?: UserConfig;
}

/** Returns the exact text setup would write to `configPath`. */
export function proposeEidnaraConfig(configPath: string, options: EidnaraConfigOptions): string {
    const user = options.user ?? takeUserConfig(configPath);
    const config = user.document;
    const summarizerModel = options.summarizer.kind === "model" ? options.summarizer.model : null;

    if (!config.$schema) {
        config.$schema =
            "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json";
    }

    if (options.summarizer.kind === "remove")
        removeSummarizerChain(config, configPath, options.onModuleChainRemoved);
    if (summarizerModel) {
        const history_summarizer = asPlainRecord(config.history_summarizer);
        history_summarizer.model = summarizerModel;
        removeModuleChain(history_summarizer, configPath, options.onModuleChainRemoved);
        delete history_summarizer.disable;
        delete history_summarizer.enabled;
        warnPrunedAgentFields(
            configPath,
            "history_summarizer",
            pruneInvalidAgentFields("history_summarizer", history_summarizer),
        );
        config.history_summarizer = history_summarizer;
    }
    setPastedText(config, options.pastedText);

    if (options.context_researcherKept) {
        keepResearcher(config);
    } else {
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
    }

    if (options.claudeMax) {
        config.cache_ttl = withClaudeMaxCacheTtl(config.cache_ttl, [
            summarizerModel,
            options.context_researcherModel,
        ]);
    }

    return editedText(user);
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
    log.warn(droppedAgentFields(configPath, kind, removed));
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

/**
 * The plugin writers append to an array and would replace any other `plugin`
 * value wholesale, so a hand-written scalar or object entry is refused up
 * front rather than silently discarded.
 */
export function assertPluginListShape(configPaths: readonly string[]): void {
    for (const configPath of configPaths) {
        assertPluginListValue(configPath, readJsoncLenient(configPath).value.plugin);
    }
}

/** The writers repeat this check on the value they re-read at commit time, since a file can change while prompts are open. */
function assertPluginListValue(configPath: string, plugin: unknown): void {
    if (plugin !== undefined && !Array.isArray(plugin)) {
        throw new Error(
            `Refusing to overwrite ${configPath}: "plugin" must be an array of plugin entries, found ${JSON.stringify(plugin)}`,
        );
    }
    if (plugin?.every(isPluginEntry) === false) assertListsTaken();
}

/** OpenCode loads nothing of a configuration that it refuses, so setup edits no file beside one. */
function assertListsTaken(): void {
    const why = {
        text: "it does not parse",
        value: 'its "plugin" value is no list, which OpenCode refuses',
        entry: 'its "plugin" list has an entry of a form that OpenCode refuses. An entry is a text, or an array of a text and an object of options',
    };
    for (const { source, kind, fault } of openCodePluginLists(process.cwd()))
        if (fault !== undefined && !(fault === "text" && kind === "tui"))
            throw new Error(`Refusing to edit ${escapeControls(source)}: ${why[fault]}.`);
}

/** The entries for Eidnara that hold in every project, and of the server also those of this directory. */
function standingEntries(kind: PluginKind, except?: string) {
    const lists = openCodePluginLists(process.cwd()).filter(
        ({ source, project }) =>
            source !== except &&
            (project === undefined || (kind === "server" && project === "here")),
    );
    return takenEntries(lists, kind).filter(({ root }) => root !== undefined);
}

function isRegisteredElsewhere(kind: PluginKind, target: string): boolean {
    return standingEntries(kind, resolve(target)).length > 0;
}

/** Whether the files show that OpenCode loads the plugin by an entry that stands, or else by the one that setup adds. */
function isLoadedBehindSetup(): boolean {
    const standing = standingEntries("server");
    if (standing.length > 0) return standing.some(({ state }) => state === "loads");
    try {
        return openCodePlugin(installedPluginEntry(), "/", "server")?.state === "loads";
    } catch {
        // The writer says what is wrong with this install.
        return true;
    }
}

export interface SetupDependencies {
    io: PromptIO;
    /** `betweenWrites` runs between the OpenCode and Eidnara config writes, regardless of write order. */
    betweenWrites?: () => void;
}

export async function runSetup(
    dryRun = false,
    { io, betweenWrites }: SetupDependencies = { io: promptIO },
): Promise<number> {
    const { log } = io;
    const confirm = (message: string, defaultYes?: boolean) => io.confirm(message, defaultYes);
    io.intro("Eidnara — Setup");
    if (dryRun) {
        log.warn("Dry run — no files will be written and no config will be changed.");
    }

    const eidnaraConfig = getSharedUserConfigPath();
    if (eidnaraConfig === undefined) {
        log.error(
            "No user configuration directory: set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.",
        );
        io.outro("Setup stopped.");
        return 1;
    }
    // Taken once, ahead of the first question: the proposal is made from the text that the questions went by.
    let user: UserConfig;
    try {
        user = takeUserConfig(eidnaraConfig);
    } catch (error) {
        log.error(error instanceof Error ? error.message : String(error));
        io.outro("Setup stopped: put the user configuration right as said above and rerun setup.");
        return 1;
    }

    const store = storeFromBeforeText(loadUserTierConfigText(eidnaraConfig, user.text ?? "{}"));
    if (store !== undefined) log.info(store);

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
    } else {
        const version = getOpenCodeVersion(detection.binary);
        s.stop(
            version === null
                ? "OpenCode detected (its version could not be read)"
                : `OpenCode ${version} detected`,
        );
        const host = user.document.host;
        const isOtherRelease =
            version !== null &&
            version !== QUALIFIED_OPENCODE_VERSION &&
            compareVersionStrings(version, OPENCODE_MINIMUM_VERSION) >= 0;
        const copied = isOtherRelease
            ? copiedRelease("opencode", isRecord(host) ? host.connection_file : undefined)
            : undefined;
        if (version !== null && copied !== undefined) log.info(goesOnWithCopy(version, copied));
        const versionWarning =
            version === null
                ? `The OpenCode version could not be read, so setup cannot check it against OpenCode ${QUALIFIED_OPENCODE_VERSION}, the release the daemon's harness closure pins.`
                : compareVersionStrings(version, OPENCODE_MINIMUM_VERSION) < 0
                  ? `OpenCode ${version} is older than the required ${OPENCODE_MINIMUM_VERSION}; the plugin may fail to load.`
                  : isOtherRelease && copied === undefined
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

    s.start("Fetching available models");

    // Ahead of its answer OpenCode fetches a plugin that it is given by package name, and at its first start behind a
    // new entry what its plugins need, so while an entry names ours it is asked without its plugins. An entry by
    // package name in the file that setup writes is replaced further down.
    const isNamed = openCodePluginLists(process.cwd()).some(
        ({ kind, entries }) => kind === "server" && entries.length > 0,
    );
    const answer =
        detection.kind === "cli" ? getAvailableModels(detection.binary, undefined, isNamed) : [];
    const allModels = answer ?? [];
    if (allModels.length > 0) {
        s.stop(`Found ${allModels.length} models`);
        if (isNamed) {
            log.info(
                `OpenCode was asked without its plugins, since its configuration names ${PLUGIN_NAME}. Models that another plugin adds are not in the list.`,
            );
        }
    } else {
        s.stop(answer === undefined ? "OpenCode did not answer in time" : "No models found");
        if (answer === undefined)
            log.info(
                `OpenCode gave no list of its models within ${OPENCODE_MODELS_PROBE_TIMEOUT_MS / 1000} seconds. At its first start behind a new plugin entry it fetches what its plugins need ahead of an answer, which can take minutes. Start OpenCode once, and run setup again.`,
            );
        log.warn("You can configure models manually in eidnara.jsonc later");
    }

    // Every write and preflight that follows goes by the user configuration that was taken.
    const paths = { ...detectConfigPaths(), eidnaraConfig };
    const hadExistingSetup = hasExistingOpenCodeSetup(paths, process.cwd());
    // With Eidnara disabled nothing conflicts, so no conflict repair is offered in that mode.
    const modes = resolveWriterModes(paths.eidnaraConfig, sessionConfigRoot(process.cwd()), log);
    const omoConfigs = collectOmoConfigPaths(process.cwd());
    const omoReachableWhenEnabled =
        hasOmoPlugin(process.cwd()) || (omoConfigs.length > 0 && !hadExistingSetup);

    // The preflight is read-only, so a dry run performs it too and predicts the refusal a real run would make.
    try {
        assertJsoncConfigsParseable(
            preflightConfigPaths(paths, process.cwd(), {
                omoRepairReachable: modes.enabled && omoReachableWhenEnabled,
            }),
        );
        assertPluginListShape([paths.opencodeConfig, paths.tuiConfig]);
        assertListsTaken();
        // The writers read the two so and refuse what they could not write back.
        for (const path of [paths.opencodeConfig, paths.tuiConfig]) readJsoncConfigForUpdate(path);
    } catch (error) {
        log.error(error instanceof Error ? error.message : String(error));
        io.outro("Setup stopped — fix the malformed config and rerun setup.");
        return 1;
    }

    // From the text and not from the loaders, which give no chain for a file with a key that they do not know.
    const existing = user.document.history_summarizer;
    // Ahead of the answers, which are put into this very object.
    const stood = normalizeSummarizerChain(existing).length > 0;
    const summarizer = await pickSummarizer(io, allModels, existing, "opencode");
    const summarizerModel = summarizer.kind === "model" ? summarizer.model : null;
    const pastedText = await askPastedText(
        io,
        user,
        summarizer.kind === "keep" ? undefined : summarizerModel,
    );

    const standing = standingResearcher(user.document);
    const researcher = await pickResearcher(io, allModels, standing, {
        enable: "Enable context_researcher?",
        withoutModel: "OpenCode runs it with its own and Pi runs none",
    });
    if (researcher.kind === "model") log.success(`ContextResearcher: ${researcher.model}`);
    /** The model that the researcher has behind this run. */
    const context_researcherModel = {
        keep: standing.model ?? null,
        off: null,
        model: researcher.kind === "model" ? researcher.model : null,
    }[researcher.kind];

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
    const proposal = proposeEidnaraConfig(paths.eidnaraConfig, {
        summarizer,
        pastedText,
        context_researcherKept: researcher.kind === "keep",
        context_researcherEnabled: researcher.kind === "model",
        context_researcherModel,
        claudeMax,
        onModuleChainRemoved: (notice) => log.warn(notice),
        user,
    });
    const proposed = loadUserTierConfigText(paths.eidnaraConfig, proposal);
    const authority = foldAuthorityOf(proposed);
    const enabled = proposed.config.enabled !== false;
    const firstTimeOmoRepair = enabled && omoConfigs.length > 0 && !hadExistingSetup;
    const omoRepairReachable = enabled && omoReachableWhenEnabled;
    log.info(`Fold authority: ${describeFoldAuthority(authority)}`);
    const projectAdmission = loadSessionAdmission(process.cwd());
    // The text was parsed above without the look at its size that the loaders take at a file.
    const rejection =
        oversizeOf(paths.eidnaraConfig, proposal) ??
        (authority.kind === "unresolved"
            ? `the proposed user Eidnara config does not load: ${authority.reason}`
            : projectAdmission.status === "unresolved"
              ? `the project Eidnara config does not load: ${projectAdmission.reason}`
              : null);
    if (rejection !== null || authority.kind === "unresolved") {
        log.error(`Setup edits no host setting because ${rejection}`);
        io.outro("Setup stopped — fix the Eidnara config and rerun setup.");
        return 1;
    }
    const withoutModel = proposedWithoutModelWarning(proposed);
    if (withoutModel !== undefined) log.warn(withoutModel);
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
            : await resolveDcpConflictBeforeSetup(
                  paths.opencodeConfig,
                  paths.opencodeConfigFormat,
                  io,
              );
    const removeDcp = dcpDecision === "remove";
    const eidnaraFolds = authority.kind === "eidnara";
    const compactionTarget: CompactionPatch = !enabled
        ? {}
        : eidnaraFolds
          ? EIDNARA_FOLDS_COMPACTION
          : NATIVE_FOLDS_COMPACTION;

    let conflictFix: ConflictResult | null = null;
    // When the user declines conflict fixes, setup preserves OpenCode's compaction flags if `compactionAuto`, `compactionPrune`, or `noFoldAuthority` is true.
    // It does so as well where nobody would fold in OpenCode's place.
    const isWithoutEntry = enabled && eidnaraFolds && !isLoadedBehindSetup();
    let keepNativeCompaction = isWithoutEntry;
    if (isWithoutEntry) {
        log.warn(
            "Nothing shows that OpenCode will load Eidnara, since no built plugin stands at its entry. Setup leaves OpenCode's compaction settings as they are. Build the plugin, or take the entry out, and run setup again.",
        );
    } else if (hadExistingSetup && enabled) {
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
                    !editsAnotherPlugin(conflicts, dcpDecision, paths.opencodeConfig),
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
    const projectFile =
        hostCompaction.auto === false ? projectFileOfPlugin(process.cwd()) : undefined;
    const written = { ...paths, opencodeConfig: projectFile ?? paths.opencodeConfig };

    if (dryRun) {
        log.message(
            `[dry-run] would add the plugin to ${paths.opencodeConfig}; ${describeCompactionWrite(hostCompaction)}${projectFile ? ` in ${projectFile}` : ""}`,
        );
        log.message(
            `[dry-run] would write Eidnara config to ${paths.eidnaraConfig} (${describeFoldAuthority(authority)})`,
        );
        log.message(`[dry-run] would add the TUI sidebar plugin to ${paths.tuiConfig}`);
    }

    // Existing users receive the OMO hook fixes in the `hadExistingSetup` conflict pass above.
    let disableOmoHooks = false;
    if (firstTimeOmoRepair) {
        log.warn(`Found oh-my-opencode config: ${omoConfigs.join(", ")}`);
        log.message(
            "Eidnara stays off in OpenCode while oh-my-opencode runs one of these hooks:\n" +
                "  • context-window-monitor\n" +
                "  • preemptive-compaction\n" +
                "  • anthropic-context-window-limit-recovery",
        );

        if (dryRun) {
            log.message("[dry-run] would offer to disable conflicting oh-my-opencode hooks");
        } else if (await confirm("Disable these hooks in oh-my-opencode?", false)) {
            disableOmoHooks = true;
        } else {
            log.warn(
                "Skipped: Eidnara stays off in OpenCode while oh-my-opencode runs one of them",
            );
        }
    }

    let repairIncomplete = isWithoutEntry;
    if (!dryRun) {
        try {
            assertUserConfigUnchanged(user, getSharedUserConfigPath());
            assertListsTaken();
            if (enabled && eidnaraFolds && !isWithoutEntry && !isLoadedBehindSetup())
                throw new Error("An entry of OpenCode's configuration changed meanwhile.");
        } catch (error) {
            log.error(error instanceof Error ? error.message : String(error));
            io.outro("Setup stopped: rerun setup to build a proposal from the current file.");
            return 1;
        }
    }
    const finalProjectAdmission = dryRun ? projectAdmission : loadSessionAdmission(process.cwd());
    if (finalProjectAdmission.status === "unresolved") {
        log.error(
            `Setup edits no host setting because the project Eidnara config does not load: ${finalProjectAdmission.reason}`,
        );
        io.outro("Setup stopped — fix the Eidnara config and rerun setup.");
        return 1;
    }
    if (!dryRun) {
        // Every file a later step may write is read first and followed from there, so a failure part-way (a
        // read-only directory, for example) takes the OpenCode registration and compaction flags back instead
        // of leaving the plugin active without its config.
        let files: WrittenFiles;
        try {
            files = trackFiles([
                ...preflightConfigPaths(paths, process.cwd(), { omoRepairReachable }),
                ...openCodeConfigLayerPaths(process.cwd()),
            ]);
        } catch (error) {
            log.error(error instanceof Error ? error.message : String(error));
            io.outro("Setup stopped before writing — make the file readable, then rerun setup.");
            return 1;
        }
        try {
            const writeHost = () => {
                files.record(
                    addPluginToOpenCodeConfig(
                        paths.opencodeConfig,
                        paths.opencodeConfigFormat,
                        removeDcp,
                        projectFile ? {} : hostCompaction,
                        isRegisteredElsewhere("server", paths.opencodeConfig),
                    ),
                );
                log.success(`OpenCode config is in place: ${paths.opencodeConfig}`);
                if (projectFile) {
                    files.record(writeCompaction(projectFile, hostCompaction));
                    log.success(`OpenCode config is in place: ${projectFile}`);
                }
                if (removeDcp) log.success("Removed opencode-dcp from plugin list");
                log.info(describeCompactionWrite(hostCompaction));

                if (conflictFix) {
                    const fix = conflictFix;
                    const actions = files.run(() => fixConflicts(process.cwd(), fix, projectFile));
                    if (actions.length > 0) {
                        for (const action of actions) log.success(action);
                    } else {
                        log.info("No additional conflict changes were needed");
                    }
                }
            };
            const writeEidnara = () => {
                const write = writeUserConfig(user, proposal, getSharedUserConfigPath());
                files.record(write);
                if (write) log.success(`Config written to ${paths.eidnaraConfig}`);
                else {
                    log.info(
                        `${paths.eidnaraConfig} holds your answers already and stays as it is.`,
                    );
                }
            };
            // A process killed between config writes leaves the first write persisted. Under Eidnara
            // folds the summarizer chain is written before `compaction.auto=false`, so that state
            // leaves OpenCode's previous compaction setting in effect alongside the new chain.
            if (eidnaraFolds) {
                writeEidnara();
                betweenWrites?.();
                writeHost();
            } else {
                writeHost();
                betweenWrites?.();
                writeEidnara();
            }
            const isAnothers = isRegisteredElsewhere("tui", paths.tuiConfig);
            const sidebar = addPluginToTuiConfig(
                paths.tuiConfig,
                paths.tuiConfigFormat,
                installedPluginEntry,
                isAnothers,
            );
            files.record(sidebar);
            const tuiName = basename(paths.tuiConfig);
            log.success(
                sidebar === undefined
                    ? `TUI sidebar plugin is registered in ${isAnothers ? "another OpenCode config file" : tuiName} already`
                    : `TUI sidebar plugin added to ${tuiName}`,
            );

            if (disableOmoHooks) {
                const actions = files.run(() =>
                    fixConflicts(process.cwd(), {
                        conflicts: {
                            compactionAuto: false,
                            compactionPrune: false,
                            noFoldAuthority: false,
                            dcpPlugin: false,
                            omoPreemptiveCompaction: true,
                            omoContextWindowMonitor: true,
                            omoAnthropicRecovery: true,
                        },
                        compactionPatch: {},
                    }),
                );
                if (actions.includes("Disabled conflicting oh-my-opencode hooks")) {
                    log.success("Hooks disabled in oh-my-opencode config");
                }
            }
        } catch (error) {
            log.error(error instanceof Error ? error.message : String(error));
            let rolledBack = true;
            try {
                files.undo();
            } catch (rollbackError) {
                rolledBack = false;
                log.error(
                    rollbackError instanceof Error ? rollbackError.message : String(rollbackError),
                );
            }
            reportReadBack(written, proposal, hostCompaction, log);
            io.outro(
                rolledBack
                    ? "Setup stopped: rolled back OpenCode changes."
                    : "Setup stopped: changes were only partly rolled back; check the files above, then rerun setup.",
            );
            return 1;
        }
        for (const { source, entries } of openCodePluginLists(process.cwd()))
            for (const other of entries.map(otherPluginInstall))
                if (other)
                    log.warn(
                        `OpenCode keeps the plugin entry that names ${other.registered}, which is another install than this one (${other.own}). To use this one, take the entry out of ${escapeControls(source)} and run setup again.`,
                    );
        // The editor refuses some parseable files (duplicate keys, for one), so an accepted repair
        // can write nothing; re-detection reports what the files still hold.
        if (
            enabled &&
            reportRemainingConflicts(
                detectConflicts(process.cwd(), { compactionEnabled: eidnaraFolds }),
                log,
            )
        ) {
            repairIncomplete = true;
        }
        if (reportReadBack(written, proposal, hostCompaction, log)) {
            log.info("Written, restart required: OpenCode reads these files at startup.");
        } else {
            repairIncomplete = true;
        }
    }

    const summary = [
        `Plugin: ${PLUGIN_NAME}`,
        `Fold authority: ${describeFoldAuthority(authority)}`,
        `Compaction: ${describeCompactionWrite(hostCompaction)}`,
        summarizer.kind === "model"
            ? `HistorySummarizer: ${summarizer.model}`
            : summarizer.kind === "keep"
              ? `HistorySummarizer: ${stood ? "existing chain kept" : "kept as it stands, without a model"}`
              : "HistorySummarizer: none",
        {
            keep: `ContextResearcher: kept as it stands${standing.model ? ` (${standing.model})` : ", without a model"}`,
            off: "ContextResearcher: disabled",
            model: `ContextResearcher: enabled (${context_researcherModel})`,
        }[researcher.kind],
    ].join("\n");

    io.note(summary, dryRun ? "Configuration (dry run — not written)" : "Configuration");
    // A list without the models of other plugins says nothing of a model that is not on it.
    const listed = { harness: "OpenCode", models: isNamed ? [] : allModels } as const;
    const end = (line: string) => endSetup(io, user.document, line, listed, proposed);

    if (dryRun) {
        end("Dry run complete — nothing was written.");
        return 0;
    }

    if (repairIncomplete) {
        end(
            "Setup finished with warnings — resolve the remaining conflicts, then restart OpenCode.",
        );
        return 1;
    }
    end("Written; restart OpenCode to apply the changes.");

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
