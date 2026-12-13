import { existsSync, realpathSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, parse as parsePath, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { stringify as stringifyJsonc } from "comment-json";
import { resolveLinkTarget, writeFileAtomic } from "../lib/atomic-write";
import { ensureParentDir } from "../lib/fs-utils";
import { readJsoncConfig, readJsoncConfigForUpdate } from "../lib/jsonc-config";
import { detectOpenCode } from "../lib/opencode-detect";
import { detectConfigPaths, envFirstHomeDir, getEidnaraLogPath } from "../lib/paths";
import type { HarnessAdapter, HarnessConfigPaths, PluginEntryResult } from "./types";

const PLUGIN_NAME = "@eidnara/opencode";
const CLI_PACKAGE_NAME = "@eidnara/cli";

/** The `name` of `dir/package.json`, or undefined when the file is absent, unreadable, or nameless. */
function packageName(dir: string): string | undefined {
    try {
        const name = (
            JSON.parse(readRegularFileSync(join(dir, "package.json"))) as {
                name?: unknown;
            }
        ).name;
        return typeof name === "string" ? name : undefined;
    } catch {
        return undefined;
    }
}

/**
 * The plugin entry setup writes: the `file://` URL of the `@eidnara/opencode` package directory
 * installed beside this CLI. OpenCode reads that directory's `package.json` and loads `main` as the
 * server plugin and `exports["./tui"]` as the TUI plugin, so one URL serves `opencode.json` and
 * `tui.json`. The package ships as a tarball (README, Install), and OpenCode resolves a bare
 * package name from the npm registry, so the entry names the installed files.
 *
 * The CLI's package root is the nearest directory above `moduleUrl` whose `package.json` names
 * `@eidnara/cli`. An install holds the plugin at `<root>/../opencode` (`node_modules/@eidnara/`);
 * a repository checkout holds it at `<root>/../opencode-plugin` (`packages/`).
 */
export function installedPluginEntry(moduleUrl: string = import.meta.url): string {
    let dir = dirname(fileURLToPath(moduleUrl));
    const top = parsePath(dir).root;
    while (packageName(dir) !== CLI_PACKAGE_NAME) {
        if (dir === top) {
            throw new Error(
                `cannot find the ${CLI_PACKAGE_NAME} package that holds ${fileURLToPath(moduleUrl)}`,
            );
        }
        dir = dirname(dir);
    }
    for (const sibling of ["opencode", "opencode-plugin"]) {
        const candidate = join(dir, "..", sibling);
        if (packageName(candidate) === PLUGIN_NAME) {
            return pathToFileURL(realpathSync(candidate)).href;
        }
    }
    throw new Error(
        `${PLUGIN_NAME} is not installed beside ${CLI_PACKAGE_NAME} at ${dir}; install both tarballs into one directory as the README describes`,
    );
}

export class OpenCodeAdapter implements HarnessAdapter {
    readonly kind = "opencode" as const;
    readonly displayName = "OpenCode";
    readonly pluginPackageName = PLUGIN_NAME;

    isInstalled(): boolean {
        // A Desktop-only install (no CLI on PATH) still counts as installed:
        // OpenCode Desktop ships no invocable `opencode` binary, so a binary
        // check alone would wrongly report OpenCode as absent.
        return detectOpenCode().kind !== "none";
    }

    hasPluginEntry(): boolean {
        const paths = detectConfigPaths();
        if (paths.opencodeConfigFormat === "none") return false;
        const result = readJsoncConfig(paths.opencodeConfig);
        if (result.kind !== "parsed") return false;
        const plugin = result.value.plugin;
        if (!Array.isArray(plugin)) return false;
        return plugin.some((entry) => isDevPathPluginEntry(entry));
    }

    getConfigPaths(): HarnessConfigPaths {
        const paths = detectConfigPaths();
        return {
            configDir: paths.configDir,
            pluginConfigPath: paths.opencodeConfig,
            eidnaraConfigPath: paths.eidnaraConfig,
            secondaryConfigPath: paths.tuiConfig,
        };
    }

    async ensurePluginEntry(
        pluginEntry: () => string = installedPluginEntry,
    ): Promise<PluginEntryResult> {
        const paths = detectConfigPaths();
        const target = paths.opencodeConfig;
        try {
            const file = resolveLinkTarget(target);
            const exists = paths.opencodeConfigFormat !== "none";
            if (!exists) {
                const initial = {
                    $schema: "https://opencode.ai/config.json",
                    plugin: [pluginEntry()],
                };
                ensureParentDir(target);
                writeFileAtomic(file, `${JSON.stringify(initial, null, 4)}\n`);
                return {
                    ok: true,
                    action: "added",
                    message: `Created ${target} with plugin entry.`,
                    configPath: target,
                };
            }

            const cfg = readJsoncConfigForUpdate(file);

            if (cfg.plugin !== undefined && !Array.isArray(cfg.plugin)) {
                throw new Error("`plugin` is not an array; refusing to replace it");
            }
            const plugin = cfg.plugin ?? [];
            const existingDevIdx = plugin.findIndex((e) => isDevPathPluginEntry(e));

            // A bare package name never loads (see `installedPluginEntry`), so it is replaced; a
            // local entry naming this package is kept as it is.
            if (existingDevIdx === -1) {
                const entry = pluginEntry();
                const replaced = plugin.some((e) => matchesPluginEntry(e, PLUGIN_NAME));
                for (let i = plugin.length - 1; i >= 0; i--) {
                    if (matchesPluginEntry(plugin[i], PLUGIN_NAME)) plugin.splice(i, 1);
                }
                plugin.push(entry);
                cfg.plugin = plugin;
                writeFileAtomic(file, `${stringifyJsonc(cfg, null, 4)}\n`);
                return {
                    ok: true,
                    action: "added",
                    message: `${replaced ? "Replaced the package-name entry with" : "Added"} ${entry} in ${target}.`,
                    configPath: target,
                };
            }
            if (plugin.some((e) => matchesPluginEntry(e, PLUGIN_NAME))) {
                cfg.plugin = plugin.filter((e) => !matchesPluginEntry(e, PLUGIN_NAME));
                writeFileAtomic(file, `${stringifyJsonc(cfg, null, 4)}\n`);
                return {
                    ok: true,
                    action: "added",
                    message: `Removed the package-name entry beside ${String(plugin[existingDevIdx])} in ${target}.`,
                    configPath: target,
                };
            }

            return {
                ok: true,
                action: "already_present",
                message: `Plugin already present (${String(plugin[existingDevIdx])}) in ${target}.`,
                configPath: target,
            };
        } catch (err) {
            return {
                ok: false,
                action: "error",
                message: `Failed to update ${target}: ${(err as Error).message}`,
                configPath: target,
            };
        }
    }

    getLogPath(): string {
        return getEidnaraLogPath("opencode");
    }
}

/** URL schemes are case-insensitive; Node accepts `FILE:///…` in `fileURLToPath`. */
function isFileUrl(candidate: string): boolean {
    return /^file:\/\//i.test(candidate);
}

export function isLocalPathPluginEntry(entry: unknown): boolean {
    const candidate =
        typeof entry === "string"
            ? entry
            : Array.isArray(entry) && typeof entry[0] === "string"
              ? entry[0]
              : null;
    if (!candidate) return false;
    // Windows configs spell relative entries with backslashes, which `isAbsolute` does not cover.
    return (
        isFileUrl(candidate) ||
        isAbsolute(candidate) ||
        /^\.\.?[\\/]/.test(candidate) ||
        /^~[\\/]/.test(candidate)
    );
}

/** OpenCode expands a leading `~` in a plugin path to the home directory. */
function expandHomePrefix(path: string): string {
    return /^~[\\/]/.test(path) ? join(envFirstHomeDir(), path.slice(2)) : path;
}

/**
 * Match a local plugin entry only when its nearest package.json identifies the
 * OpenCode Eidnara package. A basename substring is not sufficient: paths
 * such as `eidnara-theme` must not suppress the real plugin registration.
 */
export function isDevPathPluginEntry(entry: unknown, baseDir: string = process.cwd()): boolean {
    const candidate =
        typeof entry === "string"
            ? entry
            : Array.isArray(entry) && typeof entry[0] === "string"
              ? entry[0]
              : null;
    if (!candidate || !isLocalPathPluginEntry(entry)) return false;

    let localPath: string;
    try {
        if (isFileUrl(candidate)) {
            localPath = fileURLToPath(candidate);
        } else {
            // A `~` entry is home-relative; any other relative entry is relative to the project
            // whose config declares it.
            localPath = resolve(baseDir, expandHomePrefix(candidate));
        }

        if (statSync(localPath).isFile()) localPath = dirname(localPath);
        const root = parsePath(localPath).root;
        while (localPath !== root) {
            const packagePath = resolve(localPath, "package.json");
            if (existsSync(packagePath)) {
                const pkg = JSON.parse(readRegularFileSync(packagePath)) as { name?: unknown };
                return pkg.name === PLUGIN_NAME;
            }
            localPath = dirname(localPath);
        }
    } catch {
        // An unreadable or unresolved path cannot prove that our plugin is installed.
    }
    return false;
}

/**
 * Returns false for `file://` entries so dev paths are not classified as
 * "the published plugin". Use `isDevPathPluginEntry` for that detection.
 */
export function matchesPluginEntry(entry: unknown, pkgName: string): boolean {
    let candidate: string | null = null;
    if (typeof entry === "string") candidate = entry;
    else if (Array.isArray(entry) && typeof entry[0] === "string") candidate = entry[0];
    if (!candidate) return false;
    if (isFileUrl(candidate)) return false;
    // The matcher uses the final `@` so scoped package names retain their scope.
    const at = candidate.lastIndexOf("@");
    const head = at > 0 ? candidate.slice(0, at) : candidate;
    return head === pkgName;
}
