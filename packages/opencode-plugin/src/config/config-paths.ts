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

function configHome(): string | undefined {
    const xdg = absoluteOrUndefined(process.env.XDG_CONFIG_HOME);
    if (xdg) return xdg;
    const home = homeDir();
    return home === undefined ? undefined : join(home, ".config");
}

export function eidnaraUserConfigBasePath(): string | undefined {
    const home = configHome();
    return home === undefined ? undefined : join(home, "eidnara", CONFIG_FILE_BASENAME);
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
    const unseen: string[] = [];
    for (const path of [`${basePath}.jsonc`, `${basePath}.json`]) {
        try {
            lstatSync(path);
            return path;
        } catch (error) {
            if (!isMissingTier(error, path)) unseen.push(path);
        }
    }
    return unseen[0];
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
