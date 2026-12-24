import { dirname } from "node:path";
import { stringify as stringifyJsonc } from "comment-json";
import { type PlannedFile, resolveTarget } from "../lib/file-plan";
import { readJsoncTextForUpdate } from "../lib/jsonc-config";
import {
    describeUnclearEntry,
    detectPiBinary,
    eidnaraPiPackageEntries,
    installedPiPackage,
    PI_PACKAGE_NAME,
    PI_SETTINGS_READER,
    registeredPiPackage,
    type UnclearPiPackageEntry,
} from "../lib/pi-helpers";
import type { HarnessAdapter } from "./types";

/** What a registration does to `packages[]`. */
interface PiPackagePlan {
    /** The directory of the entry that stands for the package afterwards. */
    kept: string;
    /** Without such an entry so far: the index of the dead one whose place it takes, if there is one. */
    register?: { replaces?: number };
    /** The entries that Pi cannot load. */
    dead: { index: number; where: string; filtered: boolean }[];
    /** The entries that nobody can look into. They stay as they are. */
    unclear: UnclearPiPackageEntry[];
}

function planPiPackages(
    packages: readonly unknown[],
    baseDir: string,
    packageDir: () => string,
): PiPackagePlan {
    const entries = eidnaraPiPackageEntries(packages, baseDir);
    const dead = entries.flatMap((entry, index) =>
        entry?.state === "unpublished" || entry?.state === "gone" ? [{ ...entry, index }] : [],
    );
    const unclear = entries.flatMap((entry) => (entry?.state === "unclear" ? [entry] : []));
    const registered = registeredPiPackage(entries);
    if (registered) return { kept: registered.where, dead, unclear };
    if (unclear.length > 0) {
        // Once it can be read again, Pi would find a package registered beside it twice.
        throw new Error(unclear.map(describeUnclearEntry).join(". "));
    }
    const replaced = dead.find(({ filtered }) => filtered) ?? dead[0];
    return { kept: packageDir(), register: { replaces: replaced?.index }, dead, unclear };
}

/** The plan as a sentence without its full stop: what was done, or what would be. */
function describePlan(
    { kept, register, dead: gone, unclear }: PiPackagePlan,
    settingsPath: string,
    off: boolean,
    done: boolean,
): string {
    const verb = (past: string, base: string) => (done ? past : `would ${base}`);
    const dead = gone.map(({ where }) => where).join(", ");
    const what = register
        ? dead
            ? `${verb("Replaced", "replace")} ${dead} with ${kept} in ${settingsPath}`
            : `${verb("Added", "add")} ${kept} to ${settingsPath}`
        : dead
          ? `${verb("Removed", "remove")} ${dead} beside ${kept} in ${settingsPath}`
          : `${PI_PACKAGE_NAME} is already registered at ${kept} in ${settingsPath}`;
    return [
        what,
        ...(off ? ["its entry turns the extension off, which stays so"] : []),
        ...unclear.map(({ where, problem }) => `${where} ${problem}, so it stays as it is`),
    ].join("; ");
}

/** Pi's settings file with the package registered; the same text where nothing has to change. */
export interface PiRegistration extends PlannedFile {
    /** The entry turns the extension off, so Pi runs without Eidnara. */
    off: boolean;
    /** What the write does, as done or as planned, without the full stop. */
    describe(done: boolean): string;
}

/**
 * The settings file with an entry for a local package. It writes nothing. An entry that stands already
 * is kept as it is, also where the user turned its extension off. Without one, the package installed
 * beside this CLI takes the place of an entry that Pi cannot load, or is added. That entry is the first
 * with filters, whose filters then stand, and else the first; every other entry that Pi cannot load is
 * removed, its filters with it. Beside an entry that nobody can look into nothing is registered.
 */
export function planPiRegistration(
    settingsPath: string,
    packageDir: () => string = installedPiPackage,
): PiRegistration {
    const file = resolveTarget(settingsPath);
    const { text: before, value: settings } = readJsoncTextForUpdate(file, PI_SETTINGS_READER);
    if (settings.packages !== undefined && !Array.isArray(settings.packages)) {
        throw new Error("`packages` is not an array; refusing to replace it");
    }
    const packages: unknown[] = Array.isArray(settings.packages) ? settings.packages : [];
    // Pi resolves a relative path against the directory that names the settings file.
    const baseDir = dirname(settingsPath);
    const plan = planPiPackages(packages, baseDir, packageDir);

    const replaces = plan.register?.replaces;
    if (plan.register) {
        const source = plan.kept;
        const entry = replaces === undefined ? undefined : packages[replaces];
        if (replaces === undefined) {
            packages.push(source);
        } else if (typeof entry === "object") {
            // The object form carries the user's filters, so its source alone changes.
            Object.assign(entry as object, { source });
        } else {
            packages[replaces] = source;
        }
    }
    for (const { index } of [...plan.dead].reverse()) {
        if (index !== replaces) packages.splice(index, 1);
    }
    settings.packages = packages;
    // A file that needs no change keeps the form that the user gave it.
    const kept = !plan.register && plan.dead.length === 0 ? before : null;
    const off = registeredPiPackage(eidnaraPiPackageEntries(packages, baseDir))?.state === "off";
    return {
        path: settingsPath,
        file,
        before,
        after: kept ?? `${stringifyJsonc(settings, null, 2)}\n`,
        off,
        describe: (done) => describePlan(plan, settingsPath, off, done),
    };
}

export class PiAdapter implements HarnessAdapter {
    readonly kind = "pi" as const;
    readonly displayName = "Pi";
    readonly pluginPackageName = PI_PACKAGE_NAME;

    isInstalled(): boolean {
        return detectPiBinary() !== null;
    }
}
