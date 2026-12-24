import { existsSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, parse as parsePath, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { pluginEntriesOutside } from "@eidnara/opencode/shared/conflict-detector";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { installedPackageDir } from "../lib/installed-package";
import { readJsoncLenient } from "../lib/jsonc-config";
import { detectOpenCode } from "../lib/opencode-detect";
import { type ConfigPaths, envFirstHomeDir } from "../lib/paths";
import type { HarnessAdapter } from "./types";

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
 *
 * `baseDir` is the directory of the config that declares the entry, by the path under which OpenCode names
 * that file: a link's own directory and not its target's.
 */
export function isDevPathPluginEntry(entry: unknown, baseDir: string): boolean {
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
            // A `~` entry is home-relative; any other relative entry lies beside its config.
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
    // OpenCode reads `npm:<package>` as the package itself.
    candidate = candidate.replace(/^npm:/, "");
    // The matcher uses the final `@` so scoped package names retain their scope.
    const at = candidate.lastIndexOf("@");
    const head = at > 0 ? candidate.slice(0, at) : candidate;
    return head === pkgName;
}

/**
 * The other configs that name this package by its npm name, which `setup` leaves as they are: every layer of
 * OpenCode's but the user's file that setup edits, and the `tui.json` beside a `tui.jsonc`.
 */
export function packageNameSources(
    { opencodeConfig, tuiConfig }: Pick<ConfigPaths, "opencodeConfig" | "tuiConfig">,
    directory: string,
): string[] {
    const declared = pluginEntriesOutside(directory, opencodeConfig);
    if (tuiConfig.endsWith(".jsonc")) {
        const source = tuiConfig.replace(/c$/, "");
        const { plugin } = readJsoncLenient(source).value;
        for (const entry of Array.isArray(plugin) ? plugin : []) {
            declared.push({ entry, source, baseDir: dirname(source) });
        }
    }
    const named = declared.filter(({ entry }) => matchesPluginEntry(entry, PLUGIN_NAME));
    return [...new Set(named.map(({ source }) => source))];
}
