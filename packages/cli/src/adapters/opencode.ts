import { accessSync, constants, existsSync, realpathSync, statSync } from "node:fs";
import { dirname, extname, isAbsolute, join, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { stringify as stringifyJsonc } from "comment-json";
import { resolveLinkTarget, writeFileAtomic } from "../lib/atomic-write";
import { ensureParentDir } from "../lib/fs-utils";
import { installedPackageDir, otherInstall, packageName } from "../lib/installed-package";
import { readJsoncConfig, readJsoncConfigForUpdate } from "../lib/jsonc-config";
import { detectOpenCode } from "../lib/opencode-detect";
import { detectConfigPaths, envFirstHomeDir, getEidnaraLogPath } from "../lib/paths";
import { escapeControls } from "../lib/terminal-text";
import type { HarnessAdapter, HarnessConfigPaths, PluginEntryResult } from "./types";

export const PLUGIN_NAME = "@eidnara/opencode";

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
                    message: `Removed the package-name entry beside ${pluginSpec(plugin[existingDevIdx])} in ${target}.`,
                    configPath: target,
                };
            }

            return {
                ok: true,
                action: "already_present",
                message: `Plugin already present (${pluginSpec(plugin[existingDevIdx])}) in ${target}.`,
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

/** What an entry names, without its options, of which no line says anything. */
export function pluginSpec(entry: unknown): string | undefined {
    const spec = Array.isArray(entry) ? entry[0] : entry;
    return typeof spec === "string" ? spec : undefined;
}

export function isLocalPathPluginEntry(entry: unknown): boolean {
    const candidate = pluginSpec(entry);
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
 * `text` as OpenCode 1.19.6 replaces its `{env:NAME}` and then its `{file:path}`, whose path stands beside the
 * configuration file. Behind `//` at the start of a line it reads no file. A file that cannot be read makes OpenCode
 * refuse a server's configuration, so this throws then; in a sidebar's it stands for nothing. What this gives is for a
 * look at the disk alone, since a line prints no value of a variable and no content of a file: see `shownRoot`.
 */
export function expandTokens(text: string, baseDir: string, kind: PluginKind): string {
    const read = (path: string) => {
        try {
            const file = resolve(baseDir, expandHomePrefix(path));
            return readRegularFileSync(file, MAX_CONFIG_TIER_BYTES).trim();
        } catch {
            if (kind === "server") throw new Error("A file that a token names cannot be read.");
            return "";
        }
    };
    const given = text.replace(/\{env:([^}]+)\}/g, (_, name: string) => process.env[name] ?? "");
    return given.replace(/\{file:([^}]+)\}/g, (token, path: string, at: number) => {
        const line = given.slice(given.lastIndexOf("\n", at) + 1, at);
        return line.trimStart().startsWith("//") ? token : read(path);
    });
}

export function hasToken(spec: string): boolean {
    return /\{(env|file):[^}]+\}/.test(spec);
}

/** `root` for a line to print, or the entry as it is written where a variable or a file gave the path. */
export function shownRoot(spec: string, root: string): string {
    return escapeControls(hasToken(spec) ? spec : root);
}

/** The object whose `plugin` list OpenCode goes by in a sidebar's file: a list on top, an empty one too, goes ahead of `tui`'s. */
export function sidebarOf<T>(config: T): T | Record<string, unknown> {
    const { plugin, tui }: Record<string, unknown> = isRecord(config) ? config : {};
    return plugin === undefined && isRecord(tui) ? tui : config;
}

export type PluginKind = "server" | "tui";

/** What a directory without a package.json loads, the first that is there. */
const INDEX_FILES = ["index.ts", "index.tsx", "index.js", "index.mjs", "index.cjs"];

/** The module that a manifest names for a plugin of this kind, as OpenCode reads it. */
function manifestModule({ exports, main }: Record<string, unknown>, kind: PluginKind) {
    const value = isRecord(exports) ? exports[`./${kind}`] : undefined;
    const named = isRecord(value) ? [value.import, value.default] : [value];
    const ofServer = kind === "server" && typeof main === "string" && main.trim();
    return named.find((it) => typeof it === "string") || ofServer;
}

/** A manifest that cannot be read names no module, and OpenCode goes on without it. */
function readManifest(directory: string) {
    try {
        return JSON.parse(readRegularFileSync(join(directory, "package.json")));
    } catch {
        return {};
    }
}

/**
 * The nearest package above a file. A build's own package.json can be without a name and say only a module type. One
 * that cannot be read throws, so no package above it is named in its place.
 */
function packageAbove(file: string): string | undefined {
    for (let at = dirname(file); at !== dirname(at); at = dirname(at)) {
        const path = join(at, "package.json");
        if (existsSync(path) && JSON.parse(readRegularFileSync(path)).name) return at;
    }
    return undefined;
}

/**
 * The path that OpenCode goes by, with the index file in the place of a directory that is no package. It resolves a
 * relative entry beside the file that holds it, and one of `OPENCODE_CONFIG_CONTENT` where it runs.
 */
function entryPath(spec: string, baseDir: string): string {
    const path = isFileUrl(spec) ? fileURLToPath(spec) : resolve(baseDir, expandHomePrefix(spec));
    if (!statSync(path, { throwIfNoEntry: false })?.isDirectory()) return path;
    if (existsSync(join(path, "package.json"))) return path;
    const files = INDEX_FILES.map((name) => join(path, name));
    return files.find(existsSync) ?? files[0];
}

/**
 * The package directory of a local entry of OpenCode's plugins of this kind, only where the package.json of what
 * OpenCode loads names the Eidnara package. A basename is not sufficient: a path such as `eidnara-theme` must not
 * suppress the real registration. The steps are those of OpenCode 1.19.6: a directory is a package, or stands for its
 * index file; a file loads the package beside it if that manifest names a module of the kind, and else itself. Such a
 * file is of the package that holds the real file, and where there is none, of the one that holds the written path.
 */
export function devPathPluginRoot(entry: unknown, baseDir: string, kind: PluginKind = "server") {
    try {
        const spec = expandTokens(pluginSpec(entry) ?? "", baseDir, kind);
        if (!isLocalPathPluginEntry(spec)) return undefined;
        const localPath = entryPath(spec, baseDir);
        if (statSync(localPath, { throwIfNoEntry: false })?.isDirectory())
            return packageName(localPath) === PLUGIN_NAME ? localPath : undefined;
        const beside = readManifest(dirname(localPath));
        if (manifestModule(beside, kind))
            return beside.name === PLUGIN_NAME ? dirname(localPath) : undefined;
        if (!statSync(localPath).isFile()) return undefined;
        const root = packageAbove(realpathSync(localPath)) ?? packageAbove(localPath);
        return root && packageName(root) === PLUGIN_NAME ? root : undefined;
    } catch {
        // An unreadable or unresolved path cannot prove that our plugin is installed.
    }
    return undefined;
}

export function isDevPathPluginEntry(entry: unknown, baseDir: string, kind?: PluginKind): boolean {
    return devPathPluginRoot(entry, baseDir, kind) !== undefined;
}

/**
 * What the files show of an entry: that OpenCode loads the plugin by it, that the module to load is not there, or
 * neither.
 */
export type PluginState = "loads" | "unbuilt" | "unknown";

/**
 * The package of an entry with its state. It loads where the module that the manifest names for the kind is a file
 * inside the package, and the entry is the package or that very file. Any other file of the package can be a plugin of
 * the other kind or none, and OpenCode also loads some names without an extension, so those stay unknown.
 */
export function openCodePlugin(entry: unknown, baseDir: string, kind: PluginKind) {
    const root = devPathPluginRoot(entry, baseDir, kind);
    if (root === undefined) return undefined;
    const path = entryPath(expandTokens(pluginSpec(entry) ?? "", baseDir, kind), baseDir);
    const manifest = readManifest(root);
    if (manifest.name !== PLUGIN_NAME) return { root, state: "unknown" } as const;
    const named = manifestModule(manifest, kind);
    const index = INDEX_FILES.find((name) => existsSync(join(root, name)));
    const module = resolve(root, named || index || "index.js");
    const isFile = path !== root && !(named && dirname(path) === root);
    let state: PluginState = "unknown";
    try {
        const [file, home] = [realpathSync(module), realpathSync(root)];
        accessSync(file, constants.R_OK);
        const isHere = file.startsWith(home + sep) && statSync(file).isFile();
        if (isHere && (!isFile || file === realpathSync(path))) state = "loads";
    } catch (error) {
        const isGone = (error as NodeJS.ErrnoException).code === "ENOENT";
        if (isGone && !isFile && extname(module) !== "") state = "unbuilt";
    }
    return { root, state };
}

export function otherPluginInstall({ root, spec }: { root?: string; spec: string }) {
    const other = root && otherInstall(root, () => fileURLToPath(installedPluginEntry()));
    return other ? { ...other, registered: shownRoot(spec, other.registered) } : undefined;
}

/**
 * Returns false for `file://` entries so dev paths are not classified as
 * "the published plugin". Use `isDevPathPluginEntry` for that detection.
 */
export function matchesPluginEntry(entry: unknown, pkgName: string): boolean {
    let candidate = pluginSpec(entry);
    if (!candidate) return false;
    if (isFileUrl(candidate)) return false;
    // OpenCode reads `npm:<package>` as the package itself.
    candidate = candidate.replace(/^npm:/, "");
    // The matcher uses the final `@` so scoped package names retain their scope.
    const at = candidate.lastIndexOf("@");
    const head = at > 0 ? candidate.slice(0, at) : candidate;
    return head === pkgName;
}
