import "@eidnara/opencode/config/prune-config-leaf";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
} from "@eidnara/opencode/config/config-paths";
import {
    type ConfigAdmission,
    findTierFile,
    readTierFile,
    rejectedAuthorityKeys,
    screenUserTier,
    withdrawUnresolvedFoldAuthority,
} from "@eidnara/opencode/config/fold-authority";
import type { LoadOutcome } from "@eidnara/opencode/config/load-outcome";
import {
    constrainProjectMemorySwitches,
    constrainProjectThresholdOverrides,
    keepMemorySwitchOptOuts,
    type MemoryOptOutTier,
    PROJECT_TIER_IGNORED,
    stripUnsafeProjectConfigFields,
} from "@eidnara/opencode/config/project-security";
import { pruneConfigLeaves } from "@eidnara/opencode/config/prune-config-leaf";
import {
    assertKnownConfigKeys,
    type ConfigKeySource,
    dropRemovedConfigKeys,
    type EidnaraConfig,
    EidnaraConfigSchema,
    parseEidnaraConfig,
} from "@eidnara/opencode/config/schema/eidnara";
import { redactConfigIssuePath } from "@eidnara/opencode/config/schema/issue-path";
import { substituteConfigVariables } from "@eidnara/opencode/config/variable";
import { isPrototypePollutionKey, parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { setOutputReserveConfig } from "@eidnara/opencode/shared/models-dev-cache";
import type { PromptSurfaceConfig } from "@eidnara/opencode/shared/prompt-surface";
import { setWindowOverlayPath } from "@eidnara/opencode/shared/window-geometry";

export type { LoadOutcome } from "@eidnara/opencode/config/load-outcome";

export interface LoadPiConfigOptions {
    cwd?: string;
}

export interface LoadPiConfigResult {
    config: EidnaraConfig;
    /** registrationPromptSurface contains USER-tier defaults and overrides before project routing merges. */
    registrationPromptSurface: PromptSurfaceConfig;
    warnings: string[];
    loadedFromPaths: string[];
    admission: ConfigAdmission;
}

export interface LoadPiConfigResultDetailed extends LoadPiConfigResult {
    loadOutcome: LoadOutcome;
    sources: {
        userConfig: LoadOutcome;
        projectConfig: LoadOutcome;
    };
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
    loadOutcome: LoadOutcome;
    authorityRejections: string[];
}

function loadConfigFile(path: string, scope: "user" | "project"): LoadedConfigFile | null {
    let read: ReturnType<typeof readTierFile> | undefined;
    try {
        // A FIFO without a writer would block a plain read; the regular-file reader rejects it and
        // a directory, so either becomes this file's load warning instead of a hang.
        read = readTierFile(path, scope);
        const { rawText, rejections: refusals } = read;
        const screen =
            scope === "user"
                ? screenUserTier(rawText)
                : { text: rawText, rejections: [], warnings: [] };
        const substituted = substituteConfigVariables({
            text: screen.text,
            configPath: path,
            // Project configs cannot expand `{env:}` or `{file:}` tokens because they may expose secrets.
            // Project configs cannot expand `{env:}` or `{file:}` tokens because they may expose secrets.
            isProjectConfig: scope === "project",
        });
        const rejectedKeyPaths: (string | number)[][] = [];
        const parsed = parseConfigJsonc<unknown>(substituted.text, {
            onRejectedKey: (keyPath) => rejectedKeyPaths.push([...keyPath]),
        });
        // Reject non-object roots because `removedKeyWarnings` and the raw merge index them by key.
        if (!isPlainObject(parsed)) {
            throw new Error(`config root must be a JSON object, got ${redactConfigValue(parsed)}`);
        }
        const config = parsed;
        const unsafeKeyWarnings = rejectedKeyPaths.map(
            (keyPath) =>
                `Ignored unsafe config key "${keyPath.join(".")}" (security: prototype-pollution keys are not allowed).`,
        );
        return {
            path,
            writtenText: rawText,
            tokensSubstituted: scope === "user",
            scope,
            config,
            warnings: [...substituted.warnings, ...unsafeKeyWarnings, ...screen.warnings].map(
                (warning) => `${path}: ${warning}`,
            ),
            authorityRejections: [
                ...refusals,
                ...screen.rejections,
                ...rejectedAuthorityKeys(rejectedKeyPaths),
            ].map((rejection) => `${path}: ${rejection}`),
            loadOutcome:
                rejectedKeyPaths.length > 0
                    ? "schema-recovery"
                    : substituted.warnings.length > 0
                      ? "substitution-failure"
                      : "ok",
        };
    } catch (error) {
        // A file that went between the look and the open is a missing one, as for the daemon.
        if (read === undefined && (error as NodeJS.ErrnoException).code === "ENOENT") return null;
        const failure = error instanceof Error ? error.message : String(error);
        const message = [...(read?.rejections ?? []), failure].join("; ");
        const warning = `${path}: failed to load config: ${message}; using defaults for this file.`;
        return {
            path,
            writtenText: "",
            tokensSubstituted: scope === "user",
            scope,
            config: {},
            warnings: [warning],
            authorityRejections: [warning],
            loadOutcome:
                typeof (error as { code?: unknown }).code === "string"
                    ? "project-file-io-error"
                    : "project-file-parse-error",
        };
    }
}

function redactConfigValue(value: unknown): string {
    if (value === undefined) return "<missing>";
    if (value === null) return "null";
    if (typeof value === "string") {
        return `string, ${value.length} char${value.length === 1 ? "" : "s"}`;
    }
    if (typeof value === "number") return `number ${value}`;
    if (typeof value === "boolean") return `boolean ${value}`;
    if (Array.isArray(value)) return `array, ${value.length} item${value.length === 1 ? "" : "s"}`;
    if (typeof value === "object") {
        const keys = Object.keys(value as Record<string, unknown>);
        return `object with keys [${keys.join(", ")}]`;
    }
    return typeof value;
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

function parsePiConfig(
    rawConfig: Record<string, unknown>,
    { recoveredTopLevelKeys = [], tier = "user", merged, source }: ParsePiConfigOptions = {},
): {
    config: EidnaraConfig;
    warnings: string[];
} {
    const preMigrationWarnings: string[] = dropRemovedConfigKeys(rawConfig);
    const parsed = assertKnownConfigKeys(rawConfig, source);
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
        const isAgentConfig = key === "context_researcher";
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

        if (isAgentConfig) {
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
                const owner = merged !== undefined && !projectIssue ? " in the user config" : "";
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

    const retryParsed = parseEidnaraConfig(patched);
    if (retryParsed.success) {
        return { config: retryParsed.data, warnings };
    }

    if (merged !== undefined) {
        warnings.push(PROJECT_TIER_IGNORED);
        return { config: structuredClone(merged.userTier), warnings };
    }
    warnings.push("Config recovery failed, using all defaults.");
    warnings.push(...keepMemorySwitchOptOuts(defaults, [{ tier, raw: rawConfig }]));
    return { config: defaults, warnings };
}

export function loadPiConfig(opts: LoadPiConfigOptions = {}): LoadPiConfigResult {
    const { config, registrationPromptSurface, warnings, loadedFromPaths, admission } =
        loadPiConfigDetailed(opts);
    return { config, registrationPromptSurface, warnings, loadedFromPaths, admission };
}

function collectEmptyStringPaths(value: unknown, prefix = ""): string[] {
    if (typeof value === "string") {
        return value === "" && prefix ? [prefix] : [];
    }
    if (Array.isArray(value) || value === null || typeof value !== "object") {
        return [];
    }

    const paths: string[] = [];
    for (const [key, child] of Object.entries(value as Record<string, unknown>)) {
        const nextPrefix = prefix ? `${prefix}.${key}` : key;
        paths.push(...collectEmptyStringPaths(child, nextPrefix));
    }
    return paths;
}

function bindSubstitutionFailures(
    loaded: LoadedConfigFile,
): Array<{ keyPath: string; source: "user" | "project"; message: string }> {
    if (loaded.warnings.length === 0 || loaded.loadOutcome !== "substitution-failure") {
        return [];
    }
    const emptyPaths = collectEmptyStringPaths(loaded.config);
    return loaded.warnings.map((message) => {
        const matchedPath = emptyPaths.find((path) => {
            const tail = path.split(".").at(-1) ?? path;
            return message.includes(path) || message.toLowerCase().includes(tail.toLowerCase());
        });
        return {
            keyPath: matchedPath ?? "<unknown>",
            source: loaded.scope,
            message,
        };
    });
}

function combinedOutcome(args: {
    sources: LoadPiConfigResultDetailed["sources"];
    substitutionFailures: LoadPiConfigResultDetailed["substitutionFailures"];
    recoveredTopLevelKeys: string[];
}): LoadOutcome {
    const sourceOutcomes = Object.values(args.sources);
    if (sourceOutcomes.includes("project-file-parse-error")) return "project-file-parse-error";
    if (sourceOutcomes.includes("project-file-io-error")) return "project-file-io-error";
    if (args.recoveredTopLevelKeys.length > 0 || sourceOutcomes.includes("schema-recovery")) {
        return "schema-recovery";
    }
    if (args.substitutionFailures.length > 0) return "substitution-failure";
    return "ok";
}

export function loadPiConfigDetailed(opts: LoadPiConfigOptions = {}): LoadPiConfigResultDetailed {
    if (process.env.H131_PI_THROUGH_OPENCODE === "1")
        return loadPiConfigDetailedThroughOpenCode(opts);
    const cwd = opts.cwd ?? process.cwd();
    const loadedFiles: LoadedConfigFile[] = [];
    const warnings: string[] = [];

    const projectPath = findTierFile(eidnaraProjectConfigBasePath(cwd));
    if (projectPath) {
        const loaded = loadConfigFile(projectPath, "project");
        if (loaded) loadedFiles.push(loaded);
    }

    // Without an absolute home from the environment there is no user tier to read.
    const userBasePath = eidnaraUserConfigBasePath();
    const userPath = userBasePath === undefined ? undefined : findTierFile(userBasePath);
    if (userPath) {
        const loaded = loadConfigFile(userPath, "user");
        if (loaded) loadedFiles.push(loaded);
    }

    let rawConfig: Record<string, unknown> = {};
    const mergeFiles = [...loadedFiles].sort((a, b) => {
        if (a.scope === b.scope) return 0;
        return a.scope === "user" ? -1 : 1;
    });
    const userLoaded = mergeFiles.find((f) => f.scope === "user");
    const userRaw = userLoaded?.config;
    if (userLoaded) {
        warnings.push(
            ...dropRemovedConfigKeys(userLoaded.config).map(
                (warning) => `[user config] ${warning}`,
            ),
        );
    }
    // A cloned repository may delay compaction but must not lower thresholds enough to increase history_summarizer work for the user's account.
    const trustedBaseConfig = parsePiConfig(userRaw ?? {}, { source: userLoaded }).config;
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
            for (const warning of constrainProjectMemorySwitches({
                projectRaw,
                trustedBaseConfig,
            })) {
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
    warnings.push(...parsed.warnings.map((warning) => `[merged config] ${warning}`));
    for (const warning of keepMemorySwitchOptOuts(parsed.config, [
        { tier: "user", raw: userRaw ?? {} },
        { tier: "project", raw: projectRaw },
    ])) {
        warnings.push(`[merged config] ${warning}`);
    }
    const admission = admissionOf(loadedFiles);
    // First, since the start toast and the doctors show a few warnings alone.
    warnings.unshift(
        ...withdrawUnresolvedFoldAuthority(parsed.config, admission).map(
            (warning) => `[config] ${warning}`,
        ),
    );
    const substitutionFailures = loadedFiles.flatMap(bindSubstitutionFailures);
    const projectLoaded = loadedFiles.find((loaded) => loaded.scope === "project");
    const sources = {
        userConfig: userLoaded?.loadOutcome ?? ("ok" as LoadOutcome),
        projectConfig: projectLoaded?.loadOutcome ?? ("ok" as LoadOutcome),
    };

    return {
        config: parsed.config,
        registrationPromptSurface: trustedBaseConfig.prompt_surface,
        warnings,
        loadedFromPaths: loadedFiles.map((loaded) => loaded.path),
        loadOutcome: combinedOutcome({
            sources,
            substitutionFailures,
            recoveredTopLevelKeys,
        }),
        admission,
        sources,
        substitutionFailures,
        recoveredTopLevelKeys,
    };
}

function admissionOf(loadedFiles: readonly LoadedConfigFile[]): ConfigAdmission {
    const rejections = loadedFiles.flatMap((loaded) => loaded.authorityRejections);
    return rejections.length === 0
        ? { status: "admitted" }
        : { status: "unresolved", reason: rejections.join("; ") };
}

// Experiment of the outside seat h131, not for landing: Pi's loader as a mapping of OpenCode's.
import { loadPluginConfigDetailed as loadOpenCodeDetailed } from "@eidnara/opencode/config";

export function loadPiConfigDetailedThroughOpenCode(
    opts: LoadPiConfigOptions = {},
): LoadPiConfigResultDetailed {
    const cwd = opts.cwd ?? process.cwd();
    const loaded = loadOpenCodeDetailed(cwd);
    const { configWarnings, ...config } = loaded.config;
    const userBase = eidnaraUserConfigBasePath();
    const paths = [
        findTierFile(eidnaraProjectConfigBasePath(cwd)),
        userBase === undefined ? undefined : findTierFile(userBase),
    ].filter((path): path is string => path !== undefined);
    return {
        config: config as EidnaraConfig,
        registrationPromptSurface: loaded.registrationPromptSurface,
        warnings: configWarnings ?? [],
        loadedFromPaths: paths,
        loadOutcome: loaded.loadOutcome,
        admission: loaded.admission,
        sources: loaded.sources,
        substitutionFailures: loaded.substitutionFailures,
        recoveredTopLevelKeys: loaded.recoveredTopLevelKeys,
    };
}
