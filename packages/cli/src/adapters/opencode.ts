import { existsSync, lstatSync, type PathLike, realpathSync, statSync } from "node:fs";
import { basename, dirname, isAbsolute, join, parse as parsePath, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { isPluginEntry } from "@eidnara/opencode/shared/conflict-detector";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { stringify as stringifyJsonc } from "comment-json";
import { resolveLinkTarget, writeFileAtomic } from "../lib/atomic-write";
import { ensureParentDir } from "../lib/fs-utils";
import { installedPackageDir, otherInstall } from "../lib/installed-package";
import { readJsoncConfig, readJsoncConfigForUpdate } from "../lib/jsonc-config";
import { detectOpenCode } from "../lib/opencode-detect";
import { detectConfigPaths, envFirstHomeDir, getEidnaraLogPath } from "../lib/paths";
import type { HarnessAdapter, HarnessConfigPaths, PluginEntryResult } from "./types";

const PLUGIN_NAME = "@eidnara/opencode";

/**
 * The plugin entry setup writes: the `file://` URL of the `@eidnara/opencode` package directory
 * installed beside this CLI. OpenCode reads that directory's `package.json` and loads `main` as the
 * server plugin and `exports["./tui"]` as the TUI plugin, so one URL serves `opencode.json` and
 * `tui.json`. OpenCode resolves a bare package name from the npm registry, where the package is not
 * published, so the entry names the installed files.
 */
export function installedPluginEntry(moduleUrl: string = import.meta.url): string {
    return pathToFileURL(
        installedPackageDir(PLUGIN_NAME, ["opencode", "opencode-plugin"], moduleUrl),
    ).href;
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
        return plugin.some((entry) => isDevPathPluginEntry(entry, paths.configDir));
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
            const existingDevIdx = plugin.findIndex((e) => devPathPluginRoot(e, paths.configDir));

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
        candidate.startsWith(".") ||
        /^~[\\/]/.test(candidate)
    );
}

/** OpenCode expands a leading `~` in a plugin path to the home directory. */
function expandHomePrefix(path: string): string {
    return /^~[\\/]/.test(path) ? join(envFirstHomeDir(), path.slice(2)) : path;
}

/**
 * The package directory of a local plugin entry, only when its nearest package.json identifies the
 * OpenCode Eidnara package. A basename substring is not sufficient: paths
 * such as `eidnara-theme` must not suppress the real plugin registration. Where an entry is a link to a
 * file, OpenCode loads the package beside the link if its manifest names an entry point of a server
 * plugin, and else the file that the link leads to.
 */
export function devPathPluginRoot(entry: unknown, baseDir: string, isThere = existsSync) {
    const candidate =
        typeof entry === "string"
            ? entry
            : Array.isArray(entry) && typeof entry[0] === "string"
              ? entry[0]
              : null;
    if (!candidate || !isLocalPathPluginEntry(entry)) return undefined;

    let localPath: string;
    try {
        if (isFileUrl(candidate)) {
            localPath = fileURLToPath(candidate);
        } else {
            // A `~` entry is home-relative; OpenCode resolves any other relative entry beside the file
            // that holds it, and one of `OPENCODE_CONFIG_CONTENT` in the directory it runs in.
            localPath = resolve(baseDir, expandHomePrefix(candidate));
        }

        if (lstatSync(localPath).isSymbolicLink() && statSync(localPath).isFile()) {
            const beside = join(dirname(localPath), "package.json");
            const manifest = existsSync(beside) ? JSON.parse(readRegularFileSync(beside)) : {};
            if (!(manifest.main || manifest.exports?.["./server"]))
                localPath = realpathSync(localPath);
        }
        if (statSync(localPath).isFile()) localPath = dirname(localPath);
        const root = parsePath(localPath).root;
        while (localPath !== root) {
            const packagePath = resolve(localPath, "package.json");
            if (isThere(packagePath)) {
                const pkg = JSON.parse(readRegularFileSync(packagePath)) as { name?: unknown };
                return pkg.name === PLUGIN_NAME ? localPath : undefined;
            }
            localPath = dirname(localPath);
        }
    } catch {
        // An unreadable or unresolved path cannot prove that our plugin is installed.
    }
    return undefined;
}

export function isDevPathPluginEntry(entry: unknown, baseDir: string): boolean {
    return devPathPluginRoot(entry, baseDir) !== undefined;
}

/**
 * The package directory of an entry of which OpenCode loads nothing, since the file that the manifest names for the sidebar
 * or for the server plugin is not there. An entry that names a module itself needs no such file.
 */
export function unbuiltPluginRoot(entry: unknown, baseDir: string, isSidebar: boolean) {
    const root = devPathPluginRoot(entry, baseDir);
    if (root === undefined) return undefined;
    const name = String(Array.isArray(entry) ? entry[0] : entry);
    const isBeside = existsSync(join(root, basename(name)));
    if (/\.[cm]?[jt]sx?$/.test(name) && !isBeside) return undefined;
    const { main, exports } = JSON.parse(readRegularFileSync(join(root, "package.json")));
    const sidebar = exports?.["./tui"]?.import ?? exports?.["./tui"];
    const file = isSidebar ? sidebar : main || "index.js";
    return typeof file === "string" && existsSync(join(root, file)) ? undefined : root;
}

/**
 * `otherInstall` of each entry for this package in `plugins`, the list of a file in `baseDir`. OpenCode refuses a file
 * whose list holds an entry of another shape and loads nothing of it, so there is none then.
 */
export function otherPluginInstalls(plugins: unknown, baseDir: string) {
    if (!Array.isArray(plugins) || !plugins.every(isPluginEntry)) return [];
    // A manifest that may not be looked up throws here, so no package above it is named in its place.
    const isThere = (path: PathLike) => lstatSync(path, { throwIfNoEntry: false }) !== undefined;
    return plugins.flatMap((entry) => {
        const root = devPathPluginRoot(entry, baseDir, isThere);
        return (root && otherInstall(root, () => fileURLToPath(installedPluginEntry()))) || [];
    });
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
    // OpenCode reads `npm:<package>` as the package itself.
    candidate = candidate.replace(/^npm:/, "");
    // The matcher uses the final `@` so scoped package names retain their scope.
    const at = candidate.lastIndexOf("@");
    const head = at > 0 ? candidate.slice(0, at) : candidate;
    return head === pkgName;
}
