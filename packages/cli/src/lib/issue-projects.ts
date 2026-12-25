import { realpathSync } from "node:fs";
import { homedir } from "node:os";
import { isAbsolute, parse, relative, resolve, sep } from "node:path";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { escapeRegex } from "@eidnara/opencode/shared/redaction";

function physicalPath(path: string): string {
    try {
        return realpathSync.native(path);
    } catch {
        return path;
    }
}

/** The home directory, a directory above it, and the root of a file system name no project. */
function namesNoProject(path: string): boolean {
    if (path === parse(path).root) return true;
    let home = "";
    try {
        home = homedir();
    } catch {}
    return [home, process.env.HOME ?? "", physicalPath(home)].some(
        (directory) => directory === path || directory.startsWith(`${path}${sep}`),
    );
}

/**
 * The ways in which the root of `directory`'s project is written, the root itself first. A session can
 * start below the root, or under a link to it.
 */
function projectSpellings(directory: string): string[] {
    // Pi names a session without a header by a slug of its directory.
    if (!isAbsolute(directory)) return directory === "" ? [] : [directory];
    const written = resolve(directory);
    const physical = physicalPath(written);
    const root = resolveProjectRootDirectory(written);
    const below = relative(root, physical);
    const above =
        below !== "" && written.endsWith(`${sep}${below}`) ? -below.length - 1 : undefined;
    const spellings = namesNoProject(root) ? [physical, written] : [root, written.slice(0, above)];
    return spellings.filter((spelling) => !namesNoProject(spelling));
}

/**
 * Writes `[project]` in place of the first of `directories` in a public report, and `[project 2]` and so
 * on in place of the others. The directory of a project is mostly named for the project and for whom it
 * belongs to. What stands below it stays, and one number means one project in the whole report.
 *
 * `sanitize` is what has been done to `report`, so that a directory is looked for as it stands there.
 */
export function hideProjectDirectories(
    report: string,
    directories: readonly string[],
    sanitize: (text: string) => string,
): string {
    const names = new Map<string, string>();
    const numbers = new Map<string, number>();
    for (const directory of directories) {
        const spellings = projectSpellings(directory);
        const project = spellings[0] ?? directory;
        const number = numbers.get(project) ?? numbers.size + 1;
        numbers.set(project, number);
        for (const spelling of spellings) {
            const shown = sanitize(spelling);
            // JSON doubles the backslashes of a Windows path.
            for (const text of [shown, JSON.stringify(shown).slice(1, -1)]) {
                if (names.has(text)) continue;
                names.set(text, number === 1 ? "[project]" : `[project ${number}]`);
            }
        }
    }
    if (names.size === 0) return report;
    const longestFirst = [...names.keys()].sort((a, b) => b.length - a.length).map(escapeRegex);
    // A whole path alone: `/srv/app` is neither `/srv/app-old` nor a part of `/data/srv/app`.
    const pattern = new RegExp(
        String.raw`(?<![\p{L}\p{N}_.~-])(?:${longestFirst.join("|")})(?![\p{L}\p{N}_-]|\.[\p{L}\p{N}])`,
        "gu",
    );
    return report.replace(pattern, (path) => names.get(path) ?? path);
}
