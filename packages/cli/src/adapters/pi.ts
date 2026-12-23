import { dirname } from "node:path";
import { stringify as stringifyJsonc } from "comment-json";
import { resolveLinkTarget, writeFileAtomic } from "../lib/atomic-write";
import { readJsoncConfig, readJsoncConfigForUpdate } from "../lib/jsonc-config";
import {
    getEidnaraLogPath,
    getPiAgentDir,
    getPiUserExtensionsPath,
    getSharedUserConfigPath,
} from "../lib/paths";
import {
    detectPiBinary,
    eidnaraPiPackageEntry,
    installedPiPackage,
    PI_PACKAGE_NAME,
} from "../lib/pi-helpers";
import type { HarnessAdapter, HarnessConfigPaths, PluginEntryResult } from "./types";

/**
 * Leaves the settings file with an entry that Pi loads. A local entry of the user's that loads is
 * kept as it is. Without one, the package installed beside this CLI takes the place of the first
 * entry that Pi cannot load, or is added. Every other entry that Pi cannot load is removed.
 */
export function ensurePiPackageEntry(
    settingsPath: string,
    packageDir: () => string = installedPiPackage,
): PluginEntryResult {
    try {
        const file = resolveLinkTarget(settingsPath);
        const settings = readJsoncConfigForUpdate(file) as PiSettingsLike;
        if (settings.packages !== undefined && !Array.isArray(settings.packages)) {
            throw new Error("`packages` is not an array; refusing to replace it");
        }
        const packages = settings.packages ?? [];
        // Pi resolves a relative path against the directory that names the settings file.
        const baseDir = dirname(settingsPath);
        const entries = packages.map((entry) => eidnaraPiPackageEntry(entry, baseDir));
        const loaded = entries.find((entry) => entry?.state === "loads");
        const dead = entries.flatMap((entry, index) =>
            entry && entry.state !== "loads" ? [{ index, where: entry.where }] : [],
        );
        if (loaded && dead.length === 0) {
            return {
                ok: true,
                action: "already_present",
                message: `${PI_PACKAGE_NAME} is already registered at ${loaded.where} in ${settingsPath}.`,
                configPath: settingsPath,
            };
        }

        const deadSources = dead.map((entry) => entry.where).join(", ");
        let message = `Removed ${deadSources} beside ${loaded?.where} in ${settingsPath}.`;
        if (!loaded) {
            const source = packageDir();
            const replaced = dead.shift();
            message = replaced
                ? `Replaced ${deadSources} with ${source} in ${settingsPath}.`
                : `Added ${source} to ${settingsPath}.`;
            const entry = replaced && packages[replaced.index];
            if (replaced === undefined) {
                packages.push(source);
            } else if (typeof entry === "object") {
                // The object form carries the user's filters, so its source alone changes.
                Object.assign(entry as object, { source });
            } else {
                packages[replaced.index] = source;
            }
        }
        // Splicing in place preserves comments that comment-json attaches to the other entries.
        for (const { index } of dead.reverse()) packages.splice(index, 1);
        settings.packages = packages;
        writeFileAtomic(file, `${stringifyJsonc(settings, null, 2)}\n`);
        return {
            ok: true,
            action: deadSources ? "updated" : "added",
            message,
            configPath: settingsPath,
        };
    } catch (err) {
        return {
            ok: false,
            action: "error",
            message: `Failed to update ${settingsPath}: ${(err as Error).message}`,
            configPath: settingsPath,
        };
    }
}

export class PiAdapter implements HarnessAdapter {
    readonly kind = "pi" as const;
    readonly displayName = "Pi";
    readonly pluginPackageName = PI_PACKAGE_NAME;

    isInstalled(): boolean {
        return detectPiBinary() !== null;
    }

    hasPluginEntry(): boolean {
        const settings = readPiSettings();
        if (!settings) return false;
        const packages = Array.isArray(settings.packages) ? settings.packages : [];
        return packages.some(
            (entry) => eidnaraPiPackageEntry(entry, getPiAgentDir())?.state === "loads",
        );
    }

    getConfigPaths(): HarnessConfigPaths {
        const dir = getPiAgentDir();
        return {
            configDir: dir,
            pluginConfigPath: getPiUserExtensionsPath(),
            eidnaraConfigPath: getSharedUserConfigPath(),
            secondaryConfigPath: null,
        };
    }

    async ensurePluginEntry(): Promise<PluginEntryResult> {
        return ensurePiPackageEntry(getPiUserExtensionsPath());
    }

    getLogPath(): string {
        return getEidnaraLogPath("pi");
    }
}

interface PiSettingsLike {
    packages?: unknown[];
    [k: string]: unknown;
}

function readPiSettings(): PiSettingsLike | null {
    const result = readJsoncConfig(getPiUserExtensionsPath());
    return result.kind === "parsed" ? (result.value as PiSettingsLike) : null;
}
