import "@eidnara/opencode/config/prune-config-leaf";
import { realpathSync, type Stats } from "node:fs";
import { basename } from "node:path";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
    homeFault,
    resolveEidnaraProjectConfigPath,
} from "@eidnara/opencode/config/config-paths";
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
} from "@eidnara/opencode/config/fold-authority";
import type { LoadOutcome } from "@eidnara/opencode/config/load-outcome";
import { takeNameWarnings } from "@eidnara/opencode/config/name-not-in-force";
import {
    constrainProjectMemorySwitches,
    constrainProjectTextCompression,
    constrainProjectThresholdOverrides,
    keepMemorySwitchOptOuts,
    type LoadedOffSources,
    loadBeside,
    loadedOffSources,
    type MemoryOptOutTier,
    memoryOptOutTier,
    optOutsBeside,
    PROJECT_TIER_IGNORED,
    stripUnsafeProjectConfigFields,
    whatCountsOfProject,
} from "@eidnara/opencode/config/project-security";
import {
    dropFailedEntries,
    ENTRY_DROPPED,
    pruneConfigLeaves,
} from "@eidnara/opencode/config/prune-config-leaf";
import {
    assertKnownConfigKeys,
    type ConfigKeySource,
    dropRemovedConfigKeys,
    type EidnaraConfig,
    EidnaraConfigSchema,
    keepPrincipal,
    lostPrincipal,
    parseEidnaraConfig,
    refuseUnusablePrincipal,
    shownFilePath,
    writesPrincipal,
} from "@eidnara/opencode/config/schema/eidnara";
import {
    describeRejectedKeyPath,
    redactConfigIssuePath,
    redactConfigValue,
} from "@eidnara/opencode/config/schema/issue-path";
import { takeUnreadTransientTools } from "@eidnara/opencode/config/transient-tools";
import {
    type SubstituteFailure,
    substituteConfigVariables,
} from "@eidnara/opencode/config/variable";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { isPrototypePollutionKey, parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { setOutputReserveConfig } from "@eidnara/opencode/shared/models-dev-cache";
import { type NamedPerson, namedPerson } from "@eidnara/opencode/shared/named-person";
import type { PromptSurfaceConfig } from "@eidnara/opencode/shared/prompt-surface";
import { setWindowOverlayPath } from "@eidnara/opencode/shared/window-geometry";

export type { LoadOutcome } from "@eidnara/opencode/config/load-outcome";

export interface LoadPiConfigOptions {
    cwd?: string;
    /** {@link LoadPiConfigResult.unreadUserFile} of the start of the run, where the start gave the run's routes no person: memory stays off where the file names one by now. */
    unreadAtStart?: string;
}

export interface LoadPiConfigResult {
    config: EidnaraConfig & LoadedOffSources;
    /** registrationPromptSurface contains USER-tier defaults and overrides before project routing merges. */
    registrationPromptSurface: PromptSurfaceConfig;
    /** Whether the user's file itself says no to the home directory as a project; `config` reads the same where the key is absent. */
    isHomeDeclined: boolean;
    /** The person that the user's file names. */
    person: NamedPerson | undefined;
    /** The user's file, where memory is off since it was not read and it gave no {@link person}. One that parses behind the replacement of its tokens alone counts as unread and can give one. */
    unreadUserFile?: string;
    warnings: string[];
    /**
     * What says that the user's list of transient tools cannot be read. `shown` is the loader's sentence, which
     * `warnings` holds behind `[user config] `, after {@link nameWarnings} alone. `stored` is that sentence for the status, whose text Pi's session
     * keeps: it names the file with no directory.
     */
    unreadTransientTools?: { shown: string; stored: string } | undefined;
    /** What {@link takeNameWarnings} says of a name that is not in force as it was meant; `warnings` holds each first, behind its prefix. */
    nameWarnings: string[];
    /** Whether results of any tool are withheld: the user's list of transient tools names one or cannot be read. */
    withholdsResults: boolean;
    loadedFromPaths: string[];
    admission: ConfigAdmission;
}

export interface LoadPiConfigResultDetailed extends LoadPiConfigResult {
    loadOutcome: LoadOutcome;
    sources: {
        userConfig: LoadOutcome;
        projectConfig: LoadOutcome;
    };
    /**
     * `substitutionFailures` records only `{env:}` and `{file:}` failures. A sensitive-path advisory
     * alone sets `loadOutcome` to `substitution-failure` and leaves this list empty.
     */
    substitutionFailures: Array<{
        keyPath: string;
        source: "user" | "project";
        message: string;
    }>;
    recoveredTopLevelKeys: string[];
}

interface LoadedConfigFile extends ConfigKeySource {
    scope: "user" | "project";
    config: Record<string, unknown>;
    warnings: string[];
    substitutionFailures: SubstituteFailure[];
    loadOutcome: LoadOutcome;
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

function loadConfigFile(path: string, scope: "user" | "project"): LoadedConfigFile | null {
    let read: ReturnType<typeof readTierFile> | undefined;
    try {
        // A FIFO without a writer would block a plain read; the regular-file reader rejects it and
        // a directory, so either becomes this file's load warning instead of a hang.
        read = readTierFile(path, scope);
        const { rawText, rejections: refusals } = read;
        checkNesting(rawText, 1);
        const screen = scope === "user" ? screenUserTier(rawText) : screenProjectTier(rawText);
        const substituted = substituteConfigVariables({
            text: screen.text,
            configPath: path,
            // Project configs cannot expand `{env:}` or `{file:}` tokens because they may expose secrets.
            // Project configs cannot expand `{env:}` or `{file:}` tokens because they may expose secrets.
            isProjectConfig: scope === "project",
        });
        // A token outside a string can bring containers with it.
        checkNesting(substituted.text);
        const rejectedKeyPaths: (string | number)[][] = [];
        const parsed = parseConfigJsonc<unknown>(substituted.text, {
            onRejectedKey: (keyPath) => rejectedKeyPaths.push([...keyPath]),
        });
        // Reject non-object roots because `removedKeyWarnings` and the raw merge index them by key.
        if (!isPlainObject(parsed)) {
            throw new Error(`config root must be a JSON object, got ${redactConfigValue(parsed)}`);
        }
        const config = parsed;
        if (scope === "user" && lostPrincipal(config.principal, substituted.failures, refusals))
            config.principal = null;
        const unsafeKeyWarnings = rejectedKeyPaths.map(
            (keyPath) =>
                `Ignored unsafe config key ${describeRejectedKeyPath(keyPath)} (security: prototype-pollution keys are not allowed).`,
        );
        return {
            path,
            writtenText: rawText,
            tokensSubstituted: scope === "user",
            unread: screen.unread,
            unreadBeside: screen.unread ? undefined : read.unreadBeside,
            opened: read.opened,
            isUnreadByDaemon: refusals.length > 0,
            scope,
            config,
            warnings: [...substituted.warnings, ...unsafeKeyWarnings, ...screen.warnings].map(
                (warning) => `${path}: ${warning}`,
            ),
            substitutionFailures: substituted.failures,
            authorityRejections: [
                ...refusals,
                ...screen.rejections,
                ...rejectedAuthorityKeys(rejectedKeyPaths),
            ].map((rejection) => `${path}: ${rejection}`),
            unreadTransientTools: takeUnreadTransientTools(
                scope,
                path,
                refusals.length === 0 ? rawText : undefined,
                config,
            ),
            // A sensitive-path advisory in `substituted.warnings` alone sets `loadOutcome` to `substitution-failure`.
            loadOutcome:
                rejectedKeyPaths.length > 0
                    ? "schema-recovery"
                    : substituted.warnings.length > 0
                      ? "substitution-failure"
                      : "ok",
        };
    } catch (error) {
        // A file that went between the look and the open is a missing one, as for the daemon.
        const beside = read ? null : loadBeside(path, (json) => loadConfigFile(json, scope));
        if (read === undefined && isMissingTier(error, path)) return beside;
        const failure = error instanceof Error ? error.message : String(error);
        const message = [...(read?.rejections ?? []), failure].join("; ");
        const warning = `${path}: failed to load config: ${message}; using defaults for this file.`;
        return {
            path,
            writtenText: "",
            tokensSubstituted: scope === "user",
            scope,
            config:
                scope === "user" && writesPrincipal(read?.rawText ?? "") ? { principal: null } : {},
            ...optOutsBeside(beside),
            unreadPath: path,
            isUnreadByDaemon: read?.rejections.length !== 0,
            opened: read?.opened,
            warnings: [warning],
            substitutionFailures: [],
            authorityRejections: [warning],
            unreadTransientTools: takeUnreadTransientTools(
                scope,
                path,
                read?.rejections.length === 0 ? read.rawText : undefined,
                {},
            ),
            loadOutcome:
                typeof (error as { code?: unknown }).code === "string"
                    ? "project-file-io-error"
                    : "project-file-parse-error",
        };
    }
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}

function defineOwnConfigValue(target: Record<string, unknown>, key: string, value: unknown): void {
    Object.defineProperty(target, key, {
        value,
        enumerable: true,
        configurable: true,
        writable: true,
    });
}

function mergeRawConfigs(
    base: Record<string, unknown>,
    override: Record<string, unknown>,
): Record<string, unknown> {
    const merged: Record<string, unknown> = {};
    for (const key of Object.keys(base)) {
        if (isPrototypePollutionKey(key)) continue;
        defineOwnConfigValue(merged, key, base[key]);
    }

    for (const key of Object.keys(override)) {
        if (isPrototypePollutionKey(key)) continue;
        const overrideValue = override[key];
        const baseValue = Object.hasOwn(base, key) ? base[key] : undefined;
        const mergedValue =
            isPlainObject(baseValue) && isPlainObject(overrideValue)
                ? mergeRawConfigs(baseValue, overrideValue)
                : overrideValue;
        defineOwnConfigValue(merged, key, mergedValue);
    }

    return merged;
}

/** Omitting keys absent from `userRaw` preserves per-leaf pruning during project-config recovery. */
function userTierFallbackFor(
    projectRaw: Record<string, unknown>,
    userRaw: Record<string, unknown>,
    trustedBaseConfig: EidnaraConfig,
): Map<string, unknown> {
    // SAFETY: the parsed user-tier config is a plain data object; it is read by top-level key name only.
    const trusted = trustedBaseConfig as unknown as Record<string, unknown>;
    const fallback = new Map<string, unknown>();
    for (const key of Object.keys(projectRaw)) {
        if (Object.hasOwn(userRaw, key)) fallback.set(key, trusted[key]);
    }
    return fallback;
}

interface ParsePiConfigOptions {
    recoveredTopLevelKeys?: string[];
    /** The tier `rawConfig` came from, named when an opt-out survives the all-defaults result. */
    tier?: MemoryOptOutTier["tier"];
    /** `merged` accompanies `rawConfig` when a sanitized project overlay extends the user tier. */
    merged?: {
        /** Recovery uses the mapped user-tier value when the overlay supplies an issue for the key. */
        userTierFallback: ReadonlyMap<string, unknown>;
        projectOverlay: Record<string, unknown>;
        /** The validated user tier, whose clone replaces the all-defaults result. */
        userTier: EidnaraConfig;
    };
    /** The file `rawConfig` came from; an unknown-key refusal names it and its key paths. */
    source?: ConfigKeySource;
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

/**
 * The overlay supplies an issue when it holds the deepest part of `path` present in `merged`: the
 * invalid leaf it wrote, or the entry whose required leaf is missing.
 */
function overlaySuppliesIssue(
    merged: Record<string, unknown>,
    overlay: Record<string, unknown>,
    path: readonly PropertyKey[],
): boolean {
    let depth = 0;
    let cursor: unknown = merged;
    for (const segment of path) {
        if (cursor === null || typeof cursor !== "object" || !Object.hasOwn(cursor, segment)) break;
        cursor = (cursor as Record<PropertyKey, unknown>)[segment];
        depth += 1;
    }
    return depth > 0 && hasOwnPath(overlay, path.slice(0, depth));
}

const OWNED_BY_USER = " in the user config";

function parsePiConfig(
    rawConfig: Record<string, unknown>,
    { recoveredTopLevelKeys = [], tier = "user", merged, source }: ParsePiConfigOptions = {},
): {
    config: EidnaraConfig;
    warnings: string[];
} {
    const preMigrationWarnings: string[] = dropRemovedConfigKeys(rawConfig);
    const parsed = assertKnownConfigKeys(rawConfig, source);
    if (source) refuseUnusablePrincipal(parsed, source);
    if (parsed.success) {
        return { config: parsed.data, warnings: preMigrationWarnings };
    }

    const defaults = EidnaraConfigSchema.parse({});
    const errorPaths = new Set<string>();
    // Validation retains full error paths for each top-level key.
    // Full error paths let recovery remove invalid nested leaves without deleting their containing block.
    const issuePathsByKey = new Map<string, PropertyKey[][]>();
    for (const issue of parsed.error.issues) {
        const topKey = issue.path[0];
        if (topKey !== undefined) {
            const key = String(topKey);
            errorPaths.add(key);
            const paths = issuePathsByKey.get(key) ?? [];
            paths.push([...issue.path]);
            issuePathsByKey.set(key, paths);
        }
    }

    const patched: Record<string, unknown> = { ...rawConfig };
    const warnings: string[] = [...preMigrationWarnings];

    for (const key of errorPaths) {
        recoveredTopLevelKeys.push(key);
        const issuePaths = issuePathsByKey.get(key) ?? [];
        const projectIssue =
            merged !== undefined &&
            issuePaths.some((path) => overlaySuppliesIssue(rawConfig, merged.projectOverlay, path));

        // When the project overlay supplies an issue for a key with a user-tier fallback,
        // recovery restores the user-tier value.
        if (projectIssue && merged.userTierFallback.has(key)) {
            const fallback = merged.userTierFallback.get(key);
            if (fallback === undefined) {
                delete patched[key];
            } else {
                patched[key] = fallback;
            }
            warnings.push(
                `"${key}": invalid value (${redactConfigValue(rawConfig[key])}) after merging the project config, keeping the user config's ${key} settings. Check the project's eidnara.jsonc.`,
            );
            continue;
        }

        // A `disable` of a wrong form may be meant as a no, so the agent goes. Any other wrong field takes its default below.
        if (
            key === "context_researcher" &&
            issuePaths.some((path) => path.length < 2 || path[1] === "disable")
        ) {
            delete patched[key];
            warnings.push(
                `"${key}": invalid agent configuration, ignoring. Check your eidnara.jsonc.`,
            );
            continue;
        }

        // For object-valued keys, recovery prunes only invalid nested leaves and keeps valid siblings.
        // Recovery keeps valid `memory` siblings when one nested field is invalid.
        // Recovery deletes the entire key only when the error is at that key or its value is not an object.
        const rawValue = rawConfig[key];
        const allNested =
            issuePaths.length > 0 &&
            issuePaths.every((p) => p.length >= 2) &&
            typeof rawValue === "object" &&
            rawValue !== null &&
            !Array.isArray(rawValue);
        if (allNested) {
            // Recovery prunes the deepest invalid leaf so valid siblings, such as `enabled: false`, remain.
            const pruned = pruneConfigLeaves(
                rawValue as Record<string, unknown>,
                issuePaths.map((p) => p.slice(1)),
            );
            const prunedLeaves: string[] = [];
            const removedPaths: PropertyKey[][] = [];
            let prunedBlock: Record<string, unknown> | undefined = pruned.block;
            for (const [index, removed] of pruned.removed.entries()) {
                if (removed) {
                    removedPaths.push(removed);
                    // The rendered leaf omits `key`, which the warning names separately.
                    prunedLeaves.push(
                        redactConfigIssuePath([key, ...removed])
                            .slice(1)
                            .join("."),
                    );
                    continue;
                }
                const relative = issuePaths[index]?.slice(1) ?? [];
                // An earlier prune already removed this leaf with its container.
                if (
                    removedPaths.some((prefix) =>
                        prefix.every((segment, at) => relative[at] === segment),
                    )
                ) {
                    continue;
                }
                // A missing required leaf has nothing to prune, so the whole block goes.
                prunedBlock = undefined;
                break;
            }
            if (prunedBlock !== undefined) {
                patched[key] = prunedBlock;
                const owner = merged !== undefined && !projectIssue ? OWNED_BY_USER : "";
                warnings.push(
                    `"${key}": invalid nested field(s) ${prunedLeaves.map((l) => `"${l}"`).join(", ")}${owner}, using defaults for those.`,
                );
                continue;
            }
        }

        delete patched[key];
        // SAFETY: `defaults` is the parsed schema object; indexing by a top-level key reads own data properties only.
        const defaultValue = (defaults as unknown as Record<string, unknown>)[key];
        warnings.push(
            `"${key}": invalid value (${redactConfigValue(rawConfig[key])}), using default ${JSON.stringify(defaultValue)}.`,
        );
    }

    let retryParsed = parseEidnaraConfig(patched);
    if (!retryParsed.success) {
        const rest = dropFailedEntries(patched, retryParsed.error.issues);
        warnings.push(...rest.keys.map((key) => `"${key}": ${ENTRY_DROPPED}`));
        retryParsed = parseEidnaraConfig(rest.patched);
    }
    if (retryParsed.success) {
        return { config: retryParsed.data, warnings };
    }

    if (merged !== undefined) {
        warnings.push(PROJECT_TIER_IGNORED);
        return { config: structuredClone(merged.userTier), warnings };
    }
    warnings.push("Config recovery failed, using all defaults.");
    warnings.push(...keepMemorySwitchOptOuts(defaults, [{ tier, raw: rawConfig }]));
    keepPrincipal(defaults, rawConfig);
    return { config: defaults, warnings };
}

export function loadPiConfig(opts: LoadPiConfigOptions = {}): LoadPiConfigResult {
    const {
        config,
        registrationPromptSurface,
        isHomeDeclined,
        person,
        unreadUserFile,
        warnings,
        unreadTransientTools,
        nameWarnings,
        withholdsResults,
        loadedFromPaths,
        admission,
    } = loadPiConfigDetailed(opts);
    return {
        config,
        registrationPromptSurface,
        isHomeDeclined,
        person,
        unreadUserFile,
        warnings,
        unreadTransientTools,
        nameWarnings,
        withholdsResults,
        loadedFromPaths,
        admission,
    };
}

function bindSubstitutionFailures(
    loaded: LoadedConfigFile,
): Array<{ keyPath: string; source: "user" | "project"; message: string }> {
    return loaded.substitutionFailures.map(({ message, path }) => ({
        keyPath: path === undefined ? "<unknown>" : redactConfigIssuePath(path).join("."),
        source: loaded.scope,
        message: `${loaded.path}: ${message}`,
    }));
}

function combinedOutcome(args: {
    sources: LoadPiConfigResultDetailed["sources"];
    recoveredTopLevelKeys: string[];
}): LoadOutcome {
    const sourceOutcomes = Object.values(args.sources);
    if (sourceOutcomes.includes("project-file-parse-error")) return "project-file-parse-error";
    if (sourceOutcomes.includes("project-file-io-error")) return "project-file-io-error";
    if (args.recoveredTopLevelKeys.length > 0 || sourceOutcomes.includes("schema-recovery")) {
        return "schema-recovery";
    }
    if (sourceOutcomes.includes("substitution-failure")) return "substitution-failure";
    return "ok";
}

export function loadPiConfigDetailed(opts: LoadPiConfigOptions = {}): LoadPiConfigResultDetailed {
    const cwd = opts.cwd ?? process.cwd();
    const loadedFiles: LoadedConfigFile[] = [];
    const warnings: string[] = [];

    const projectPath = findTierFile(eidnaraProjectConfigBasePath(cwd));
    if (projectPath) {
        const loaded = loadConfigFile(projectPath, "project");
        if (loaded) loadedFiles.push(whatCountsOfProject(loaded, loaded.loadOutcome));
    }

    // Without an absolute home from the environment there is no user tier to read. A link can go away or come while the path
    // is made, which then names the folded place, so a fault on either side of that counts.
    const before = homeFault();
    const userBasePath = eidnaraUserConfigBasePath();
    const fault = before ?? homeFault();
    const userPath = fault || !userBasePath ? undefined : findTierFile(userBasePath);
    if (userPath) {
        const loaded = loadConfigFile(userPath, "user");
        if (loaded) loadedFiles.push(loaded);
    }
    // As a file that could not be read. The refusal says the fault, and the tier's own warnings hold none, so that one line
    // says the fault. The line on tool results stands beside it, as for every file of the user that is not read.
    if (fault)
        loadedFiles.push({
            path: fault.file,
            writtenText: "",
            tokensSubstituted: true,
            scope: "user",
            config: {},
            warnings: [],
            substitutionFailures: [],
            authorityRejections: [fault.sentence],
            loadOutcome: "project-file-io-error",
            unreadTransientTools: takeUnreadTransientTools("user", fault.file, undefined, {}),
        });

    let rawConfig: Record<string, unknown> = {};
    const mergeFiles = [...loadedFiles].sort((a, b) => {
        if (a.scope === b.scope) return 0;
        return a.scope === "user" ? -1 : 1;
    });
    const optOutTiers = mergeFiles.map((file) =>
        memoryOptOutTier(file.scope, file, file.loadOutcome),
    );
    const userTier = optOutTiers.find(({ tier }) => tier === "user");
    const userLoaded = mergeFiles.find((f) => f.scope === "user");
    const userRaw = userLoaded?.config;
    // The start gave the run's routes no person, which is right for a file that names nobody.
    if (userTier && opts.unreadAtStart && userRaw?.principal !== undefined)
        Object.assign(userTier, { unread: true, unreadPath: opts.unreadAtStart });
    if (userLoaded) {
        warnings.push(
            ...dropRemovedConfigKeys(userLoaded.config).map(
                (warning) => `[user config] ${warning}`,
            ),
        );
    }
    // A cloned repository may delay compaction but must not lower thresholds enough to increase history_summarizer work for the user's account.
    const trustedBase = parsePiConfig(userRaw ?? {}, { source: userLoaded });
    const trustedBaseConfig = trustedBase.config;
    let merged: ParsePiConfigOptions["merged"];
    let projectRaw: Record<string, unknown> = {};

    for (const loaded of mergeFiles) {
        const prefix = loaded.scope === "user" ? "[user config]" : "[project config]";
        warnings.push(...loaded.warnings.map((warning) => `${prefix} ${warning}`));
        // Removed keys are dropped before the unknown-key gate so a stale file still loads.
        warnings.push(
            ...dropRemovedConfigKeys(loaded.config).map((warning) => `${prefix} ${warning}`),
        );

        if (loaded.scope === "project") {
            assertKnownConfigKeys(loaded.config, loaded);
            projectRaw = { ...loaded.config };
            for (const warning of stripUnsafeProjectConfigFields(projectRaw)) {
                warnings.push(`${prefix} ${warning}`);
            }
            for (const warning of [
                ...constrainProjectMemorySwitches({ projectRaw, trustedBaseConfig }),
                ...constrainProjectTextCompression({ projectRaw, trustedBaseConfig }),
            ]) {
                warnings.push(`${prefix} ${warning}`);
            }
            if (userRaw !== undefined) {
                merged = {
                    userTierFallback: userTierFallbackFor(projectRaw, userRaw, trustedBaseConfig),
                    projectOverlay: projectRaw,
                    userTier: trustedBaseConfig,
                };
            }
            rawConfig = mergeRawConfigs(rawConfig, projectRaw);
            for (const warning of constrainProjectThresholdOverrides({
                mergedRaw: rawConfig,
                projectRaw,
                trustedBaseConfig,
            })) {
                warnings.push(`${prefix} ${warning}`);
            }
        } else {
            rawConfig = mergeRawConfigs(rawConfig, loaded.config);
        }
    }

    const recoveredTopLevelKeys: string[] = [];
    const parsed = parsePiConfig(rawConfig, {
        recoveredTopLevelKeys,
        tier: userRaw === undefined ? "project" : "user",
        merged,
    });
    setOutputReserveConfig(parsed.config.output_reserve);
    setWindowOverlayPath(parsed.config.models?.window_overlay_path);
    // A project override can hide an invalid user field from the merged parse, which names one that it sees as the user's.
    const told = new Set(parsed.warnings.map((warning) => warning.replace(OWNED_BY_USER, "")));
    for (const warning of trustedBase.warnings) {
        if (!told.has(warning)) warnings.push(`[user config] ${warning}`);
    }
    warnings.push(...parsed.warnings.map((warning) => `[merged config] ${warning}`));
    const admission = admissionOf(loadedFiles);
    // First, since the start toast and the doctors show a few warnings alone.
    warnings.unshift(
        ...withdrawUnresolvedFoldAuthority(parsed.config, admission).map(
            (warning) => `[config] ${warning}`,
        ),
        ...keepMemorySwitchOptOuts(parsed.config, optOutTiers).map(
            (warning) => `[merged config] ${warning}`,
        ),
    );
    for (const { scope, unreadBeside } of loadedFiles)
        if (unreadBeside) warnings.unshift(`[${scope} config] ${unreadBeside}`);
    const onlyNoes = loadedFiles.find((loaded) => loaded.onlyNoes)?.onlyNoes;
    if (onlyNoes) warnings.unshift(`[project config] ${onlyNoes}`);
    const unread = userLoaded?.unreadTransientTools;
    const unreadFile = userLoaded?.unreadPath ?? userLoaded?.path ?? "";
    if (unread !== undefined) warnings.unshift(`[user config] ${unread}`);
    const person = userLoaded ? namedPerson(parsed.config.principal, userLoaded.path) : undefined;
    const projectLoaded = loadedFiles.find(({ scope }) => scope === "project");
    const userRead = userLoaded && { ...userLoaded, outcome: userLoaded.loadOutcome };
    const nameWarnings = takeNameWarnings(warnings, person, projectLoaded?.path, userRead);
    const substitutionFailures = loadedFiles.flatMap(bindSubstitutionFailures);
    const sources = {
        userConfig: userLoaded?.loadOutcome ?? ("ok" as LoadOutcome),
        projectConfig:
            loadedFiles.find((loaded) => loaded.scope === "project")?.loadOutcome ??
            ("ok" as LoadOutcome),
    };

    return {
        config: { ...parsed.config, ...loadedOffSources(optOutTiers) },
        registrationPromptSurface: trustedBaseConfig.prompt_surface,
        isHomeDeclined: userRaw?.allow_home_project === false,
        person,
        unreadUserFile:
            userTier?.unread && parsed.config.principal === undefined
                ? (userTier.unreadPath ?? userTier.path)
                : undefined,
        warnings,
        unreadTransientTools:
            unread === undefined
                ? undefined
                : { shown: unread, stored: unread.replace(unreadFile, basename(unreadFile)) },
        nameWarnings,
        withholdsResults: !!unread || !!parsed.config.retention?.transient_tools?.length,
        // No user's file was looked for under a fault.
        loadedFromPaths: loadedFiles.map(({ path }) => path).filter((path) => path !== fault?.file),
        loadOutcome: combinedOutcome({
            sources,
            recoveredTopLevelKeys,
        }),
        admission,
        sources,
        substitutionFailures,
        recoveredTopLevelKeys,
    };
}

/**
 * Names the project settings file in `directory` that Pi does not read, since it reads the one at the checkout's root, or
 * `undefined` where `directory` is that root or holds none, and where a link there leads to the file that Pi reads. As for
 * {@link findTierFile}, a path that cannot be looked at counts as a file. No file is opened.
 */
export function unreadProjectFileNotice(directory: string): string | undefined {
    const own = findTierFile(eidnaraProjectConfigBasePath(directory));
    if (own === undefined) return undefined;
    const root = resolveProjectRootDirectory(directory);
    const read = resolveEidnaraProjectConfigPath(root);
    const real = realpathSync.native;
    try {
        if (own === read || real(directory) === root || real(own) === real(read)) return undefined;
    } catch {
        // Also where the root holds no settings file: nothing shows then that `own` is the file that Pi reads.
    }
    return `${shownFilePath(own)} is not read: a Pi session takes a project's settings from ${shownFilePath(read)}. Put the setting there.`;
}

function admissionOf(loadedFiles: readonly LoadedConfigFile[]): ConfigAdmission {
    const rejections = loadedFiles.flatMap((loaded) => loaded.authorityRejections);
    return rejections.length === 0
        ? { status: "admitted" }
        : { status: "unresolved", reason: rejections.join("; ") };
}
