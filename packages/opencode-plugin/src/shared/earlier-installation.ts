import { lstatSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { keepDefaultsBy } from "../config/schema/earlier-defaults";
import { writeFileAtomicSync } from "./atomic-file";
import { storageSubtreePath } from "./data-path";
import { lifecycleDirPath, resolveLifecycleDataRoot } from "./host-lifecycle/paths";
import { log } from "./logger";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

/**
 * What the first start of a release in which the search hint, the time markers and Pi's to-do list are off by default found
 * under this data root (D142 in `docs/DECISIONS.md`). The daemon reads it too (`stood_before` in `crates/daemon/src/config.rs`).
 */
interface Settled {
    /** Whether the installation stood before that release. Then the three are on where no settings file names them. */
    stood_before: boolean;
    /** Whether the user was told so. */
    told: boolean;
}

/** As the daemon reads the record: no link is followed. */
const read = (path: string): unknown =>
    JSON.parse(readRegularFileSync(path, 1 << 20, { noFollow: true }));

/** The digest of this release's own payload manifest, or `undefined` where no payload is found. */
type OwnManifest = () => string | undefined;

let ownManifest: OwnManifest | undefined;

function place(): { root: string; record: string } | undefined {
    const found = resolveLifecycleDataRoot();
    if (!found.ok) return undefined;
    const { root } = found;
    return { root, record: join(storageSubtreePath(root), "notices", "defaults-settled.json") };
}

/**
 * Whether a daemon of another release has run under `root`: it leaves a copy of its files there, which names its manifest.
 * What cannot be read counts as one, since that is no sign of a new installation.
 */
function holdsAnothersCopy(root: string): boolean {
    const generations = join(lifecycleDirPath(root), "generations");
    let names: string[];
    try {
        names = readdirSync(generations).filter((name) => !name.startsWith("tmp-"));
    } catch (error) {
        return (error as NodeJS.ErrnoException).code !== "ENOENT";
    }
    // The own payload is looked for where there is a copy to compare with it.
    const own = names.length > 0 ? ownManifest?.() : undefined;
    return names.some((name) => {
        try {
            const manifest = read(join(generations, name, "manifest.json"));
            return !isRecord(manifest) || own !== manifest.source_payload_manifest_sha256;
        } catch {
            return true;
        }
    });
}

function settled(): Settled | undefined {
    const at = place();
    if (at === undefined) return undefined;
    try {
        const found = read(at.record);
        if (isRecord(found)) return found as unknown as Settled;
    } catch {
        // No record, or none that can be read.
    }
    // No start has settled it yet, as where the doctor runs first behind an update.
    return { stood_before: holdsAnothersCopy(at.root), told: true };
}

/**
 * Has the configurations that this process loads go by the installation, with `own` to tell this release's daemon from
 * an earlier one's. Ahead of the record that gives the answer that the record will give, and nothing is written.
 */
export function goByInstallation(own: OwnManifest): void {
    ownManifest = own;
    keepDefaultsBy(() => settled()?.stood_before === true);
}

/**
 * Settles once, in a record under the data root, whether this installation stood before. Each installation gets the record
 * at its first start, a new one too, so that no later release takes it for an earlier one. It runs behind
 * {@link goByInstallation}, and ahead of any start of this release's daemon.
 */
export function settleDefaults(): void {
    const at = place();
    try {
        if (at === undefined || lstatSync(at.record, { throwIfNoEntry: false })) return;
        const stood_before = holdsAnothersCopy(at.root);
        const first: Settled = { stood_before, told: !stood_before };
        mkdirSync(dirname(at.record), { recursive: true, mode: 0o700 });
        // Of two starts at once the first settles.
        writeFileSync(at.record, `${JSON.stringify(first)}\n`, { flag: "wx", mode: 0o600 });
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "EEXIST") return;
        log.warn(`[eidnara] the defaults were not settled: ${error}`);
    }
}

export const hasEarlierDefaultsToTell = (): boolean => settled()?.told === false;

/** Tells the user by `show`, which says whether anybody saw it, once for all harnesses and starts. Whether it was shown. */
export function tellEarlierDefaults(notice: string, show: (notice: string) => boolean): boolean {
    const [found, at] = [settled(), place()];
    if (found?.told !== false || at === undefined || !show(notice)) return false;
    try {
        writeFileAtomicSync(at.record, `${JSON.stringify({ ...found, told: true })}\n`);
    } catch (error) {
        log.warn(`[eidnara] notice not recorded as shown: ${error}`);
    }
    return true;
}
