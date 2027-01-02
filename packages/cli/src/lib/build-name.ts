/** The names of builds that a person compares. A payload holds its own as a file, which a start copies beside the daemon. */

import { join } from "node:path";
import { lifecycleDirPath, runtimeDirPath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";

/** Set as the CLI is bundled, from `scripts/build-name.ts`. Run from its sources, the CLI has none. */
declare const EIDNARA_BUILD_NAME: string | undefined;

const BUILD_NAME_FILE = "payload/build-name";
const BUILD_NAME = /^[\w.-]{1,64}$/;
const LIFECYCLE_RECORD_MAX_BYTES = 64 * 1024;

/** The name of this command's build: a release's tag or a commit. `undefined` for a build without one. */
export const OWN_BUILD: string | undefined =
    typeof EIDNARA_BUILD_NAME === "string" && EIDNARA_BUILD_NAME !== ""
        ? EIDNARA_BUILD_NAME
        : undefined;

/** The name of the payload in `packageDir`, a package or a staged generation. `undefined` for a build without one. */
export function buildNameIn(packageDir: string): string | undefined {
    try {
        const name = readRegularFileSync(join(packageDir, BUILD_NAME_FILE), 128).trim();
        return BUILD_NAME.test(name) ? name : undefined;
    } catch {
        return undefined;
    }
}

/** The name of the payload that the daemon under `dataRoot` runs, by the generation that its lifecycle record names. */
export function runningBuildName(dataRoot: string): string | undefined {
    try {
        const file = join(runtimeDirPath(dataRoot), "host-lifecycle.json");
        const record: unknown = JSON.parse(readRegularFileSync(file, LIFECYCLE_RECORD_MAX_BYTES));
        const digest = (record as { payload_manifest_digest?: unknown }).payload_manifest_digest;
        if (typeof digest !== "string" || !/^[0-9a-f]{64}$/.test(digest)) return undefined;
        return buildNameIn(join(lifecycleDirPath(dataRoot), "generations", digest));
    } catch {
        return undefined;
    }
}
