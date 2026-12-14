import { isAbsolute, join } from "node:path";
import { detectConfigFile } from "../shared/jsonc-parser";
import { readPastedTextReading } from "./pasted-text-reading";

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

/** The environment value the user configuration base is taken from, as it was written. */
function configHomeVariable(): string | undefined {
    return absoluteOrUndefined(process.env.XDG_CONFIG_HOME) ?? homeDir();
}

export function eidnaraUserConfigBasePath(): string | undefined {
    const home = configHome();
    return home === undefined ? undefined : join(home, "eidnara", CONFIG_FILE_BASENAME);
}

/**
 * What a capture request and a transform request say of this plugin's user configuration: the
 * base it reads its own user file under (`user_config_base`), no field when there is no user
 * tier, and its own reading of `memory.pasted_text.enabled` in that file
 * (`pasted_text_reading`, {@link readPastedTextReading}). The daemon compares the base with
 * its own and takes the reading as a restriction on its own read, on each such request: equal
 * base text does not show that the two read one file, and the daemon opens no path a client
 * names.
 */
export function userConfigFields(): {
    user_config_base?: string;
    pasted_text_reading: ReturnType<typeof readPastedTextReading>;
} {
    const base = eidnaraUserConfigBasePath();
    const pasted_text_reading = readPastedTextReading(base, configHomeVariable());
    return base === undefined
        ? { pasted_text_reading }
        : { user_config_base: base, pasted_text_reading };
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
