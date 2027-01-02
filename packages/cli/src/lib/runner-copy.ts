import { lstatSync } from "node:fs";
import { join } from "node:path";
import type { UserTierLoad } from "@eidnara/opencode/config";
import type { FoldAuthority } from "@eidnara/opencode/config/fold-authority";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { placeOfAutoOff } from "@eidnara/opencode/shared/conflict-fixer";
import { getDataDir, storageSubtreePath } from "@eidnara/opencode/shared/data-path";
import {
    managedSubtreePath,
    resolveLifecycleDataRoot,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import { pinnedReleases } from "@eidnara/opencode/shared/runner-notice";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { compareVersionStrings } from "./version";

/** Mirrors the `@opencode-ai/plugin` peer dependency in `packages/opencode-plugin/package.json`. */
export const OPENCODE_MINIMUM_VERSION = "1.15.0";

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

/**
 * Who folds beside an OpenCode of `version` where the configuration has `asked`. The daemon runs its OpenCode model calls with the
 * pinned release alone, or with its copy of one from before, which helps no plugin that is below its minimum. The daemon behind
 * a `connectionFile` can have a copy that nobody sees from here. `off` says why Eidnara makes no summary, and what brings a
 * compaction back where `directory` has none.
 */
export function besideRelease(
    asked: FoldAuthority,
    version: string | null | undefined,
    connectionFile: unknown,
    directory: string,
): { authority: FoldAuthority; off?: { offCause: string; offRemedy: string } } {
    const pinned = LOCKED.opencode.version;
    if (asked.kind !== "eidnara" || !version || version === pinned || connectionFile !== undefined)
        return { authority: asked };
    const isLoaded = compareVersionStrings(version, OPENCODE_MINIMUM_VERSION) >= 0;
    if (isLoaded && copiedRelease("opencode", undefined)) return { authority: asked };
    const offCause = `the daemon runs no model call with OpenCode ${version}`;
    const offRemedy = `It is set by ${placeOfAutoOff(directory)}: take it out there, or install opencode-ai@${pinned} with npm`;
    return { authority: { kind: "native", reason: offCause }, off: { offCause, offRemedy } };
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
