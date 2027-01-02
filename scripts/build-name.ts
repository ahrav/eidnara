/**
 * The name that a build of this checkout has for a person: the release's tag where the commit has one, else the commit,
 * with `-changed` behind it where a tracked file differs from it. `EIDNARA_BUILD_NAME` names it in their place, as for a
 * release that is tagged behind its build. The payload holds the name as a file, and the CLI's bundle as a constant.
 */
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** As `BUILD_NAME` in `packages/cli/src/lib/build-name.ts` reads it. */
const BUILD_NAME = /^[\w.-]{1,64}$/;

/** `undefined` outside a checkout, as in an unpacked source archive. */
export function buildName(
    rootDir: string,
    given: string | undefined = process.env.EIDNARA_BUILD_NAME,
): string | undefined {
    if (given) {
        if (BUILD_NAME.test(given)) return given;
        throw new Error("EIDNARA_BUILD_NAME holds 1 to 64 letters, digits, dots, dashes and underscores");
    }
    const git = (...args: string[]): string | undefined => {
        const run = spawnSync("git", args, { cwd: rootDir, encoding: "utf8" });
        return run.status === 0 ? run.stdout.trim() : undefined;
    };
    const tag = git("describe", "--tags", "--exact-match", "--match", "eidnara-*", "HEAD");
    const name = tag ?? git("rev-parse", "--short=10", "HEAD");
    if (name === undefined || !BUILD_NAME.test(name)) return undefined;
    return git("status", "--porcelain", "--untracked-files=no") === "" ? name : `${name}-changed`;
}

if (import.meta.main) {
    // A JSON string, as `bun build --define` takes it; an empty one names nothing.
    console.log(JSON.stringify(buildName(join(fileURLToPath(import.meta.url), "../..")) ?? ""));
}
