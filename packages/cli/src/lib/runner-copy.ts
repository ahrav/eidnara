import { lstatSync } from "node:fs";
import { join } from "node:path";
import { getDataDir } from "@eidnara/opencode/shared/data-path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { pinnedReleases } from "@eidnara/opencode/shared/runner-notice";
import productionInputs from "../../../../release/production-inputs.lock.json";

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
