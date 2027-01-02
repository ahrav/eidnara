import type { Stats } from "node:fs";

import {
    physicalIdentityPath,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import { isPrototypePollutionKey, parseConfigJsonc } from "../shared/jsonc-parser";
import { setOutputReserveConfig } from "../shared/models-dev-cache";
import { type NamedPerson, namedPerson } from "../shared/named-person";
import type { PromptSurfaceConfig } from "../shared/prompt-surface";
import { isRecord } from "../shared/record-type-guard";
import { setWindowOverlayPath } from "../shared/window-geometry";
import { eidnaraProjectConfigBasePath, eidnaraUserConfigBasePath, homeFault } from "./config-paths";
import {
    type ConfigAdmission,
    checkNesting,
    findTierFile,
    isMissingTier,
    readTierFile,
    rejectedAuthorityKeys,
    screenProjectTier,
    screenUserTier,
    withdrawUnresolvedFoldAuthority,
    withoutAuthorityBlocks,
} from "./fold-authority";
import type { LoadOutcome } from "./load-outcome";
import { takeNameWarnings } from "./name-not-in-force";
import {
    constrainProjectMemorySwitches,
    constrainProjectTextCompression,
    constrainProjectThresholdOverrides,
    isOfAnother,
    keepMemorySwitchOptOuts,
    type LoadedOffSources,
    loadBeside,
    loadedOffSources,
    type MemoryOptOutTier,
    memoryOffSources,
    memoryOptOutTier,
    noesAlone,
    optOutsBeside,
    PROJECT_TIER_IGNORED,
    stripUnsafeProjectConfigFields,
    whatCountsOfProject,
} from "./project-security";
import { dropFailedEntries, ENTRY_DROPPED, pruneConfigLeaves } from "./prune-config-leaf";
import {
    assertKnownConfigKeys,
    type ConfigKeySource,
    dropRemovedConfigKeys,
    type EidnaraConfig,
    type EidnaraConfigParse,
    EidnaraConfigSchema,
    keepPrincipal,
    lostPrincipal,
    parseEidnaraConfig,
    RefusedConfigError,
    refuseUnusablePrincipal,
    shownFilePath,
    UnknownConfigKeyError,
    unknownConfigKeyGroups,
    writesPrincipal,
} from "./schema/eidnara";
import {
    describeRejectedKeyPath,
    redactConfigIssuePath,
    redactConfigValue,
} from "./schema/issue-path";
import { takeUnreadTransientTools } from "./transient-tools";
import { type SubstituteFailure, substituteConfigVariables } from "./variable";

export type { ConfigAdmission } from "./fold-authority";
export type { LoadOutcome } from "./load-outcome";

export interface EidnaraPluginConfig extends EidnaraConfig, LoadedOffSources {
    disabled_hooks?: string[];
    command?: Record<
        string,
        {
            template: string;
            description?: string;
            agent?: string;
            model?: string;
            subtask?: boolean;
        }
    >;
}

interface LoadedConfigFile {
    config: Record<string, unknown>;
    /** The loader prefixes {env:} and {file:} substitution warnings with the config path. */
    warnings: string[];
}

export interface LoadResultDetailed {
    config: EidnaraPluginConfig & { configWarnings?: string[] };
    /** The loader captures USER-tier defaults and overrides before merging project routing. */
    registrationPromptSurface: PromptSurfaceConfig;
    /** Whether the user's file itself says no to the home directory as a project; `config` reads the same where the key is absent. */
    isHomeDeclined: boolean;
    /** The person that the user's file names. */
    person: NamedPerson | undefined;
    /** Whether results of any tool are withheld: the user's list of transient tools names one or cannot be read. */
    withholdsResults: boolean;
    loadOutcome: LoadOutcome;
    admission: ConfigAdmission;
    sources: {
        userConfig: LoadOutcome;
        projectConfig: LoadOutcome;
    };
    substitutionFailures: Array<{ keyPath: string; source: "user" | "project"; message: string }>;
    recoveredTopLevelKeys: string[];
}

interface LoadedConfigFileDetailed extends LoadedConfigFile, ConfigKeySource {
    outcome: LoadOutcome;
    source: "user" | "project";
    /**
     * The `{env:}`/`{file:}` failures within `warnings`: tokens replaced with an empty string or left
     * unresolved. A rejected prototype-pollution key in the same file sets `outcome` to
     * `schema-recovery`, so `outcome` alone cannot identify these failures. Sensitive-path advisories
     * are warnings but not failures.
     */
    substitutionFailures: SubstituteFailure[];
    authorityRejections: string[];
    /** Whether the file is no JSONC as it is written, where `config` was read behind the replacement of its tokens. */
    unread?: boolean;
    /** The warning on the user's file where its list of transient tools cannot be read. */
    unreadTransientTools?: string;
    /** The file whose read failed, where `path` is that of the `eidnara.json` beside it. */
    unreadPath?: string;
    /** The one warning on a project's file of which the noes to memory alone count. */
    onlyNoes?: string;
    /** Whether the daemon cannot read the file, and so refuses it whoever could write it. */
    isUnreadByDaemon?: boolean;
    /** As in {@link MemoryOptOutTier}. */
    isCaptureMisread?: boolean;
    /** The status of the file that was read. */
    opened?: Stats;
    /** The line of {@link readTierFile} on the `eidnara.json` beside a file that gives an object as it is written. */
    unreadBeside?: string;
}

function failedLoad(
    configPath: string,
    source: "user" | "project",
    warning: string,
    outcome: LoadOutcome,
    writtenText?: string,
): LoadedConfigFileDetailed {
    return {
        path: configPath,
        writtenText: "",
        tokensSubstituted: source === "user",
        config: {},
        warnings: [warning],
        outcome,
        source,
        substitutionFailures: [],
        authorityRejections: [warning],
        isUnreadByDaemon: true,
        unreadTransientTools: takeUnreadTransientTools(source, configPath, writtenText, {}),
    };
}

function loadConfigFileDetailed(
    configPath: string,
    source: "user" | "project",
): LoadedConfigFileDetailed | null {
    let rawText: string;
    let refusals: string[];
    let unreadBeside: string | undefined;
    let opened: Stats | undefined;
    try {
        const read = readTierFile(configPath, source);
        ({ rawText, rejections: refusals, unreadBeside } = read);
        opened = read.opened;
    } catch (error) {
        const beside = loadBeside(configPath, (path) => loadConfigFileDetailed(path, source));
        if (isMissingTier(error, configPath)) return beside;
        const failed = failedLoad(
            configPath,
            source,
            `${configPath}: failed to read config: ${error instanceof Error ? error.message : String(error)}`,
            "project-file-io-error",
        );
        return { ...failed, ...optOutsBeside(beside), unreadPath: configPath };
    }
    const loaded = loadConfigTextDetailed(configPath, rawText, source, refusals, unreadBeside);
    return { ...loaded, opened };
}

function loadConfigTextDetailed(
    configPath: string,
    rawText: string,
    source: "user" | "project",
    refusals: readonly string[] = [],
    unreadBeside?: string,
): LoadedConfigFileDetailed {
    const readByTheDaemon = refusals.length === 0 ? rawText : undefined;
    try {
        checkNesting(rawText, 1);
        const screen = source === "user" ? screenUserTier(rawText) : screenProjectTier(rawText);
        const substituted = substituteConfigVariables({
            text: screen.text,
            configPath,
            isProjectConfig: source === "project",
        });
        // A token outside a string can bring containers with it.
        checkNesting(substituted.text);
        const rejectedKeyPaths: (string | number)[][] = [];
        const parsed: unknown = parseConfigJsonc(substituted.text, {
            onRejectedKey: (path) => rejectedKeyPaths.push([...path]),
        });
        // The generic parser returns whatever JSON value the file holds; a `null`, array, or scalar top level would throw inside `parsePluginConfig`, outside this try.
        if (!isRecord(parsed)) {
            throw new Error(
                `config top level must be a JSON object, got ${parsed === null ? "null" : Array.isArray(parsed) ? "array" : typeof parsed}`,
            );
        }
        const config: Record<string, unknown> = parsed;
        if (source === "user" && lostPrincipal(config.principal, substituted.failures, refusals))
            config.principal = null;
        const prefix = (warning: string) => `${configPath}: ${warning}`;
        const substitutionWarnings = substituted.warnings.map(prefix);
        const substitutionFailures = substituted.failures.map((failure) => ({
            ...failure,
            message: prefix(failure.message),
        }));
        const unsafeKeyWarnings = rejectedKeyPaths.map((path) =>
            prefix(
                `Ignored unsafe config key ${describeRejectedKeyPath(path)} (security: prototype-pollution keys are not allowed).`,
            ),
        );
        return {
            path: configPath,
            writtenText: rawText,
            tokensSubstituted: source === "user",
            unread: screen.unread,
            unreadBeside: screen.unread ? undefined : unreadBeside,
            isUnreadByDaemon: refusals.length > 0,
            config,
            warnings: [
                ...substitutionWarnings,
                ...unsafeKeyWarnings,
                ...screen.warnings.map(prefix),
            ],
            outcome:
                rejectedKeyPaths.length > 0
                    ? "schema-recovery"
                    : substitutionFailures.length > 0
                      ? "substitution-failure"
                      : "ok",
            source,
            substitutionFailures,
            authorityRejections: [
                ...refusals,
                ...screen.rejections,
                ...rejectedAuthorityKeys(rejectedKeyPaths),
            ].map(prefix),
            unreadTransientTools: takeUnreadTransientTools(
                source,
                configPath,
                readByTheDaemon,
                config,
            ),
        };
    } catch (error) {
        const failure = error instanceof Error ? error.message : String(error);
        const failed = failedLoad(
            configPath,
            source,
            `${configPath}: failed to load config: ${[...refusals, failure].join("; ")}`,
            "project-file-parse-error",
            readByTheDaemon,
        );
        if (source === "user" && writesPrincipal(rawText)) failed.config.principal = null;
        return { ...failed, writtenText: rawText, isUnreadByDaemon: refusals.length > 0 };
    }
}

/**
 * The loader merges raw JSON before Zod parsing so defaults do not become overrides.
 *
 * The merge recursively merges plain objects and atomically replaces arrays, primitives, and `null`.
 * The merge union-merges `disabled_hooks` so user and project configs can both contribute hook IDs.
 * element-wise.
 *
 * other's entries.
 */
function defineOwnConfigValue(target: Record<string, unknown>, key: string, value: unknown): void {
    Object.defineProperty(target, key, {
        value,
        enumerable: true,
        configurable: true,
        writable: true,
    });
}

function deepMergeRawConfig(
    base: Record<string, unknown>,
    override: Record<string, unknown>,
): Record<string, unknown> {
    const result: Record<string, unknown> = {};
    for (const key of Object.keys(base)) {
        if (isPrototypePollutionKey(key)) continue;
        defineOwnConfigValue(result, key, base[key]);
    }

    for (const key of Object.keys(override)) {
        if (isPrototypePollutionKey(key)) continue;
        const baseVal = Object.hasOwn(base, key) ? base[key] : undefined;
        const overrideVal = override[key];
        let mergedValue: unknown;
        if (
            baseVal !== null &&
            typeof baseVal === "object" &&
            !Array.isArray(baseVal) &&
            overrideVal !== null &&
            typeof overrideVal === "object" &&
            !Array.isArray(overrideVal)
        ) {
            mergedValue = deepMergeRawConfig(
                baseVal as Record<string, unknown>,
                overrideVal as Record<string, unknown>,
            );
        } else if (
            key === "disabled_hooks" &&
            Array.isArray(baseVal) &&
            Array.isArray(overrideVal)
        ) {
            mergedValue = [...new Set([...baseVal, ...overrideVal])];
        } else {
            mergedValue = overrideVal;
        }
        defineOwnConfigValue(result, key, mergedValue);
    }
    return result;
}

/** Records a top-level key changed by schema recovery and its triggering Zod issue paths. */
interface ConfigRecovery {
    key: string;
    issuePaths: readonly PropertyKey[][];
}

/** Supplies tier context to `parsePluginConfig` when schema recovery fails. */
interface RecoveryFallback {
    /** The tier `rawConfig` came from, named when an opt-out survives the all-defaults result. */
    tier: MemoryOptOutTier["tier"];
    /** The validated user tier of a merged parse, whose clone replaces the all-defaults result. */
    userTier?: EidnaraPluginConfig;
}

interface ParsePluginConfigOptions {
    /** `recoveries` collects schema recovery records for `rawConfig`. */
    recoveries?: ConfigRecovery[];
    /** `source` identifies the file containing `rawConfig` for unknown-key checks. */
    source?: ConfigKeySource | null;
    retryFailure?: RecoveryFallback;
}

function parsePluginConfig(
    rawConfig: Record<string, unknown>,
    { recoveries = [], source, retryFailure = { tier: "user" } }: ParsePluginConfigOptions = {},
): EidnaraPluginConfig & { configWarnings?: string[] } {
    const preMigrationWarnings: string[] = dropRemovedConfigKeys(rawConfig);
    const parsed = assertKnownConfigKeys(rawConfig, source ?? undefined);
    if (source) refuseUnusablePrincipal(parsed, source);
    return pluginConfigFromParse(rawConfig, parsed, recoveries, preMigrationWarnings, retryFailure);
}

/** `parsed` must come from the same `rawConfig`, and every key in `rawConfig` must be known to the schema. */
function pluginConfigFromParse(
    rawConfig: Record<string, unknown>,
    parsed: EidnaraConfigParse,
    recoveries: ConfigRecovery[],
    preMigrationWarnings: string[],
    retryFailure: RecoveryFallback,
): EidnaraPluginConfig & { configWarnings?: string[] } {
    const disabledHooks = Array.isArray(rawConfig.disabled_hooks)
        ? rawConfig.disabled_hooks.filter((value): value is string => typeof value === "string")
        : undefined;
    const command =
        typeof rawConfig.command === "object" && rawConfig.command !== null
            ? (rawConfig.command as EidnaraPluginConfig["command"])
            : undefined;

    if (parsed.success) {
        return {
            ...parsed.data,
            disabled_hooks: disabledHooks,
            command,
            ...(preMigrationWarnings.length > 0 ? { configWarnings: preMigrationWarnings } : {}),
        };
    }

    const defaults = EidnaraConfigSchema.parse({});
    const warnings: string[] = [];

    const errorPaths = new Set<string>();
    // The validator excludes generic Zod messages so warnings retain actionable validation reasons.
    // The loader surfaces custom Zod messages as config warnings.
    const customMessagesByKey = new Map<string, string>();
    // `issuePathsByKey` lets recovery prune invalid nested leaves without deleting their parent blocks.
    const issuePathsByKey = new Map<string, PropertyKey[][]>();
    const GENERIC_ZOD_PREFIXES = ["Too big", "Too small", "Invalid input", "Invalid", "Expected"];
    for (const issue of parsed.error.issues) {
        const topKey = issue.path[0];
        if (topKey !== undefined) {
            const key = String(topKey);
            errorPaths.add(key);
            const paths = issuePathsByKey.get(key) ?? [];
            paths.push([...issue.path]);
            issuePathsByKey.set(key, paths);
            const msg = issue.message;
            if (msg && !GENERIC_ZOD_PREFIXES.some((p) => msg.startsWith(p))) {
                if (!customMessagesByKey.has(key)) {
                    customMessagesByKey.set(key, msg);
                }
            }
        }
    }

    const patched: Record<string, unknown> = { ...rawConfig };
    for (const key of errorPaths) {
        const issuePaths = issuePathsByKey.get(key) ?? [];
        recoveries.push({ key, issuePaths });

        // Recovery prunes invalid nested leaves from object-valued keys and preserves valid siblings.
        // Preserving valid siblings retains `memory.auto_search` and `memory.git_commit_indexing` settings.
        // For `history_summarizer` and `context_researcher`, pruning the invalid leaf keeps the user's `disable` and `model`;
        // discarding the whole block would let a project reset them by supplying one invalid leaf.
        // The recovery code deletes the whole key when the issue targets that key or its value is not a prunable object.
        const rawValue = rawConfig[key];
        const allNested =
            issuePaths.length > 0 &&
            issuePaths.every((p) => p.length >= 2) &&
            typeof rawValue === "object" &&
            rawValue !== null &&
            !Array.isArray(rawValue);
        if (allNested) {
            // `p` is the full Zod issue path; recovery removes its deepest invalid leaf.
            // For `memory.git_commit_indexing.since_days`, recovery removes only `since_days`
            // and preserves sibling fields such as `enabled: false`.
            const pruned = pruneConfigLeaves(
                rawValue as Record<string, unknown>,
                issuePaths.map((p) => p.slice(1)),
            );
            // The rendered leaf omits `key`, which the warning names separately.
            const prunedLeaves = pruned.removed.flatMap((removed) =>
                removed === null
                    ? []
                    : [
                          redactConfigIssuePath([key, ...removed])
                              .slice(1)
                              .join("."),
                      ],
            );
            // A context_researcher whose `disable` has a wrong form stays off, as in Pi, whose loader drops its whole block. A history_summarizer with one leaves the configuration unresolved, and the daemon asks no model of its chain.
            const staysOff =
                key === "context_researcher" &&
                pruned.removed.some((path) => path?.length === 1 && path[0] === "disable");
            patched[key] = staysOff ? { ...pruned.block, disable: true } : pruned.block;
            // A field that is missing leaves nothing to prune; the parse below says what goes for it.
            if (prunedLeaves.length === 0) continue;
            const reason = customMessagesByKey.get(key);
            warnings.push(
                `"${key}": invalid nested field(s) ${prunedLeaves.map((l) => `"${l}"`).join(", ")}, using defaults for those.${staysOff ? " The agent stays off: its disable counts as true." : ""}${reason ? ` ${reason}` : ""}`,
            );
            continue;
        }

        delete patched[key];
        // Optional blocks such as `history_summarizer` have no default and are omitted after validation fails.
        // SAFETY: `defaults` is the parsed schema object; indexing it by a top-level key name only reads own data properties.
        const defaultVal = (defaults as unknown as Record<string, unknown>)[key];
        const reason = customMessagesByKey.get(key);
        const fallback =
            defaultVal === undefined
                ? "omitting it"
                : `using default ${JSON.stringify(defaultVal)}`;
        warnings.push(
            `"${key}": invalid value (${redactConfigValue(rawConfig[key])}), ${fallback}.${reason ? ` ${reason}` : ""}`,
        );
    }

    let retryParsed = parseEidnaraConfig(patched);
    if (!retryParsed.success) {
        const rest = dropFailedEntries(patched, retryParsed.error.issues);
        warnings.push(...rest.keys.map((key) => `"${key}": ${ENTRY_DROPPED}`));
        retryParsed = parseEidnaraConfig(rest.patched);
    }
    if (retryParsed.success) {
        return {
            ...retryParsed.data,
            disabled_hooks: disabledHooks,
            configWarnings: [...preMigrationWarnings, ...warnings],
        };
    }

    if (retryFailure.userTier !== undefined) {
        warnings.push(PROJECT_TIER_IGNORED);
        return {
            ...structuredClone(retryFailure.userTier),
            configWarnings: [...preMigrationWarnings, ...warnings],
        };
    }
    warnings.push("Config recovery failed, using all defaults.");
    warnings.push(
        ...keepMemorySwitchOptOuts(defaults, [{ tier: retryFailure.tier, raw: rawConfig }]),
    );
    keepPrincipal(defaults, rawConfig);
    return {
        ...defaults,
        disabled_hooks: disabledHooks,
        configWarnings: [...preMigrationWarnings, ...warnings],
    };
}

export function loadPluginConfig(
    directory: string,
): EidnaraPluginConfig & { configWarnings?: string[] } {
    return loadPluginConfigDetailed(directory).config;
}

function bindSubstitutionFailures(
    loaded: LoadedConfigFileDetailed | null,
): Array<{ keyPath: string; source: "user" | "project"; message: string }> {
    if (!loaded) return [];
    // `redactConfigIssuePath` withholds a substituted object key, which can carry a secret.
    return loaded.substitutionFailures.map(({ message, path }) => ({
        keyPath: path === undefined ? "<unknown>" : redactConfigIssuePath(path).join("."),
        source: loaded.source,
        message,
    }));
}

function withSchemaRecovery(outcome: LoadOutcome, recovered: boolean): LoadOutcome {
    if (!recovered) return outcome;
    return outcome === "ok" || outcome === "substitution-failure" ? "schema-recovery" : outcome;
}

function hasOwnPath(value: unknown, path: readonly PropertyKey[]): boolean {
    let cursor: unknown = value;
    for (const segment of path) {
        if (cursor === null || typeof cursor !== "object" || !Object.hasOwn(cursor, segment)) {
            return false;
        }
        cursor = (cursor as Record<PropertyKey, unknown>)[segment];
    }
    return true;
}

/** The raw merge takes the project's leaf wherever the project supplies one, so that leaf's issue is the project's. */
function projectCausedRecovery(
    recoveries: readonly ConfigRecovery[],
    projectRaw: Record<string, unknown>,
): boolean {
    return recoveries.some((recovery) =>
        recovery.issuePaths.some((path) => hasOwnPath(projectRaw, path)),
    );
}

function combinedOutcome(args: {
    sources: LoadResultDetailed["sources"];
    substitutionFailures: LoadResultDetailed["substitutionFailures"];
    recoveredTopLevelKeys: string[];
}): LoadOutcome {
    const sourceOutcomes = Object.values(args.sources);
    if (sourceOutcomes.includes("project-file-parse-error")) return "project-file-parse-error";
    if (sourceOutcomes.includes("project-file-io-error")) return "project-file-io-error";
    // A rejected prototype-pollution key never reaches Zod, so it appears only as a source outcome, not in `recoveredTopLevelKeys`.
    if (sourceOutcomes.includes("schema-recovery") || args.recoveredTopLevelKeys.length > 0) {
        return "schema-recovery";
    }
    if (args.substitutionFailures.length > 0) return "substitution-failure";
    return "ok";
}

export function loadPluginConfigDetailed(directory: string, folder?: string): LoadResultDetailed {
    const loaded = inspectPluginConfig(directory, folder);
    setOutputReserveConfig(loaded.config.output_reserve);
    setWindowOverlayPath(loaded.config.models?.window_overlay_path);
    return loaded;
}

/**
 * Whose file a session in `directory` takes for the project's: that of the checkout's root, the nearest directory above
 * with any `.git` entry. Another user can make one where both can write, so {@link whatCountsOfProject} says how far the
 * file there counts.
 */
export function sessionConfigRoot(directory: string): string {
    return resolveProjectRootDirectory(directory);
}

/**
 * The file of `directory` that is not the one at the checkout's `root`. The files are compared by the physical path of
 * their directory, since a link can lead to the root's. A `.eidnara` that has none is the entry of its own directory, so
 * one that leads nowhere below a root that holds none is still the session's own.
 */
export function sessionOwnFile(directory: string, root: string): string | undefined {
    const [own, roots] = [directory, root].map(
        (dir) => physicalIdentityPath(`${dir}/.eidnara`) ?? `${physicalIdentityPath(dir)}/.eidnara`,
    );
    return own === roots ? undefined : findTierFile(eidnaraProjectConfigBasePath(directory));
}

/**
 * What OpenCode's server and TUI load for a session in `directory`. The project's tier is that of the checkout's root, as
 * in Pi and as the memory tools bind it. The daemon's routes for the session's folds, memory block and capture bind
 * `directory` itself where it is in use as a project of its own, so a file there that is not the root's still counts for
 * them then. The first warning names it, and where it is refused the plugin withdraws its fold authority, as the daemon
 * does on such a route. The next names an unread `eidnara.json` beside it. Below a root of another account's the plugin
 * takes what {@link noesAlone} lists of the file as well, and nothing else of it.
 */
export function loadSessionConfigDetailed(directory: string): LoadResultDetailed {
    const root = sessionConfigRoot(directory);
    const left = sessionOwnFile(directory, root);
    const loaded = loadPluginConfigDetailed(root, directory);
    // The root's own file can be the user's alone below `directory` and not below `root`, behind a link to its `.eidnara`.
    const isFolder = physicalIdentityPath(directory) !== root;
    if (isFolder && left === undefined && loaded.admission.status === "admitted") {
        loaded.admission = loadProjectTierAdmission(directory);
        const refused = withdrawUnresolvedFoldAuthority(loaded.config, loaded.admission);
        if (refused.length > 0)
            loaded.config.configWarnings = [
                ...refused.map((w) => `[config] ${w}`),
                ...(loaded.config.configWarnings ?? []),
            ];
    }
    if (left !== undefined) {
        const warning = `[config] ${shownFilePath(left)} is not the project's file: the plugin goes by the checkout's root, ${shownFilePath(root)}. Where the folder keeps a memory of its own, or this file turns memory or capture off, Eidnara's daemon still goes by this one, and by what the root's turns off, for the folds, the memory block, the capture and the review of a session that starts there. While the daemon would refuse the file, no new session there takes Eidnara's folding.`;
        const admission = loadProjectTierAdmission(directory);
        const unreadBeside = loadConfigFileDetailed(left, "project")?.unreadBeside;
        if (loaded.admission.status === "admitted") loaded.admission = admission;
        const refused = withdrawUnresolvedFoldAuthority(loaded.config, admission);
        loaded.config.configWarnings = [
            warning,
            ...(unreadBeside ? [`[config] ${unreadBeside}`] : []),
            ...refused.map((w) => `[config] ${w}`),
            ...(loaded.config.configWarnings ?? []),
        ];
    }
    return loaded;
}

/** Whether the plugin refuses the file at the checkout's root or, where that holds, the daemon the one of `directory`. */
export function loadSessionAdmission(directory: string): ConfigAdmission {
    const admission = loadProjectTierAdmission(sessionConfigRoot(directory));
    return admission.status === "unresolved" ? admission : loadProjectTierAdmission(directory);
}

/**
 * The user's tier, `null` where there is none. A home with a {@link homeFault} gives that of a file that could not be
 * read. Its refusal says the fault, and its own warnings hold none, so that one line says the fault. The line on tool
 * results stands beside it, as for every file of the user that is not read.
 */
function loadUserTier(): LoadedConfigFileDetailed | null {
    // Without an absolute home from the environment there is no user tier to read. A link can go away or come while the path
    // is made, which then names the folded place, so a fault on either side of that counts.
    const before = homeFault();
    const base = eidnaraUserConfigBasePath();
    const fault = before ?? homeFault();
    if (fault) {
        const { file, sentence } = fault;
        return { ...failedLoad(file, "user", sentence, "project-file-io-error"), warnings: [] };
    }
    const path = base === undefined ? undefined : findTierFile(base);
    return path === undefined ? null : loadConfigFileDetailed(path, "user");
}

/** What counts of the project's file at `path`, by default that of `directory`, and `null` where there is none. */
function loadProjectTier(
    directory: string,
    path = findTierFile(eidnaraProjectConfigBasePath(directory)),
): LoadedConfigFileDetailed | null {
    const loaded = path === undefined ? null : loadConfigFileDetailed(path, "project");
    return loaded && whatCountsOfProject(loaded, loaded.outcome);
}

/**
 * Whether the project's file of `directory` says no to memory or to capture, in any form that the daemon takes for one, or
 * gives no object, or none that the daemon reads. It throws for a key that no schema holds in a file of the user's alone, since such a key can be a
 * misspelled no. In a file that others can write, a key counts as a no where the daemon takes it for one.
 */
export function projectFileSaysNo(directory: string): boolean {
    const loaded = loadProjectTier(directory);
    if (loaded === null) return false;
    dropRemovedConfigKeys(loaded.config);
    assertKnownConfigKeys(loaded.config, loaded);
    const noes = [noesAlone(loaded, loaded.outcome)];
    const isOff = memoryOffSources(noes) ?? memoryOffSources(noes, "auto_capture");
    const { isUnreadByDaemon, config } = loaded;
    return !!(isUnreadByDaemon || isOff) || ("enabled" in config && config.enabled !== true);
}

/**
 * `folder` is that of a session below `directory`, a checkout's root. Where another account owns that root, what
 * {@link noesAlone} lists of the folder's own file counts, and nothing else of it. One of the user's alone stops the start over a key that no
 * schema holds, as the project's does.
 */
export function inspectPluginConfig(directory: string, folder?: string): LoadResultDetailed {
    const userLoaded = loadUserTier();
    const projectLoaded = loadProjectTier(directory);
    const ownFile = folder && isOfAnother(directory) && sessionOwnFile(folder, directory);
    const session = ownFile ? loadProjectTier(folder, ownFile) : null;
    if (session) {
        dropRemovedConfigKeys(session.config);
        assertKnownConfigKeys(session.config, session);
    }
    const sessionNoes = session ? [noesAlone(session, session.outcome)] : [];
    const optOutTiers = [...[userLoaded, projectLoaded].flatMap(optOutTierOf), ...sessionNoes];

    const allWarnings: string[] = [];
    let mergedRaw: Record<string, unknown> = {};
    const userRecoveries: ConfigRecovery[] = [];
    if (userLoaded) {
        allWarnings.push(
            ...dropRemovedConfigKeys(userLoaded.config).map((w) => `[user config] ${w}`),
        );
    }
    const trustedBaseConfig = parsePluginConfig(userLoaded?.config ?? {}, {
        recoveries: userRecoveries,
        source: userLoaded,
    });

    if (userLoaded) {
        allWarnings.push(...userLoaded.warnings.map((w) => `[user config] ${w}`));
        mergedRaw = deepMergeRawConfig(mergedRaw, userLoaded.config);
    }

    let projectRaw: Record<string, unknown> = {};
    let projectSanitized = false;
    if (projectLoaded) {
        allWarnings.push(...projectLoaded.warnings.map((w) => `[project config] ${w}`));
        allWarnings.push();
        allWarnings.push(
            ...dropRemovedConfigKeys(projectLoaded.config).map((w) => `[project config] ${w}`),
        );
        assertKnownConfigKeys(projectLoaded.config, projectLoaded);
        projectRaw = { ...projectLoaded.config };
        // Every sanitizer warning marks a project value the loader did not accept as written.
        const stripWarnings = stripUnsafeProjectConfigFields(projectRaw);
        const switchWarnings = [
            ...constrainProjectMemorySwitches({ projectRaw, trustedBaseConfig }),
            ...constrainProjectTextCompression({ projectRaw, trustedBaseConfig }),
        ];
        mergedRaw = deepMergeRawConfig(mergedRaw, projectRaw);
        const thresholdWarnings = constrainProjectThresholdOverrides({
            mergedRaw,
            projectRaw,
            trustedBaseConfig,
        });
        const sanitizerWarnings = [...stripWarnings, ...switchWarnings, ...thresholdWarnings];
        projectSanitized = sanitizerWarnings.length > 0;
        for (const warning of sanitizerWarnings) {
            allWarnings.push(`[project config] ${warning}`);
        }
    }

    // Merged as well, or `keepMemorySwitchOptOuts` tells of a recovery that there was not.
    for (const { raw } of sessionNoes) {
        // A length counts where it is higher than what the files ahead of this one leave.
        const trustedBaseConfig = parsePluginConfig(mergedRaw);
        const ignored = constrainProjectTextCompression({ projectRaw: raw, trustedBaseConfig });
        // Last, since the doctor prints four, and the folder's file has a line of its own ahead of them.
        const told = [...(session?.onlyNoes ? [session.onlyNoes] : []), ...ignored];
        allWarnings.push(...told.map((w) => `[project config] ${w}`));
        mergedRaw = deepMergeRawConfig(mergedRaw, raw);
    }

    const mergedRecoveries: ConfigRecovery[] = [];
    // When both tiers load and merged config recovery fails, `parsePluginConfig` falls back to `trustedBaseConfig`.
    const config = parsePluginConfig(mergedRaw, {
        recoveries: mergedRecoveries,
        retryFailure: {
            tier: userLoaded ? "user" : "project",
            userTier: userLoaded && projectLoaded ? trustedBaseConfig : undefined,
        },
    });
    if (userLoaded && projectLoaded) {
        // A project override can hide an invalid user field from the merged parse.
        // The user-tier warning is kept unless the merged parse emitted the same warning.
        const mergedWarnings = new Set(config.configWarnings ?? []);
        for (const warning of trustedBaseConfig.configWarnings ?? []) {
            if (!mergedWarnings.has(warning)) allWarnings.push(`[user config] ${warning}`);
        }
    }
    if (config.configWarnings?.length) {
        allWarnings.push(
            ...config.configWarnings.map((w) => {
                if (userLoaded && projectLoaded) return `[config] ${w}`;
                if (userLoaded) return `[user config] ${w}`;
                return `[project config] ${w}`;
            }),
        );
    }
    Object.assign(config, loadedOffSources(optOutTiers));

    const admission = admissionOf(userLoaded, projectLoaded);
    // First, since the start toast and the doctors show a few warnings alone.
    const settled = [
        ...withdrawUnresolvedFoldAuthority(config, admission),
        ...keepMemorySwitchOptOuts(config, optOutTiers),
    ];
    allWarnings.unshift(...settled.map((w) => `[config] ${w}`));
    for (const file of [projectLoaded, userLoaded])
        if (file?.unreadBeside) allWarnings.unshift(`[${file.source} config] ${file.unreadBeside}`);
    if (projectLoaded?.onlyNoes) allWarnings.unshift(`[project config] ${projectLoaded.onlyNoes}`);
    const unread = userLoaded?.unreadTransientTools;
    if (unread !== undefined) allWarnings.unshift(`[user config] ${unread}`);
    const person = userLoaded ? namedPerson(config.principal, userLoaded.path) : undefined;
    takeNameWarnings(allWarnings, person, projectLoaded?.path, userLoaded);

    if (allWarnings.length > 0) {
        config.configWarnings = allWarnings;
    } else if ("configWarnings" in config) {
        config.configWarnings = undefined;
    }

    const substitutionFailures = [
        ...bindSubstitutionFailures(userLoaded),
        ...bindSubstitutionFailures(projectLoaded),
    ];
    const sources: LoadResultDetailed["sources"] = {
        userConfig: userLoaded
            ? withSchemaRecovery(userLoaded.outcome, userRecoveries.length > 0)
            : "ok",
        projectConfig: projectLoaded
            ? withSchemaRecovery(
                  projectLoaded.outcome,
                  projectSanitized || projectCausedRecovery(mergedRecoveries, projectRaw),
              )
            : "ok",
    };
    const recoveredTopLevelKeys = [
        ...new Set([...userRecoveries, ...mergedRecoveries].map((recovery) => recovery.key)),
    ];

    return {
        config,
        registrationPromptSurface: trustedBaseConfig.prompt_surface,
        isHomeDeclined: userLoaded?.config.allow_home_project === false,
        person,
        withholdsResults: !!unread || !!config.retention?.transient_tools?.length,
        loadOutcome: combinedOutcome({ sources, substitutionFailures, recoveredTopLevelKeys }),
        admission,
        sources,
        substitutionFailures,
        recoveredTopLevelKeys,
    };
}

function optOutTierOf(loaded: LoadedConfigFileDetailed | null): MemoryOptOutTier[] {
    return loaded === null ? [] : [memoryOptOutTier(loaded.source, loaded, loaded.outcome)];
}

function admissionOf(...loaded: (LoadedConfigFileDetailed | null)[]): ConfigAdmission {
    const rejections = loaded.flatMap((file) => file?.authorityRejections ?? []);
    return rejections.length === 0
        ? { status: "admitted" }
        : { status: "unresolved", reason: rejections.join("; ") };
}

/**
 * A refused tier contributes its settings outside the authority blocks once its unknown keys are
 * pruned. If the eighth parse reports unknown keys, the tier contributes defaults.
 */
function parseRefusedTier(
    written: Record<string, unknown>,
): EidnaraPluginConfig & { configWarnings?: string[] } {
    let retained = withoutAuthorityBlocks(written);
    for (let round = 0; round < 8; round++) {
        const parsed = parseEidnaraConfig(retained);
        const unknown = unknownConfigKeyGroups(parsed);
        if (unknown.length === 0) {
            return pluginConfigFromParse(retained, parsed, [], [], { tier: "user" });
        }
        retained = pruneConfigLeaves(
            retained,
            unknown.flatMap(({ parentPath, keys }) => keys.map((key) => [...parentPath, key])),
        ).block;
    }
    return parsePluginConfig({});
}

export interface UserTierLoad {
    config: EidnaraPluginConfig & { configWarnings?: string[] };
    admission: ConfigAdmission;
    /**
     * The name that the file gives, and `null` where it names nobody. `undefined` where there is no file, where it gives no
     * object, and where no harness would start with it: for a key that it does not know, or a name that no route takes.
     */
    principal?: string | null | undefined;
    /** Whether the name can become another one while the file stands as it is: it holds a token, or it could not be read. */
    isFleeting?: boolean;
}

export function loadUserTierConfigDetailed(configPath: string | undefined): UserTierLoad {
    return parseUserTier(
        configPath === undefined ? null : loadConfigFileDetailed(configPath, "user"),
    );
}

/** Runs `text` through the user-tier pipeline as if it were the file at `configPath`. */
export function loadUserTierConfigText(configPath: string, text: string): UserTierLoad {
    return parseUserTier(loadConfigTextDetailed(configPath, text, "user"));
}

/** Why the user's file is refused as it stands now, where a key that the schema does not know is the reason. */
export function unknownUserKeyRefusal(): string | undefined {
    const loaded = loadUserTier();
    if (loaded === null) return undefined;
    try {
        dropRemovedConfigKeys(loaded.config);
        assertKnownConfigKeys(loaded.config, loaded);
    } catch (error) {
        if (error instanceof UnknownConfigKeyError) return error.message;
    }
    return undefined;
}

/**
 * The project tier's verdict alone. An unknown key leaves it unresolved with the refusal message as the reason, but in a
 * file that another account can write, which {@link whatCountsOfProject} has judged.
 */
export function loadProjectTierAdmission(directory: string): ConfigAdmission {
    const path = findTierFile(eidnaraProjectConfigBasePath(directory));
    if (path === undefined) return { status: "admitted" };
    const loaded = loadProjectTier(directory, path);
    try {
        if (loaded) {
            dropRemovedConfigKeys(loaded.config);
            assertKnownConfigKeys(loaded.config, loaded);
        }
    } catch (error) {
        return {
            status: "unresolved",
            reason:
                error instanceof RefusedConfigError
                    ? error.message
                    : `${shownFilePath(path)}: ${error instanceof Error ? error.message : String(error)}`,
        };
    }
    return admissionOf(loaded);
}

function parseUserTier(loaded: LoadedConfigFileDetailed | null): UserTierLoad {
    let config: EidnaraPluginConfig & { configWarnings?: string[] };
    let admission: ConfigAdmission;
    const optOutTiers = optOutTierOf(loaded);
    let principal: string | null | undefined;
    try {
        config = parsePluginConfig(loaded?.config ?? {}, { source: loaded });
        admission = admissionOf(loaded);
        if (loaded && !loaded.outcome.startsWith("project-file-"))
            principal = config.principal ?? null;
    } catch (error) {
        config = parseRefusedTier(loaded?.config ?? {});
        admission = {
            status: "unresolved",
            reason: error instanceof Error ? error.message : String(error),
        };
    }
    const added = [
        ...withdrawUnresolvedFoldAuthority(config, admission),
        ...keepMemorySwitchOptOuts(config, optOutTiers),
    ];
    if (added.length > 0) config.configWarnings = [...(config.configWarnings ?? []), ...added];
    const isFleeting =
        loaded?.outcome === "project-file-io-error" ||
        /\{(?:env|file):/.test(loaded?.writtenText ?? "");
    return { config, admission, principal, isFleeting };
}
