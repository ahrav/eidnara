import { lstatSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { getDataDir } from "@eidnara/opencode/shared/data-path";
import { isPinnedFile, type PinnedFile } from "@eidnara/opencode/shared/harness-closure-fit";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { pinnedReleases } from "@eidnara/opencode/shared/runner-notice";
import opencodeClosure from "../../../../release/harness-closures/opencode-linux-x64-1.19.6.json";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { headOf } from "./pi-helpers";
import { isRunnersPlatform } from "./pi-runner";

/** A release of a harness as the lock writes it. */
interface LockedRelease {
    readonly version: string;
    readonly closure: { readonly sha256: string };
}

type LockedHarness = LockedRelease & { readonly also_qualified?: readonly LockedRelease[] };

/** Declared, since the type that the compiler reads from the lock has `also_qualified` only while a harness has one. */
const LOCKED: Readonly<Record<"opencode" | "pi", LockedHarness>> = productionInputs.harnesses;

/**
 * The pinned release of `harness` that the daemon has a copy of from an earlier start, the newest where it has several. A
 * start from an install of another release goes on with that copy. This look goes by the manifest's name alone, and the
 * daemon compares each file as it starts. `undefined` behind a `connectionFile`, whose daemon can have its data elsewhere.
 */
export function copiedRelease(
    harness: "opencode" | "pi",
    connectionFile: unknown,
): string | undefined {
    if (connectionFile !== undefined) return undefined;
    const locked = LOCKED[harness];
    const releases = [locked, ...(locked.also_qualified ?? [])];
    try {
        const copies = join(managedSubtreePath(getDataDir()), "harness-closures");
        return pinnedReleases(locked)
            .filter((version) => {
                const digest = releases.find((release) => release.version === version)?.closure
                    .sha256;
                if (digest === undefined) return false;
                const manifest = join(copies, digest, "manifest.json");
                return lstatSync(manifest, { throwIfNoEntry: false })?.isFile() === true;
            })
            .at(-1);
    } catch {
        return undefined;
    }
}

/** The one file of the pinned OpenCode. The build packs Pi's manifests alone, so this one is imported. */
export const OPENCODE_PROGRAM: PinnedFile = opencodeClosure.nodes[0];

/**
 * Whether the OpenCode at `command` is a program that the daemon refuses to copy, whatever version it reports. A launcher
 * script or a version manager's shim is none: which OpenCode runs behind it is not known here. Only a file of the pinned
 * size is read whole.
 */
export function isAnotherBuild(command: string, pinned = OPENCODE_PROGRAM): boolean {
    if (!isRunnersPlatform()) return false;
    try {
        const program = realpathSync(command);
        return (
            /\/opencode(\.exe)?$/.test(program) &&
            headOf(program).startsWith("\x7fELF") &&
            !isPinnedFile(program, pinned)
        );
    } catch {
        return false;
    }
}
