import { readFileSync, realpathSync, statSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";

import { MAX_CONFIG_TIER_BYTES } from "./config-paths";
import { shownFilePath, writesPrincipal } from "./schema/eidnara";

/** The text of the file at `path`, or `undefined` where no regular file of a tier's size stands there. */
function tierText(path: string): string | undefined {
    try {
        const stat = statSync(path);
        if (!stat.isFile() || stat.size > MAX_CONFIG_TIER_BYTES) return undefined;
        return readFileSync(path, "utf8");
    } catch {
        return undefined;
    }
}

function isSameFile(left: string, right: string | undefined): boolean {
    if (right === undefined) return false;
    try {
        return realpathSync(left) === realpathSync(right);
    } catch {
        return false;
    }
}

/** What follows where a name was written and none is in force. A session's start says it with every such warning. */
export const NO_NAME_IN_FORCE =
    "No name is in force, so what you state is stored as the project's.";

/**
 * One warning for each file that writes a `principal` where no loader looks: the `eidnara.json` beside the
 * `eidnara.jsonc` that is read, and the user's file under `$HOME/.config` where `XDG_CONFIG_HOME` names another home.
 * `read` is the user's file that the loader went by, or `undefined` where it found none. A loader asks only where no
 * name is in force: whoever wrote the name there takes it for set, and what she states is stored as the project's.
 */
export function unreadNameWarnings(
    read: string | undefined,
    env: NodeJS.ProcessEnv = process.env,
): string[] {
    const places: string[] = [];
    if (read !== undefined && isAbsolute(read) && read.endsWith(".jsonc"))
        places.push(read.slice(0, -1));
    const { HOME: home, XDG_CONFIG_HOME: given } = env;
    if (home && given && isAbsolute(home) && isAbsolute(given)) {
        const fallback = join(home, ".config");
        if (resolve(given) !== resolve(fallback))
            places.push(
                join(fallback, "eidnara", "eidnara.jsonc"),
                join(fallback, "eidnara", "eidnara.json"),
            );
    }
    const goesBy =
        read === undefined
            ? "Eidnara found no user file where it looks"
            : `Eidnara goes by ${shownFilePath(read)}`;
    return places
        .filter((path) => !isSameFile(path, read) && writesPrincipal(tierText(path) ?? ""))
        .map(
            (path) =>
                `${shownFilePath(path)} writes a "principal", and that file is not read: ${goesBy}. ` +
                `${NO_NAME_IN_FORCE} Write the key into the file that is read.`,
        );
}

/** Whether a warning of a configuration's load is about the name, so that a session says it at its start. */
export function isNameWarning(warning: string): boolean {
    return /"principal"|\bprincipal from project config\b/.test(warning);
}
