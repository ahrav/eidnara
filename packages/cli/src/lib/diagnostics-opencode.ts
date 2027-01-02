// A static `import { Database } from "bun:sqlite"` crashes the Node CLI before `try/catch` can run.
// Node's ESM loader rejects `bun:` specifiers during resolution.
// If the DB cannot be read, the report still includes all other diagnostics.
import { existsSync, lstatSync, realpathSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { loadSessionConfigDetailed, sessionConfigRoot } from "@eidnara/opencode/config";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
    findTierFile,
} from "@eidnara/opencode/config/config-paths";
import {
    describeFoldAuthority,
    type FoldAuthority,
    foldAuthorityOf,
} from "@eidnara/opencode/config/fold-authority";
import type { ShownSettings } from "@eidnara/opencode/config/schema/shown-settings";
import {
    type ConflictDisposition,
    type ConflictResult,
    detectConflicts,
    projectConfigDisabled,
    projectOpenCodeConfigPaths,
} from "@eidnara/opencode/shared/conflict-detector";
import {
    getDataDir,
    getProjectEidnaraHistorySummarizerDir,
} from "@eidnara/opencode/shared/data-path";
import { markdownCodeSpan } from "@eidnara/opencode/shared/markdown-code-span";
import { resolveOpenCodeDatabaseCandidates } from "@eidnara/opencode/shared/opencode-database-path";
import {
    describeProseLength,
    sanitizeConfigValue,
    sanitizeDiagnosticText,
} from "@eidnara/opencode/shared/redaction";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { parse as parseJsonc } from "comment-json";
import { expandTokens, hasToken, isDevPathPluginEntry, sidebarOf } from "../adapters/opencode";
import { NO_SETTINGS, readConfigurationTier, type TierRefusal } from "./configuration-tier";
import { type HistorySummarizerDumpSummary, listDumpsInDir } from "./history_summarizer-dumps";
import { codeFenceFor } from "./issue-body";
import { detectOpenCodeInstallations } from "./opencode-detect";
import { describeOpenCodeInstallations, type OpenCodeInstallationReport } from "./opencode-helpers";
import { isPluginEntry, openCodePluginLists, takenEntries } from "./opencode-plugin-lists";
import {
    type ConfigPaths,
    detectConfigPaths,
    getEidnaraHistorySummarizerDir,
    getEidnaraLogPath,
    userConfigFiles,
    userConfigPaths,
} from "./paths";

export type {
    HistorySummarizerDumpMeta,
    HistorySummarizerDumpSummary,
} from "./history_summarizer-dumps";

/**
 * One Eidnara config tier as the plugin loader resolves it: `.jsonc` first, then `.json`.
 * `path` is the detected file, or the canonical `.jsonc` path when neither exists.
 */
export interface EidnaraConfigTier {
    path: string;
    exists: boolean;
    parseError?: string;
    refusal?: TierRefusal;
    /** What the file sets, by the keys of the schema: what a public report can tell. */
    shown: ShownSettings;
    /** What the file holds, masked. */
    flags: Record<string, unknown>;
}

export interface ProjectOpenCodeConfigReport {
    /** Existing `<cwd>/.opencode/opencode.json(c)` and `<cwd>/opencode.json(c)` files, in OpenCode's load order. */
    paths: string[];
    /** True when any listed file registers the plugin. */
    hasPlugin: boolean;
    parseErrors: string[];
}

export type ConflictName = keyof ConflictResult["conflicts"];

export interface DiagnosticReport {
    timestamp: string;
    platform: string;
    arch: string;
    nodeVersion: string;
    pluginVersion: string;
    opencodeInstalled: boolean;
    opencodeInstallKind: "cli" | "desktop" | "none";
    opencodeVersion: string | null;
    /** `opencodeInstallations` marks the first detection-ladder rung as active. */
    opencodeInstallations: OpenCodeInstallationReport[];
    configPaths: ConfigPaths;
    /** Set when user-level paths could not be resolved (no `HOME`, no `XDG_CONFIG_HOME`, no passwd entry); the paths are then empty. */
    configPathsError?: string;
    /** Project-tier fields were collected for this directory; bundles for another directory must be re-collected. */
    projectDirectory: string;
    /** Registration in a user-level `opencode.json(c)`: the person's own, or that of the directory `OPENCODE_CONFIG_DIR` names. */
    opencodeConfigHasPlugin: boolean;
    /** Why some of these files could not be read. Another of them can hold the registration all the same. */
    opencodeConfigParseError?: string;
    /**
     * Whether any layer the host loads registers the plugin: user siblings, `OPENCODE_CONFIG`,
     * project files, or inline `OPENCODE_CONFIG_CONTENT`. This is the registration the runtime sees.
     */
    pluginRegisteredInLoadedLayers: boolean;
    tuiConfigHasPlugin: boolean;
    tuiConfigParseError?: string;
    projectOpencodeConfig: ProjectOpenCodeConfigReport;
    /** User tier under `$XDG_CONFIG_HOME/eidnara/`. */
    eidnaraConfig: EidnaraConfigTier;
    /** Project tier under `.eidnara/` at the root of the checkout that holds `cwd`; its overrides win over the user tier. */
    projectConfig: EidnaraConfigTier;
    conflicts: {
        disposition: ConflictDisposition;
        reasons: string[];
        /** The conflicts that `reasons` describes, by their names in our source. */
        found: ConflictName[];
        /**
         * With `enabled: false` the plugin leaves context and memory management to the host and its integrations. `null`
         * where the configuration does not load, so that nobody knows.
         */
        eidnaraEnabled: boolean | null;
        /** `compactionEnabled` stores the resolved Eidnara compaction mode used by the writer and fixer. */
        compactionEnabled: boolean;
        foldAuthority: FoldAuthority;
        /** `nativeCompaction` stores the resolved native OpenCode `auto` and `prune` states. */
        nativeCompaction: {
            auto: boolean;
            prune: boolean;
        };
        /** Set when conflict detection itself failed; `disposition` is then `"none"` by default, not by evidence. */
        detectionError?: string;
    };
    logFile: {
        path: string;
        exists: boolean;
        sizeKb: number;
    };
    /**
     * `recentSessions` contains the five most recently updated active OpenCode sessions.
     * `recentSessions` supplies session choices for the `--issue` picker.
     *
     * `recentSessions` is populated only when Bun provides `bun:sqlite` and OpenCode's database exists.
     * On Node-only runs, `recentSessions` is empty and diagnostics use the tmp-directory history_summarizer listing.
     */
    recentSessions: RecentSessionSummary[];
    /**
     * `unavailable` when the OpenCode database is missing or could not be
     * opened or queried, so an empty `recentSessions` is a failure, not an
     * absence, and the issue flow must ask before bundling log records.
     */
    sessionDiscovery: "ok" | "unavailable";
    /**
     * `history_summarizerDumps` groups history_summarizer dumps by project directory.
     * `legacyDumps` contains dumps from the harness-scoped tmp directory.
     */
    history_summarizerDumps: HistorySummarizerDumpsReport;
}

/**
 * Each bucket groups history_summarizer dumps for one project directory represented in `recentSessions`.
 *
 * A bucket exists only for a project directory containing at least one dump under `<directory>/.eidnara/context/history_summarizer/`.
 * Sessions that share a project directory use the same bucket.
 * Empty buckets are omitted.
 */
export interface ProjectHistorySummarizerBucket {
    /** `directory` identifies the project represented by this bucket. */
    directory: string;
    /** `mostRecentSession` supplies the picker label for this project. */
    primarySessionId: string;
    /** `sessionIds` contains every recent session ID associated with this directory. */
    sessionIds: string[];
    /** `dumpCount` is the total number of dumps in this directory. */
    count: number;
    /** recent contains at most five newest dumps with parsed metadata. */
    recent: HistorySummarizerDumpSummary[];
}

export interface HistorySummarizerDumpsReport {
    /** byProject orders project buckets by latest activity. */
    byProject: ProjectHistorySummarizerBucket[];
    /**
     * `legacyDumps` includes dumps under `${tmpdir}/opencode/eidnara/history_summarizer/`.
     */
    legacyDumps: {
        dir: string;
        count: number;
        recent: HistorySummarizerDumpSummary[];
    };
}

export interface RecentSessionSummary {
    sessionId: string;
    /** title contains the OpenCode session title and is empty for fresh sessions. */
    title: string;
    /* */
    directory: string;
    /** lastActiveAt contains `session.time_updated` as an ISO timestamp. */
    lastActiveAt: string;
}

function getSelfVersion(): string {
    // createRequire resolves paths relative to this module.
    // The source module is `src/cli/diagnostics.ts`; the bundled module is `dist/cli.js`.
    const require = createRequire(import.meta.url);
    for (const relPath of ["../../package.json", "../package.json"]) {
        try {
            const pkg = require(relPath) as { version?: unknown };
            if (typeof pkg.version === "string" && pkg.version.length > 0) {
                return pkg.version;
            }
        } catch {}
    }
    return "unknown";
}

// ── Sanitization ─────────────────────────────────────────────────────

// Paths can carry secret material through environment overrides (`EIDNARA_LOG_PATH=/tmp/token=abc/...`).
function sanitizeString(value: string): string {
    return sanitizeDiagnosticText(value);
}

function sanitizeValue(value: unknown): unknown {
    return sanitizeConfigValue(value);
}

/**
 * Version-probe output is external process text: a wrapper can print warnings on extra lines,
 * which would inject Markdown lines and break table rows.
 */
export function describeProbeText(text: string): string {
    return sanitizeDiagnosticText(text)
        .replace(/\s*[\r\n]+\s*/g, " ")
        .trim();
}

/**
 * The local entries that register the plugin in a config layer the host loads (the files of `openCodeConfigLayerPaths`
 * and `OPENCODE_CONFIG_CONTENT`), each with its package directory. Without a resolvable user config
 * directory (no home), only the layers that can be located count.
 */
function registeredPlugins(cwd: string) {
    const isRelative = (spec: string) => spec.startsWith(".") || hasToken(spec);
    // OpenCode resolves a package-name entry from the npm registry, where the plugin is not published.
    return takenEntries(openCodePluginLists(cwd), "server").flatMap(({ root, spec, state }) =>
        root === undefined ? [] : [{ root: realpathSync(root), relative: isRelative(spec), state }],
    );
}

/**
 * The package directory of the plugin that the host loads, or `undefined` where nobody can tell which copy it is. The
 * CLI's README says that a relative entry counts as one that cannot be located, and doctor warns then and does not fail.
 * It takes nothing from another entry that leads to the same directory.
 */
export function registeredPluginRoot(cwd: string): string | undefined {
    const plugins = registeredPlugins(cwd).filter(({ state }) => state !== "unbuilt");
    const named = plugins.filter((plugin) => !plugin.relative);
    const root = (named.find(({ state }) => state === "loads") ?? named[0])?.root;
    return plugins.some((plugin) => plugin.relative && plugin.root !== root) ? undefined : root;
}

export function pluginRegisteredInLoadedLayers(cwd: string): boolean {
    return registeredPlugins(cwd).length > 0;
}

function readConfigs(paths: string[], kind?: "tui") {
    const parsed = paths.map((path) => readConfig(path, kind));
    const errors = parsed.flatMap((entry) => (entry.error ? [entry.error] : []));
    return {
        hasPlugin: parsed.some(({ value }, at) =>
            configHasPluginEntry(value, dirname(paths[at]), kind),
        ),
        ...(errors.length > 0 ? { error: errors.join("; ") } : {}),
    };
}

/** A FIFO or directory at a config path is a parse error rather than a blocking read. */
function readConfig(
    path: string,
    kind?: "tui",
): {
    value: Record<string, unknown> | null;
    error?: string;
} {
    let raw: string;
    try {
        raw = readRegularFileSync(path);
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return { value: null };
        const reason = error instanceof Error ? error.message : String(error);
        return { value: null, error: reason };
    }
    try {
        if (kind === undefined) expandTokens(raw, dirname(path), "server");
        const value = parseJsonc(raw) as Record<string, unknown>;
        return { value };
    } catch (error) {
        const reason = error instanceof Error ? error.message : String(error);
        return { value: null, error: reason };
    }
}

function readEidnaraConfigTier(basePath: string, tier: "user" | "project"): EidnaraConfigTier {
    const found = findTierFile(basePath);
    const path = found ?? `${basePath}.jsonc`;
    const { written, ...told } = readConfigurationTier(path, tier);
    return {
        path,
        exists: found !== undefined,
        ...told,
        flags: (sanitizeValue(written) as Record<string, unknown>) ?? {},
    };
}

function configHasPluginEntry(
    config: Record<string, unknown> | null,
    baseDir: string,
    kind?: "tui",
): boolean {
    const held = kind === "tui" ? sidebarOf(config) : config;
    const plugins = Array.isArray(held?.plugin) ? held.plugin : [];
    // Setup registers a local entry for this package; a package-name entry loads nothing.
    return (
        plugins.every(isPluginEntry) &&
        plugins.some((entry) => isDevPathPluginEntry(entry, baseDir, kind))
    );
}

/**
 * The host merges every project file that exists, `.json` and `.jsonc` alike, so each one is
 * inspected; under `OPENCODE_DISABLE_PROJECT_CONFIG` it loads none of them.
 */
export function readProjectOpenCodeConfigs(cwd: string): ProjectOpenCodeConfigReport {
    const report: ProjectOpenCodeConfigReport = { paths: [], hasPlugin: false, parseErrors: [] };
    if (projectConfigDisabled()) return report;
    for (const path of projectOpenCodeConfigPaths(cwd)) {
        if (!existsSync(path)) continue;
        report.paths.push(path);
        const parsed = readConfig(path);
        if (parsed.error) report.parseErrors.push(parsed.error);
        if (configHasPluginEntry(parsed.value, dirname(path))) report.hasPlugin = true;
    }
    return report;
}

/**
 *
 */
export function collectHistorySummarizerDumps(
    recentSessions: RecentSessionSummary[],
): DiagnosticReport["history_summarizerDumps"] {
    // The query processes sessions in descending time order; the first session for a directory becomes that bucket's primarySessionId.
    const buckets = new Map<string, ProjectHistorySummarizerBucket>();
    for (const session of recentSessions) {
        const dir = session.directory;
        if (!dir) continue;
        const existing = buckets.get(dir);
        if (existing) {
            // When multiple sessions use a directory, append the session ID without recomputing that directory's listing.
            if (!existing.sessionIds.includes(session.sessionId)) {
                existing.sessionIds.push(session.sessionId);
            }
            continue;
        }
        const projectHistorySummarizerDir = getProjectEidnaraHistorySummarizerDir(dir);
        const listing = listDumpsInDir(projectHistorySummarizerDir, 5);
        if (listing.count === 0) continue;
        buckets.set(dir, {
            directory: dir,
            primarySessionId: session.sessionId,
            sessionIds: [session.sessionId],
            count: listing.count,
            recent: listing.recent,
        });
    }

    const legacyDir = getEidnaraHistorySummarizerDir("opencode");
    const legacyListing = listDumpsInDir(legacyDir, 5);

    return {
        byProject: [...buckets.values()],
        legacyDumps: {
            dir: legacyDir,
            count: legacyListing.count,
            recent: legacyListing.recent,
        },
    };
}

/**
 *
 * The list limits history_summarizer-dump lookups to existing OpenCode sessions.
 * The session list groups project directories and powers the `--issue` flow's session picker.
 *
 */
type SessionDiscovery =
    | { status: "ok"; sessions: RecentSessionSummary[] }
    | { status: "unavailable"; sessions: [] };

async function collectRecentSessions(): Promise<SessionDiscovery> {
    const unavailable: SessionDiscovery = { status: "unavailable", sessions: [] };
    // `getDataDir` applies the plugin's rules: a relative `XDG_DATA_HOME` is ignored and an
    // absolute `HOME` is required, so a checkout cannot redirect the lookup. Without a data
    // directory or a database there are no sessions to report.
    let candidates: string[];
    try {
        candidates = resolveOpenCodeDatabaseCandidates(getDataDir());
    } catch {
        return unavailable;
    }
    // The shared module picks `bun:sqlite` or `node:sqlite` for the running
    // runtime and loads it at import time, so the import stays lazy: a Node
    // without `node:sqlite` degrades to an unavailable list instead of failing
    // the whole doctor.
    let DatabaseClass: typeof import("@eidnara/opencode/shared/sqlite").Database;
    try {
        DatabaseClass = (await import("@eidnara/opencode/shared/sqlite")).Database;
    } catch {
        return unavailable;
    }

    // A candidate that is not an OpenCode session database (a stray `opencode-backup.db`, a
    // corrupt file) fails the query; the next-ranked candidate is tried instead. The append-only
    // log outlives the database, so with no readable candidate no record can be attributed to a
    // session and the issue flow must ask before bundling.
    for (const candidate of candidates) {
        const sessions = querySessions(DatabaseClass, candidate);
        if (sessions !== null) return { status: "ok", sessions };
    }
    return unavailable;
}

function querySessions(
    DatabaseClass: new (
        path: string,
        opts?: { readonly?: boolean },
    ) => { prepare: (sql: string) => { all: () => unknown[] }; close: () => void },
    opencodeDbPath: string,
): RecentSessionSummary[] | null {
    let db: { prepare: (sql: string) => { all: () => unknown[] }; close: () => void } | null = null;
    try {
        db = new DatabaseClass(opencodeDbPath, { readonly: true });
        const rows = db
            .prepare(
                // `session.time_updated` orders sessions as the recency proxy.
                // child's directory.
                "SELECT id, directory, title, time_updated FROM session " +
                    "WHERE time_archived IS NULL AND parent_id IS NULL " +
                    "ORDER BY time_updated DESC LIMIT 5",
            )
            .all() as Array<{
            id: unknown;
            directory: unknown;
            title: unknown;
            time_updated: unknown;
        }>;
        const sessions = rows.flatMap((row) => {
            const sessionId = typeof row.id === "string" ? row.id : null;
            const directory = typeof row.directory === "string" ? row.directory : null;
            if (!sessionId || !directory) return [];
            const title = typeof row.title === "string" ? row.title : "";
            const lastActiveAt =
                typeof row.time_updated === "number"
                    ? new Date(row.time_updated).toISOString()
                    : "";
            return [{ sessionId, title, directory, lastActiveAt }];
        });
        return sessions;
    } catch {
        return null;
    } finally {
        try {
            db?.close();
        } catch {}
    }
}

/**
 * With `HOME` and `XDG_CONFIG_HOME` unset for a UID without a passwd entry, every user-level path
 * resolution throws; the report then carries empty user-level paths and the error text.
 */
export function resolveUserLevelPaths(): { configPaths: ConfigPaths; error?: string } {
    try {
        return { configPaths: detectConfigPaths() };
    } catch (error) {
        return {
            configPaths: {
                configDir: "",
                opencodeConfig: "",
                opencodeConfigFormat: "none",
                eidnaraConfig: "",
                omoConfig: null,
                tuiConfig: "",
                tuiConfigFormat: "none",
            },
            error: error instanceof Error ? error.message : String(error),
        };
    }
}

function readUserEidnaraConfigTier(): EidnaraConfigTier {
    const none = { path: "", exists: false, shown: NO_SETTINGS, flags: {} };
    try {
        const basePath = eidnaraUserConfigBasePath();
        return basePath === undefined ? none : readEidnaraConfigTier(basePath, "user");
    } catch {
        return none;
    }
}

const CONFLICTS: Readonly<Record<ConflictName, true>> = {
    compactionAuto: true,
    compactionPrune: true,
    noFoldAuthority: true,
    dcpPlugin: true,
    omoPreemptiveCompaction: true,
    omoContextWindowMonitor: true,
    omoAnthropicRecovery: true,
};
/** Every name of a conflict that `detectConflicts` can find. */
export const CONFLICT_NAMES = Object.keys(CONFLICTS) as readonly ConflictName[];

export async function collectDiagnostics(cwd = process.cwd()): Promise<DiagnosticReport> {
    const pluginVersion = getSelfVersion();
    const userLevel = resolveUserLevelPaths();
    const configPaths = userLevel.configPaths;
    // The host merges `opencode.json` and `opencode.jsonc` from each user config directory, so a
    // registration in any counts; parse errors from all are reported.
    const userPaths = userLevel.error === undefined ? userConfigPaths(configPaths) : [];
    const opencodeConfig = readConfigs(
        userPaths.flatMap(({ configDir }) =>
            ["opencode.json", "opencode.jsonc"].map((name) => join(configDir, name)),
        ),
    );
    const tuiConfig = readConfigs(
        userConfigFiles("tui", userPaths).map((file) => file.path),
        "tui",
    );
    const eidnaraConfig = readUserEidnaraConfigTier();
    const root = sessionConfigRoot(cwd);
    const projectConfig = readEidnaraConfigTier(eidnaraProjectConfigBasePath(root), "project");

    const logPath = getEidnaraLogPath("opencode");
    // A link is measured as itself: nothing reads the log through one, and what it points to is no log of ours.
    let logFileSize: number | null = null;
    try {
        logFileSize = lstatSync(logPath).size;
    } catch {
        logFileSize = null;
    }

    let foldAuthority: FoldAuthority;
    let eidnaraEnabled = true;
    let configurationLoads = false;
    try {
        const { config, admission } = loadSessionConfigDetailed(cwd);
        configurationLoads = true;
        eidnaraEnabled = config.enabled !== false;
        foldAuthority = foldAuthorityOf({ config, admission });
    } catch (error) {
        foldAuthority = {
            kind: "unresolved",
            reason: error instanceof Error ? error.message : String(error),
        };
    }
    const mode = {
        compactionEnabled: foldAuthority.kind === "eidnara",
        authorityUnknown: foldAuthority.kind === "unresolved",
    };
    // `detectConflicts` reads the `.omo` config through an unguarded home lookup; a host without a
    // home directory must still get the rest of the report.
    let conflictResult: Pick<
        ConflictResult,
        "disposition" | "reasons" | "unresolved" | "nativeCompaction"
    > & { conflicts: Partial<ConflictResult["conflicts"]> };
    let conflictsError: string | undefined;
    try {
        conflictResult = detectConflicts(cwd, mode);
    } catch (error) {
        conflictsError = error instanceof Error ? error.message : String(error);
        conflictResult = {
            disposition: "none",
            reasons: [],
            unresolved: [],
            conflicts: {},
            nativeCompaction: { auto: false, prune: false },
        };
    }
    // With `enabled: false`, the plugin leaves context and memory management to the host and its integrations.
    const reasons = eidnaraEnabled ? [...conflictResult.reasons, ...conflictResult.unresolved] : [];
    const found = CONFLICT_NAMES.filter(
        (name) => eidnaraEnabled && conflictResult.conflicts[name] === true,
    );
    const disposition = eidnaraEnabled ? conflictResult.disposition : "none";
    const discovery = await collectRecentSessions();
    const recentSessions = discovery.sessions;
    const opencodeInstallations = describeOpenCodeInstallations(detectOpenCodeInstallations());
    const activeInstallation = opencodeInstallations[0];
    let openCodeInstallKind: "cli" | "desktop" | "none" = "none";
    if (activeInstallation) openCodeInstallKind = activeInstallation.kind;

    return {
        timestamp: new Date().toISOString(),
        platform: process.platform,
        arch: process.arch,
        nodeVersion: process.version,
        pluginVersion,
        opencodeInstalled: openCodeInstallKind !== "none",
        opencodeInstallKind: openCodeInstallKind,
        opencodeVersion:
            activeInstallation?.kind === "cli" && activeInstallation.version !== "unknown"
                ? activeInstallation.version
                : null,
        opencodeInstallations,
        configPaths,
        ...(userLevel.error ? { configPathsError: userLevel.error } : {}),
        projectDirectory: cwd,
        opencodeConfigHasPlugin: opencodeConfig.hasPlugin,
        pluginRegisteredInLoadedLayers: pluginRegisteredInLoadedLayers(cwd),
        ...(opencodeConfig.error ? { opencodeConfigParseError: opencodeConfig.error } : {}),
        tuiConfigHasPlugin: tuiConfig.hasPlugin,
        ...(tuiConfig.error ? { tuiConfigParseError: tuiConfig.error } : {}),
        projectOpencodeConfig: readProjectOpenCodeConfigs(cwd),
        eidnaraConfig,
        projectConfig,
        conflicts: {
            disposition,
            reasons,
            found,
            eidnaraEnabled: configurationLoads ? eidnaraEnabled : null,
            compactionEnabled: mode.compactionEnabled,
            foldAuthority,
            nativeCompaction: conflictResult.nativeCompaction,
            ...(conflictsError ? { detectionError: conflictsError } : {}),
        },
        logFile: {
            path: logPath,
            exists: logFileSize !== null,
            sizeKb: Math.round((logFileSize ?? 0) / 1024),
        },
        recentSessions,
        sessionDiscovery: discovery.status,
        history_summarizerDumps: collectHistorySummarizerDumps(recentSessions),
    };
}

export function renderDiagnosticsMarkdown(report: DiagnosticReport): string {
    const configPaths = {
        configDir: sanitizeString(report.configPaths.configDir),
        opencodeConfig: sanitizeString(report.configPaths.opencodeConfig),
        opencodeConfigFormat: report.configPaths.opencodeConfigFormat,
        eidnaraConfig: report.configPaths.eidnaraConfig
            ? sanitizeString(report.configPaths.eidnaraConfig)
            : null,
        tuiConfig: sanitizeString(report.configPaths.tuiConfig),
        tuiConfigFormat: report.configPaths.tuiConfigFormat,
        omoConfig: report.configPaths.omoConfig
            ? sanitizeString(report.configPaths.omoConfig)
            : null,
    };

    const openCodeInstallations = report.opencodeInstallations ?? [];
    const openCodeInstallationTable =
        openCodeInstallations.length > 1
            ? [
                  "",
                  "### OpenCode installations",
                  "| Marker | Path | Version | Source |",
                  "| --- | --- | --- | --- |",
                  ...openCodeInstallations.map(
                      (installation) =>
                          `| ${installation.active ? "[active]" : ""} | \`${sanitizeString(installation.path)}\` | ${describeProbeText(installation.version)} | ${installation.source} |`,
                  ),
              ]
            : [];

    // `parseError` is a raw filesystem or parser message and can name the full local path.
    const sanitizeDumps = (dumps: HistorySummarizerDumpSummary[]) =>
        dumps.map((dump) => ({
            ...dump,
            name: sanitizeString(dump.name),
            ...(dump.parseError ? { parseError: sanitizeDiagnosticText(dump.parseError) } : {}),
        }));

    const history_summarizerDumps = {
        byProject: report.history_summarizerDumps.byProject.map((bucket) => ({
            directory: sanitizeString(bucket.directory),
            primarySessionId: bucket.primarySessionId,
            sessionIds: bucket.sessionIds,
            count: bucket.count,
            recent: sanitizeDumps(bucket.recent),
        })),
        legacyDumps: {
            dir: sanitizeString(report.history_summarizerDumps.legacyDumps.dir),
            count: report.history_summarizerDumps.legacyDumps.count,
            recent: sanitizeDumps(report.history_summarizerDumps.legacyDumps.recent),
        },
    };

    // Titles are user prose (often the first prompt); the picker keeps them, the shareable report does not.
    const recentSessions = report.recentSessions.map((session) => ({
        sessionId: session.sessionId,
        title: session.title ? describeProseLength(session.title) : "",
        directory: sanitizeString(session.directory),
        lastActiveAt: session.lastActiveAt,
    }));

    const describeConfigTier = (tier: EidnaraConfigTier) =>
        `\`${sanitizeString(tier.path)}\`${tier.exists ? "" : " (missing)"}`;
    const describeParseError = (error: string | undefined) =>
        error ? sanitizeDiagnosticText(error) : "none";

    const configPathsJson = JSON.stringify(configPaths, null, 2);
    const userFlagsJson = JSON.stringify(sanitizeConfigValue(report.eidnaraConfig.flags), null, 2);
    const projectFlagsJson = JSON.stringify(
        sanitizeConfigValue(report.projectConfig.flags),
        null,
        2,
    );
    const recentSessionsJson = JSON.stringify(recentSessions, null, 2);
    const history_summarizerDumpsJson = JSON.stringify(history_summarizerDumps, null, 2);
    const fence = codeFenceFor(
        configPathsJson,
        userFlagsJson,
        projectFlagsJson,
        recentSessionsJson,
        history_summarizerDumpsJson,
    );

    return [
        `- Timestamp: ${report.timestamp}`,
        `- Plugin: v${report.pluginVersion}`,
        `- OS: ${report.platform} ${report.arch}`,
        `- Node: ${report.nodeVersion}`,
        `- OpenCode installed: ${report.opencodeInstalled} [${report.opencodeInstallKind}]${report.opencodeVersion ? ` (${describeProbeText(report.opencodeVersion)})` : ""}`,
        `- Project directory: ${sanitizeString(report.projectDirectory)}`,
        ...(report.configPathsError
            ? [`- User-level paths unavailable: ${sanitizeDiagnosticText(report.configPathsError)}`]
            : []),
        `- Plugin registered in opencode config: ${report.opencodeConfigHasPlugin}`,
        `- Plugin registered in any loaded OpenCode config layer: ${report.pluginRegisteredInLoadedLayers}`,
        `- opencode config parse error: ${describeParseError(report.opencodeConfigParseError)}`,
        `- Plugin registered in tui config: ${report.tuiConfigHasPlugin}`,
        `- tui config parse error: ${describeParseError(report.tuiConfigParseError)}`,
        `- Plugin registered in project opencode config: ${report.projectOpencodeConfig.hasPlugin}${
            report.projectOpencodeConfig.paths.length === 0
                ? " (no project opencode config)"
                : ` (${report.projectOpencodeConfig.paths.map((p) => `\`${sanitizeString(p)}\``).join(", ")})`
        }`,
        `- project opencode config parse errors: ${
            report.projectOpencodeConfig.parseErrors.length === 0
                ? "none"
                : report.projectOpencodeConfig.parseErrors.map(sanitizeDiagnosticText).join("; ")
        }`,
        `- User config: ${describeConfigTier(report.eidnaraConfig)}`,
        `- User config parse error: ${describeParseError(report.eidnaraConfig.parseError)}`,
        `- Project config: ${describeConfigTier(report.projectConfig)}`,
        `- Project config parse error: ${describeParseError(report.projectConfig.parseError)}`,
        `- Conflicts detected: ${report.conflicts.disposition === "none" ? "none" : `${report.conflicts.disposition}: ${report.conflicts.reasons.join("; ")}`}${
            report.conflicts.detectionError
                ? ` (detection failed: ${sanitizeDiagnosticText(report.conflicts.detectionError)})`
                : ""
        }`,
        `- Eidnara enabled: ${report.conflicts.eidnaraEnabled ?? "unknown"}`,
        `- Eidnara compaction mode: ${report.conflicts.compactionEnabled ? "on" : "off"}`,
        `- Fold authority: ${markdownCodeSpan(sanitizeDiagnosticText(describeFoldAuthority(report.conflicts.foldAuthority)))}`,
        `- Native compaction: auto=${report.conflicts.nativeCompaction?.auto ?? "unknown"}, prune=${report.conflicts.nativeCompaction?.prune ?? "unknown"}`,
        ...openCodeInstallationTable,
        "",
        "### Config paths",
        `${fence}json`,
        configPathsJson,
        fence,
        "",
        "### User config flags",
        `${fence}jsonc`,
        userFlagsJson,
        fence,
        "",
        "### Project config flags",
        `${fence}jsonc`,
        projectFlagsJson,
        fence,
        "",
        "### Recent sessions",
        recentSessions.length === 0
            ? "_No recent OpenCode sessions found (or OpenCode DB unavailable on this runtime)._"
            : [`${fence}json`, recentSessionsJson, fence].join("\n"),
        "",
        "### HistorySummarizer dumps",
        "(Metadata only — XML content is not included in this report.)",
        "Dumps are stored per-project under `<project>/.eidnara/context/history_summarizer/`.",
        `${fence}json`,
        history_summarizerDumpsJson,
        fence,
        "",
        "### Log file",
        `- Path: ${sanitizeString(report.logFile.path)}`,
        `- Exists: ${report.logFile.exists}`,
        `- Size: ${report.logFile.sizeKb} KB`,
    ].join("\n");
}
