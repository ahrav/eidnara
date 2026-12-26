import { readFileSync } from "node:fs";

/**
 * The environment that this process was started with, or nothing where the system does not tell it. `process.env` also
 * holds what a project or a plugin put in later. The daemon outlives this process and serves every project, so that must
 * not decide where every project's model calls go.
 */
export function startingEnvironment(
    path = "/proc/self/environ",
): Readonly<Record<string, string | undefined>> {
    let text: string;
    try {
        text = readFileSync(path, "utf8");
    } catch {
        return {};
    }
    const env: Record<string, string> = {};
    for (const entry of text.split("\0")) {
        const at = entry.indexOf("=");
        // The first of two entries with one name is the one that `getenv` finds.
        if (at > 0) env[entry.slice(0, at)] ??= entry.slice(at + 1);
    }
    return env;
}
