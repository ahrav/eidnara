import { realpathSync } from "node:fs";
import { dirname, join, parse as parsePath } from "node:path";
import { fileURLToPath } from "node:url";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { escapeControls } from "./terminal-text";

const CLI_PACKAGE_NAME = "@eidnara/cli";

/** The package to register does not lie where an install or a checkout holds it. */
export class MissingPackageError extends Error {}

/** The `name` of `dir/package.json`, or undefined when the file is absent, unreadable, or nameless. */
export function packageName(dir: string): string | undefined {
    try {
        const name = (
            JSON.parse(readRegularFileSync(join(dir, "package.json"))) as {
                name?: unknown;
            }
        ).name;
        return typeof name === "string" ? name : undefined;
    } catch {
        return undefined;
    }
}

/**
 * The directory of the package `name` installed beside this CLI. The Eidnara packages ship as
 * tarballs (README, Install) and are not published, so setup and doctor register the installed files.
 *
 * The CLI's package root is the nearest directory above `moduleUrl` whose `package.json` names
 * `@eidnara/cli`, and `siblings` are the directories beside it to look in: an install holds a plugin
 * at `node_modules/@eidnara/<name>`, and a repository checkout holds it at `packages/<name>-plugin`.
 */
export function installedPackageDir(name: string, siblings: string[], moduleUrl: string): string {
    let dir = dirname(fileURLToPath(moduleUrl));
    const top = parsePath(dir).root;
    while (packageName(dir) !== CLI_PACKAGE_NAME) {
        if (dir === top) {
            throw new MissingPackageError(
                `cannot find the ${CLI_PACKAGE_NAME} package that holds ${fileURLToPath(moduleUrl)}`,
            );
        }
        dir = dirname(dir);
    }
    for (const sibling of siblings) {
        const candidate = join(dir, "..", sibling);
        if (packageName(candidate) === name) return realpathSync(candidate);
    }
    throw new MissingPackageError(
        `${name} is not installed beside ${CLI_PACKAGE_NAME} at ${dir}; install both tarballs into one directory as the README describes`,
    );
}

/** `registered`, which a harness loads, and this install's `own`, by their real paths as a line prints them, if they are two. */
export function otherInstall(registered: string, own: () => string) {
    try {
        const [theirs, ours] = [realpathSync(registered), realpathSync(own())];
        if (theirs === ours) return undefined;
        return { registered: escapeControls(theirs), own: escapeControls(ours) };
    } catch {
        return undefined;
    }
}
