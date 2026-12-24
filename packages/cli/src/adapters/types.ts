export type HarnessKind = "opencode" | "pi";

export interface HarnessConfigPaths {
    /** configDir identifies the primary configuration directory. */
    configDir: string;
    pluginConfigPath: string;
    /** Absent when the environment provides no absolute home, so no user tier exists to read or write. */
    eidnaraConfigPath: string | undefined;
    /**
     * secondaryConfigPath is null when the harness has no equivalent.
     */
    secondaryConfigPath: string | null;
}

export interface PluginEntryResult {
    ok: boolean;
    action: "added" | "updated" | "already_present" | "error";
    /** message provides a human-readable result summary. */
    message: string;
    configPath: string;
    /** Puts the file back as it was. Throws where it no longer holds what the registration wrote. */
    undo?: () => void;
}

export interface HarnessAdapter {
    readonly kind: HarnessKind;
    readonly displayName: string;
    readonly pluginPackageName: string;

    isInstalled(): boolean;

    hasPluginEntry(): boolean;

    /** getConfigPaths remains callable when the harness is not installed. */
    getConfigPaths(): HarnessConfigPaths;

    /** ensurePluginEntry is idempotent. */
    ensurePluginEntry(): Promise<PluginEntryResult>;

    getLogPath(): string;
}
