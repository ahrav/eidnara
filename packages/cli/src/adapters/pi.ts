import { realpathSync, unlinkSync } from "node:fs";
import { dirname } from "node:path";
import { replaceFileAtomic, resolveLinkTarget } from "../lib/atomic-write";
import { currentText, writeOverRead } from "../lib/file-snapshot";
import { MissingPackageError } from "../lib/installed-package";
import {
    getEidnaraLogPath,
    getPiAgentDir,
    getPiUserExtensionsPath,
    getSharedUserConfigPath,
} from "../lib/paths";
import {
    detectPiBinary,
    eidnaraPiPackageEntry,
    installedPiPackage,
    PI_PACKAGE_NAME,
} from "../lib/pi-helpers";
import {
    PiRefusesSettingsError,
    readPiSettings,
    readPiSettingsForUpdate,
} from "../lib/pi-settings";
import type { HarnessAdapter, HarnessConfigPaths, PluginEntryResult } from "./types";

/** What a registration does to `packages[]`. */
interface PiPackagePlan {
    /** The local entry that Pi loads already. */
    loaded?: string;
    /** Where no entry loads: the package to register, and the index of the dead entry whose place it takes. */
    register?: { source: string; replaces?: number };
    /** The entries that Pi cannot load. */
    dead: { index: number; where: string }[];
    /** Entries that the system refuses to look up, each with the reason. They stay as they are. */
    closed: string[];
}

/** The object form of an entry can carry filters, which say what Pi loads of the package. */
function hasFilters(entry: unknown): boolean {
    return (
        typeof entry === "object" &&
        entry !== null &&
        Object.keys(entry).some((key) => key !== "source")
    );
}

function planPiPackages(
    packages: readonly unknown[],
    settingsPath: string,
    packageDir: () => string,
): PiPackagePlan {
    // Pi resolves a relative path against the directory that names the settings file.
    const baseDir = dirname(settingsPath);
    const entries = packages.map((entry) => eidnaraPiPackageEntry(entry, baseDir));
    const dead = entries.flatMap((entry, index) =>
        entry?.state === "unpublished" || entry?.state === "gone"
            ? [{ index, where: entry.where }]
            : [],
    );
    const loaded = entries.find((entry) => entry?.state === "loads")?.where;
    const closed = entries.flatMap((entry) =>
        entry?.state === "inaccessible" ? [`${entry.where} (${entry.code})`] : [],
    );
    if (loaded !== undefined) return { loaded, dead, closed };
    if (closed.length > 0) {
        // Once it can be read again, Pi would find a package registered beside it twice.
        throw new Error(
            `packages[] names ${closed.join(", ")}, which cannot be looked up. Make it readable, or take it out with \`pi remove\``,
        );
    }
    const replaced = dead.find(({ index }) => hasFilters(packages[index])) ?? dead[0];
    return { register: { source: packageDir(), replaces: replaced?.index }, dead, closed };
}

/** The plan as a sentence without its full stop: what was done, or what would be. */
function describePlan(plan: PiPackagePlan, settingsPath: string, done: boolean): string {
    const verb = (past: string, base: string) => (done ? past : `would ${base}`);
    const dead = plan.dead.map(({ where }) => where).join(", ");
    if (plan.register) {
        return dead
            ? `${verb("Replaced", "replace")} ${dead} with ${plan.register.source} in ${settingsPath}`
            : `${verb("Added", "add")} ${plan.register.source} to ${settingsPath}`;
    }
    const left =
        plan.closed.length > 0
            ? `; ${plan.closed.join(", ")} cannot be looked up and stays as it is`
            : "";
    return dead
        ? `${verb("Removed", "remove")} ${dead} beside ${plan.loaded} in ${settingsPath}${left}`
        : `${PI_PACKAGE_NAME} is already registered at ${plan.loaded} in ${settingsPath}${left}`;
}

function readPackages(file: string): {
    text: string | null;
    settings: PiSettingsLike;
    packages: unknown[];
} {
    const { text, value } = readPiSettingsForUpdate(file);
    const settings: PiSettingsLike = value;
    if (settings.packages !== undefined && !Array.isArray(settings.packages)) {
        throw new Error("`packages` is not an array; refusing to replace it");
    }
    return { text, settings, packages: settings.packages ?? [] };
}

export interface PiPackagePreview {
    ok: boolean;
    message: string;
    /** Where Pi loads the package from by the settings as they stand. */
    loaded?: string;
    /** No `@eidnara/pi` lies beside this CLI, and no entry loads one from elsewhere. */
    packageMissing?: boolean;
    /** Pi loads nothing from the settings as they stand, so no entry in them would help. */
    refusedByPi?: boolean;
}

/** What `ensurePiPackageEntry` would do to the settings as they stand. It writes nothing. */
export function previewPiPackageEntry(
    settingsPath: string,
    packageDir: () => string = installedPiPackage,
): PiPackagePreview {
    try {
        const { packages } = readPackages(resolveLinkTarget(settingsPath));
        const plan = planPiPackages(packages, settingsPath, packageDir);
        const { loaded } = plan;
        return { ok: true, message: describePlan(plan, settingsPath, false), loaded };
    } catch (error) {
        return {
            ok: false,
            message: error instanceof Error ? error.message : String(error),
            packageMissing: error instanceof MissingPackageError,
            ...(error instanceof PiRefusesSettingsError ? { refusedByPi: true } : {}),
        };
    }
}

/**
 * Leaves the settings file with an entry that Pi loads. A local entry of the user's that loads is
 * kept as it is. Without one, the package installed beside this CLI takes the place of an entry that
 * Pi cannot load, or is added. That entry is the first with filters, whose filters then stand, and
 * else the first; every other entry that Pi cannot load is removed, its filters with it. Settings that
 * changed since they were read stay as they are, and the message ends with `refusal`.
 */
export function ensurePiPackageEntry(
    settingsPath: string,
    packageDir: () => string = installedPiPackage,
    /** By default the words of setup. */
    refusal?: string,
): PluginEntryResult {
    try {
        const { text: before, settings, packages } = readPackages(resolveLinkTarget(settingsPath));
        const plan = planPiPackages(packages, settingsPath, packageDir);
        const message = `${describePlan(plan, settingsPath, true)}.`;
        if (!plan.register && plan.dead.length === 0) {
            return { ok: true, action: "already_present", message, configPath: settingsPath };
        }

        const replaces = plan.register?.replaces;
        if (plan.register) {
            const { source } = plan.register;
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
        const written = `${JSON.stringify(settings, null, 2)}\n`;
        const { target: file } = writeOverRead(settingsPath, before, written, refusal);
        return {
            ok: true,
            action: plan.dead.length > 0 ? "updated" : "added",
            message,
            configPath: settingsPath,
            undo: () => {
                const byHand = plan.register
                    ? `${message} To take that entry out, run \`pi remove ${plan.register.source}\`.`
                    : message;
                // The look and the write are two steps: a save between them is still lost.
                if (!stillHolds(settingsPath, file, written)) {
                    throw new Error(
                        `${settingsPath} changed after setup wrote it, so setup leaves it as it is. ${byHand}`,
                    );
                }
                if (before === null) unlinkSync(file);
                else replaceFileAtomic(file, before);
            },
        };
    } catch (err) {
        return {
            ok: false,
            action: "error",
            message: `Failed to update ${settingsPath}: ${(err as Error).message}`,
            configPath: settingsPath,
        };
    }
}

/** Whether `settingsPath` still leads to `file` and that holds `written`. */
function stillHolds(settingsPath: string, file: string, written: string): boolean {
    try {
        return (
            realpathSync.native(settingsPath) === realpathSync.native(file) &&
            currentText(file) === written
        );
    } catch {
        return false;
    }
}

export class PiAdapter implements HarnessAdapter {
    readonly kind = "pi" as const;
    readonly displayName = "Pi";
    readonly pluginPackageName = PI_PACKAGE_NAME;

    isInstalled(): boolean {
        return detectPiBinary() !== null;
    }

    hasPluginEntry(): boolean {
        const settings: PiSettingsLike = readPiSettings(getPiUserExtensionsPath()).value;
        const packages = Array.isArray(settings.packages) ? settings.packages : [];
        return packages.some(
            (entry) => eidnaraPiPackageEntry(entry, getPiAgentDir())?.state === "loads",
        );
    }

    getConfigPaths(): HarnessConfigPaths {
        const dir = getPiAgentDir();
        return {
            configDir: dir,
            pluginConfigPath: getPiUserExtensionsPath(),
            eidnaraConfigPath: getSharedUserConfigPath(),
            secondaryConfigPath: null,
        };
    }

    async ensurePluginEntry(): Promise<PluginEntryResult> {
        return ensurePiPackageEntry(getPiUserExtensionsPath());
    }

    getLogPath(): string {
        return getEidnaraLogPath("pi");
    }
}

interface PiSettingsLike {
    packages?: unknown[];
    [k: string]: unknown;
}
