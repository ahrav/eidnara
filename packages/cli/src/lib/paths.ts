import { existsSync, lstatSync, statSync } from "node:fs";
import os from "node:os";
import { dirname, isAbsolute, join } from "node:path";
import { eidnaraUserConfigBasePath } from "@eidnara/opencode/config/config-paths";
import { findTierFile } from "@eidnara/opencode/config/fold-authority";
import { openCodeConfigDirs } from "@eidnara/opencode/shared/opencode-config-dir";

// ============================================================================
// OpenCode paths
// ============================================================================

export interface ConfigPaths {
    configDir: string;
    /* */
    opencodeConfig: string;
    opencodeConfigFormat: "json" | "jsonc" | "none";
    /** Absent when the environment provides no absolute home, so no user tier exists to read or write. */
    eidnaraConfig: string | undefined;
    /* */
    omoConfig: string | null;
    tuiConfig: string;
    tuiConfigFormat: "json" | "jsonc" | "none";
}

/**
 *
 */
export function getOpenCodeConfigDir(): string {
    const envDir = process.env.OPENCODE_CONFIG_DIR?.trim();
    if (envDir) return envDir;
    if (process.platform === "win32") {
        return join(os.homedir(), ".config", "opencode");
    }
    // XDG requires an absolute value; a relative one would resolve against this process's cwd.
    const xdgConfig = process.env.XDG_CONFIG_HOME;
    return join(
        xdgConfig && isAbsolute(xdgConfig) ? xdgConfig : join(os.homedir(), ".config"),
        "opencode",
    );
}

function findOmoConfig(configDir: string): string | null {
    const locations = [
        join(configDir, "oh-my-openagent.jsonc"),
        join(configDir, "oh-my-openagent.json"),
        join(configDir, "oh-my-opencode.jsonc"),
        join(configDir, "oh-my-opencode.json"),
    ];
    for (const loc of locations) {
        if (existsSync(loc)) return loc;
    }
    return null;
}

/**
 * A dangling symlink counts as a present config entry. Writes follow the link to
 * its target, so selecting the link keeps a dotfile-managed config in place
 * instead of creating a higher-precedence sibling that shadows it.
 */
function configEntryPresent(path: string): boolean {
    try {
        return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
    } catch {
        return false;
    }
}

/** Setup writes to the directory that stands for `configDir` where none is given. */
export function detectConfigPaths(configDir = getOpenCodeConfigDir()): ConfigPaths {
    let opencodeConfig: string;
    let opencodeConfigFormat: "json" | "jsonc" | "none";
    let tuiConfig: string;
    let tuiConfigFormat: "json" | "jsonc" | "none";

    const jsoncPath = join(configDir, "opencode.jsonc");
    const jsonPath = join(configDir, "opencode.json");
    if (configEntryPresent(jsoncPath)) {
        opencodeConfig = jsoncPath;
        opencodeConfigFormat = "jsonc";
    } else if (configEntryPresent(jsonPath)) {
        opencodeConfig = jsonPath;
        opencodeConfigFormat = "json";
    } else {
        // New installations use JSONC so users can add comments without later creating a higher-precedence config.
        opencodeConfig = jsoncPath;
        opencodeConfigFormat = "none";
    }

    const tuiJsoncPath = join(configDir, "tui.jsonc");
    const tuiJsonPath = join(configDir, "tui.json");
    if (configEntryPresent(tuiJsoncPath)) {
        // OpenCode gives tui.jsonc precedence over tui.json, so write to an existing tui.jsonc.
        tuiConfig = tuiJsoncPath;
        tuiConfigFormat = "jsonc";
    } else if (configEntryPresent(tuiJsonPath)) {
        tuiConfig = tuiJsonPath;
        tuiConfigFormat = "json";
    } else {
        // New installations use tui.jsonc so users can add comments without later creating a higher-precedence tui.jsonc.
        tuiConfig = tuiJsoncPath;
        tuiConfigFormat = "none";
    }

    return {
        configDir,
        opencodeConfig,
        opencodeConfigFormat,
        eidnaraConfig: getSharedUserConfigPath(),
        omoConfig: findOmoConfig(configDir),
        tuiConfig,
        tuiConfigFormat,
    };
}

/**
 * The files that `detectConfigPaths` picks in each user directory that OpenCode reads. They are `paths` alone, unless
 * `OPENCODE_CONFIG_DIR` names a directory beside the person's own, in which case the person's files come first.
 */
export function userConfigPaths(paths: ConfigPaths): ConfigPaths[] {
    const { own, named } = paths.configDir === "" ? {} : openCodeConfigDirs();
    return own && named ? [detectConfigPaths(own), paths] : [paths];
}

/**
 * The files called `name` that doctor looks into. Of two directories it looks into both siblings of each, as OpenCode
 * does, and of one into the one that counts for setup.
 */
export function userConfigFiles(name: "opencode" | "tui", users: ConfigPaths[]) {
    return users.flatMap((user) => {
        const path = user[`${name}Config`];
        const json = join(user.configDir, `${name}.json`);
        const both = users.length > 1 && json !== path && configEntryPresent(json);
        const file = { path, present: user[`${name}ConfigFormat`] !== "none" };
        return both ? [{ path: json, present: true }, file] : [file];
    });
}

// ============================================================================
// Pi paths
// ============================================================================

/**
 * The home the harnesses themselves resolve: `os.homedir()` on Windows (which reads `USERPROFILE`),
 * `HOME` first elsewhere. Throws unless the result is absolute: every caller builds config or
 * binary paths from it, and a cwd-relative `.pi/bin/pi` would let a checkout supply the binary
 * setup runs.
 */
export function envFirstHomeDir(): string {
    const home = process.platform === "win32" ? undefined : process.env.HOME?.trim();
    if (home && isAbsolute(home)) return home;
    // A relative `HOME` would resolve against the working directory, and Bun's `os.homedir()`
    // echoes the same variable, so the passwd entry comes first and the result is checked.
    let fallback: string;
    try {
        fallback = process.platform === "win32" ? os.homedir() : os.userInfo().homedir;
    } catch {
        try {
            fallback = os.homedir();
        } catch (error) {
            throw new Error(
                "No home directory: set HOME to an absolute path so harness paths can be resolved.",
                { cause: error },
            );
        }
    }
    if (!isAbsolute(fallback)) {
        throw new Error(
            `Relative home directory ${JSON.stringify(fallback)}: set HOME to an absolute path so harness paths cannot resolve under the working directory.`,
        );
    }
    return fallback;
}

/** The home for executable probes: `undefined` when no absolute home exists, so probes skip home-relative candidates instead of aborting detection. */
export function absoluteHomeDir(): string | undefined {
    try {
        return envFirstHomeDir();
    } catch {
        return undefined;
    }
}

/* */
export function getPiAgentDir(): string {
    const envDir = process.env.PI_CODING_AGENT_DIR?.trim();
    if (envDir) return envDir;
    return join(envFirstHomeDir(), ".pi", "agent");
}

/** Doctors probe this before building user-level paths so a missing home degrades to a reported failure instead of aborting the run. */
export function hasHomeDir(): boolean {
    return absoluteHomeDir() !== undefined;
}

/** Without a home directory or `PI_CODING_AGENT_DIR`, `getPiAgentDir()` has no base a doctor may inspect or write. */
export function hasPiAgentDir(): boolean {
    return Boolean(process.env.PI_CODING_AGENT_DIR?.trim()) || hasHomeDir();
}

/** Pi session JSONL root (`<agentDir>/sessions`). */
export function getPiSessionsRoot(): string {
    return join(getPiAgentDir(), "sessions");
}

/* */
export function getPiCacheRoot(): string {
    return join(dirname(getPiAgentDir()), "cache");
}

/** Why a configuration file that `leadsNowhere` cannot be read. */
export const NO_TARGET = "a link that stands there, or at a directory above it, has no target";

/**
 * Shared Eidnara user config, independent of any harness agent settings dir; `undefined` when the environment provides no
 * absolute home. It is the file that the loaders and the daemon choose, also where that one cannot be looked at, and
 * `eidnara.jsonc` for a user who has none. Under a home with a `homeFault` none of them reads it.
 */
export function getSharedUserConfigPath(): string | undefined {
    const base = eidnaraUserConfigBasePath();
    return base === undefined ? undefined : (findTierFile(base) ?? `${base}.jsonc`);
}

/**
 * Pi persists extension package sources in `settings.json`'s `packages` array.
 */
export function getPiUserExtensionsPath(): string {
    return join(getPiAgentDir(), "settings.json");
}

// ============================================================================
// ============================================================================

export {
    getEidnaraHistorySummarizerDir,
    getEidnaraLogPath,
} from "@eidnara/opencode/shared/data-path";

/* */
export function isDir(path: string): boolean {
    try {
        return statSync(path).isDirectory();
    } catch {
        return false;
    }
}
