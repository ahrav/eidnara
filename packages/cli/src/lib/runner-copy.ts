import { lstatSync, realpathSync } from "node:fs";
import { join } from "node:path";
import type { UserTierLoad } from "@eidnara/opencode/config";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { getDataDir, storageSubtreePath } from "@eidnara/opencode/shared/data-path";
import { isPinnedFile, type PinnedFile } from "@eidnara/opencode/shared/harness-closure-fit";
import {
    managedSubtreePath,
    resolveLifecycleDataRoot,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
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

/**
 * What setup and doctor say of a Memory Store under the data root that a managed daemon takes. `undefined` where none
 * stands, where `loaded` names another daemon by `host.connection_file`, and for settings that are refused, with which no
 * plugin starts one. This look goes by names and stamps alone. What was written last can still be in the store's log, so
 * the later stamp of the two files counts.
 */
export function storeFromBeforeText(loaded: UserTierLoad | undefined): string | undefined {
    if (loaded?.admission.status !== "admitted" || loaded.config.host?.connection_file)
        return undefined;
    try {
        const data = resolveLifecycleDataRoot();
        if (!data.ok) return undefined;
        const store = join(storageSubtreePath(data.root), "store.db");
        const file = lstatSync(store, { throwIfNoEntry: false });
        if (file?.isFile() !== true) return undefined;
        const log = lstatSync(`${store}-wal`, { throwIfNoEntry: false });
        const day = new Date(Math.max(file.mtimeMs, log?.mtimeMs ?? 0)).toLocaleDateString(
            undefined,
            { dateStyle: "medium" },
        );
        return `A store from before stands at ${shownFilePath(store, Number.POSITIVE_INFINITY)}, last written on ${day}: this install uses it where it can open it, and sessions get what it holds while Eidnara is on. The README's "Removing what Eidnara stored" says how to begin without it.`;
    } catch {
        return undefined;
    }
}
