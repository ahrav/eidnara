import { existsSync, lstatSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";

const CONFIG_FILE_BASENAME = "eidnara";

export const MAX_CONFIG_TIER_BYTES = 1 << 20;

// Only an absolute home prevents user-tier paths from resolving relative to the process CWD.
function absoluteOrUndefined(value: string | undefined): string | undefined {
    return value && isAbsolute(value) ? value : undefined;
}

/** Only an absolute home from the environment yields a user tier; an unset or empty home does not fall back to the passwd entry. */
function homeDir(): string | undefined {
    const candidates =
        process.platform === "win32"
            ? [process.env.USERPROFILE, process.env.HOME]
            : [process.env.HOME];
    for (const candidate of candidates) {
        const absolute = absoluteOrUndefined(candidate);
        if (absolute) return absolute;
    }
    return undefined;
}

/** Appends as the daemon does (`user_config_base_from` in `crates/daemon/src/config.rs`). `join` folds a `..` that stands behind a link, and the path then names another directory. */
function below(home: string, path: string): string {
    return home.endsWith("/") ? `${home}${path}` : `${home}/${path}`;
}

function configHome(): string | undefined {
    const xdg = absoluteOrUndefined(process.env.XDG_CONFIG_HOME);
    if (xdg) return xdg;
    const home = homeDir();
    return home === undefined ? undefined : below(home, ".config");
}

export function eidnaraUserConfigBasePath(): string | undefined {
    const home = configHome();
    return home === undefined ? undefined : below(home, `eidnara/${CONFIG_FILE_BASENAME}`);
}

/**
 * What a loader that found no user's file says where the name of the home can be the cause. A name that is no UTF-8
 * reaches a process with U+FFFD in the place of its bytes, which spells another directory. That one can be there:
 * OpenCode makes its own configuration directory under the name it is handed, ahead of the plugins. A name in UTF-8 is
 * no cause, also where nothing stands there yet; one that itself spells U+FFFD cannot be told from the others.
 */
export function homeFault(verb: "read" | "load"): string | undefined {
    const xdg = absoluteOrUndefined(process.env.XDG_CONFIG_HOME);
    const home = xdg ?? homeDir();
    if (!home?.includes("\uFFFD")) return undefined;
    const [variable, directory] = xdg ? ["XDG_CONFIG_HOME", ""] : ["HOME", "/.config"];
    return `$${variable}${directory}/eidnara/eidnara.jsonc: failed to ${verb} config: ${variable} cannot be followed here: its name is not UTF-8`;
}

export function eidnaraProjectConfigBasePath(directory: string): string {
    return join(directory, ".eidnara", CONFIG_FILE_BASENAME);
}

/**
 * The file of a tier that a loader has to read, `.jsonc` ahead of `.json`, or `undefined` where neither is there. As in
 * the daemon (`read_discovered` in `crates/daemon/src/config.rs`), the first at which anything stands is the one, whether or
 * not it reads. A path that cannot be looked at, such as one below a directory that nobody may search, is no missing
 * file: the read of it fails and names the cause.
 */
export function findTierFile(basePath: string): string | undefined {
    for (const path of [`${basePath}.jsonc`, `${basePath}.json`]) {
        try {
            lstatSync(path);
            return path;
        } catch (error) {
            if (!isMissingTier(error, path)) return path;
        }
    }
    return undefined;
}

/** Whether `error`, by which a look at the tier file `path` or a read of it ended, says that there is no such file. */
export function isMissingTier(error: unknown, path: string): boolean {
    return (error as NodeJS.ErrnoException).code === "ENOENT" && !leadsNowhere(path);
}

/**
 * Whether the way to `path` ends at a link without a target, at the path itself or at a directory above it. The daemon
 * takes an opt-out for possible behind it, so that file does not count as missing (`leads_nowhere` in
 * `crates/daemon/src/config.rs`).
 */
export function leadsNowhere(path: string): boolean {
    for (let entry = path; ; entry = dirname(entry)) {
        try {
            return lstatSync(entry).isSymbolicLink() && !existsSync(entry);
        } catch {
            if (entry === dirname(entry)) return false;
        }
    }
}

/** The path that {@link findTierFile} gives, or the `.jsonc` path for a new file; `undefined` when there is no user tier. */
export function resolveEidnaraUserConfigPath(): string | undefined {
    const base = eidnaraUserConfigBasePath();
    return base === undefined ? undefined : tierPath(base);
}

export function resolveEidnaraProjectConfigPath(directory: string): string {
    return tierPath(eidnaraProjectConfigBasePath(directory));
}

function tierPath(basePath: string): string {
    return findTierFile(basePath) ?? `${basePath}.jsonc`;
}
