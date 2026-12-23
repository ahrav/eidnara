import {
    detectOmpBinary,
    listOmpPlugins,
    OMP_PLUGIN_PACKAGE,
    OMP_UNSUPPORTED,
} from "../lib/omp-helpers";
import {
    getEidnaraLogPath,
    getOmpAgentDir,
    getOmpPluginsLockPath,
    getSharedUserConfigPath,
} from "../lib/paths";
import type { HarnessAdapter, HarnessConfigPaths, PluginEntryResult } from "./types";

export class OmpAdapter implements HarnessAdapter {
    readonly kind = "omp" as const;
    readonly displayName = "Oh My Pi (OMP)";
    readonly pluginPackageName = OMP_PLUGIN_PACKAGE;

    isInstalled(): boolean {
        return detectOmpBinary() !== null;
    }

    hasPluginEntry(): boolean {
        const omp = detectOmpBinary();
        if (!omp) return false;
        return (
            listOmpPlugins(omp.path)?.some(
                (plugin) => plugin.name === OMP_PLUGIN_PACKAGE && plugin.enabled,
            ) ?? false
        );
    }

    getConfigPaths(): HarnessConfigPaths {
        return {
            configDir: getOmpAgentDir(),
            pluginConfigPath: getOmpPluginsLockPath(),
            eidnaraConfigPath: getSharedUserConfigPath(),
            secondaryConfigPath: null,
        };
    }

    async ensurePluginEntry(): Promise<PluginEntryResult> {
        return {
            ok: false,
            action: "error",
            message: OMP_UNSUPPORTED,
            configPath: getOmpPluginsLockPath(),
        };
    }

    getLogPath(): string {
        return getEidnaraLogPath("pi");
    }
}
