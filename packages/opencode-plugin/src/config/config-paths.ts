import { isAbsolute, join } from "node:path";
import { detectConfigFile } from "../shared/jsonc-parser";

const CONFIG_FILE_BASENAME = "eidnara";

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

/**
 * The user configuration base this plugin reads its own user file under, as a capture request
 * and a transform request name it (`user_config_base`); no field when there is no user tier.
 * The daemon compares it with the base it reads under itself on each such request, since it
 * cannot read the consent in another client's file.
 */
export function userConfigBaseField(): { user_config_base?: string } {
    const base = eidnaraUserConfigBasePath();
    return base === undefined ? {} : { user_config_base: base };
}

export function eidnaraProjectConfigBasePath(directory: string): string {
    return join(directory, ".eidnara", CONFIG_FILE_BASENAME);
}

/** Returns an existing `.jsonc` path, then `.json`, or the `.jsonc` path for a new file; `undefined` when there is no user tier. */
export function resolveEidnaraUserConfigPath(): string | undefined {
    const base = eidnaraUserConfigBasePath();
    return base === undefined ? undefined : detectConfigFile(base).path;
}

export function resolveEidnaraProjectConfigPath(directory: string): string {
    return detectConfigFile(eidnaraProjectConfigBasePath(directory)).path;
}
