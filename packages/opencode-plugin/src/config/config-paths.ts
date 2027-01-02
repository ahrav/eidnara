import { existsSync, lstatSync, statSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";

import { followParents } from "./variable";

const CONFIG_FILE_BASENAME = "eidnara";

export const MAX_CONFIG_TIER_BYTES = 1 << 20;

/**
 * The variable that names the configuration home, and its value as the environment holds it. Only an absolute one yields a
 * user tier: a relative one would resolve against the process CWD, and an unset or empty home does not fall back to the
 * passwd entry. With `withoutXdg` the answer is as if `XDG_CONFIG_HOME` were not set.
 */
function givenHome(withoutXdg = false): { variable: string; path: string } | undefined {
    const homes = process.platform === "win32" ? ["USERPROFILE", "HOME"] : ["HOME"];
    for (const variable of withoutXdg ? homes : ["XDG_CONFIG_HOME", ...homes]) {
        const path = process.env[variable];
        if (path && isAbsolute(path)) return { variable, path };
    }
    return undefined;
}

/** The user's file below the home that `variable` names, without its extension. */
function below(variable: string): string {
    return join(variable === "XDG_CONFIG_HOME" ? "" : ".config", "eidnara", CONFIG_FILE_BASENAME);
}

export function eidnaraUserConfigBasePath(): string | undefined {
    const home = givenHome();
    return home && join(followParents(home.path), below(home.variable));
}

/** The file that would be the user's if `XDG_CONFIG_HOME` were not set, also where it is the one that is read; `undefined` where none is there or that home has a fault. */
export function fileUnderOwnHome(): string | undefined {
    const home = homeFault(true) ? undefined : givenHome(true);
    return home && findTierFile(join(followParents(home.path), below(home.variable)));
}

/**
 * Why no user's file is read under the home, also where one stands at the path that {@link eidnaraUserConfigBasePath}
 * gives; `undefined` where one is. A name that is no UTF-8 reaches a process with U+FFFD in the place of its bytes, which
 * spells another directory, and a name that itself spells U+FFFD cannot be told from it. A `..` from a directory that is
 * not there, from a link that leads nowhere, or from one that cannot be searched is no path to the operating system, and
 * {@link followParents} folds it. The daemon reads no file there either (`home_fault` in `crates/daemon/src/config.rs`,
 * or the open that fails). `file` names the user's file by the variable, since the path would name another.
 */
export function homeFault(withoutXdg = false): { file: string; sentence: string } | undefined {
    const home = givenHome(withoutXdg);
    if (home === undefined) return undefined;
    const { variable, path } = home;
    const upwards = /^.*\/\.\.(?=\/|$)/s.exec(path)?.[0];
    let why: string;
    if (path.includes("\uFFFD"))
        why = `the name of the directory that \`${variable}\` gives is not UTF-8. Memory is off until it is.`;
    else if (upwards !== undefined && !existsSync(upwards))
        why = `the path that \`${variable}\` gives goes up with \`..\` from a directory that is not there. Memory is off until that directory exists or the \`..\` is gone.`;
    else return undefined;
    return {
        file: `$${variable}/${below(variable)}.jsonc`,
        sentence: `Eidnara did not read your configuration: ${why}`,
    };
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

/**
 * By when the last change of the user's own file was over, in epoch milliseconds: of the file, or of a link on the way to it.
 * As in the daemon (`last_change` in `crates/daemon/src/config.rs`), a stamp lies up to 20 ms behind the clock, and one of
 * whole seconds alone up to a second more, and a file that is gone shows no change, which is 0. `undefined` where a part of
 * the way cannot be looked at. A link ahead of a `..` is not seen, since the path is given without them.
 */
export function userFileChangedBy(): number | undefined {
    const file = resolveEidnaraUserConfigPath();
    if (file === undefined) return undefined;
    const options = { bigint: true, throwIfNoEntry: false } as const;
    const endOf = ({ ctimeNs }: { ctimeNs: bigint }) =>
        Number(ctimeNs / 1_000_000n) + (ctimeNs % 1_000_000_000n === 0n ? 1_020 : 20);
    try {
        const found = statSync(file, options);
        let changedBy = found ? endOf(found) : 0;
        for (let entry = file; ; entry = dirname(entry)) {
            const link = lstatSync(entry, options);
            if (link?.isSymbolicLink()) changedBy = Math.max(changedBy, endOf(link));
            if (entry === dirname(entry)) return changedBy;
        }
    } catch {
        return undefined;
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
