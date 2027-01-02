import { createHash } from "node:crypto";
import { lstatSync, readFileSync, realpathSync } from "node:fs";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

const OR = new Intl.ListFormat("en-GB", { type: "disjunction" });

/** The releases as a sentence names them: `1.10.0, 1.11.0 or 1.12.0`. */
export function anyRelease(releases: readonly string[]): string {
    return OR.format(releases);
}

export const MAX_PACKAGE_JSON_BYTES = 1024 * 1024;

/** `directory` is relative to `root`. Callers format a failure as `${directory} ${reason}`. */
export type ClosureFit =
    | { readonly fits: true }
    | {
          readonly fits: false;
          readonly directory: string;
          readonly reason:
              | "is missing or linked"
              | "has no readable package.json"
              | "holds another package"
              | "holds another version";
          /** The other version, where the package holds one. */
          readonly installed?: unknown;
      };

/** What a manifest says of a file. */
export interface PinnedFile {
    readonly size_bytes: number;
    readonly sha256: string;
}

/** Whether the daemon would take the file at `place`: one at the end of no link, with that size and that digest. */
export function isPinnedFile(place: string, { size_bytes, sha256 }: PinnedFile): boolean {
    try {
        const stat = lstatSync(place);
        return (
            stat.isFile() &&
            stat.size === size_bytes &&
            realpathSync(place) === place &&
            createHash("sha256").update(readFileSync(place)).digest("hex") === sha256
        );
    } catch {
        return false;
    }
}

const NODE_MODULES = "node_modules";

/** Beside its parent, the package at `a/node_modules/b/node_modules/c` is `a/node_modules/c`. */
export function besideItsParent(directory: string): string | undefined {
    const parts = directory.split("/");
    const inner = parts.lastIndexOf(NODE_MODULES);
    const outer = inner < 1 ? -1 : parts.lastIndexOf(NODE_MODULES, inner - 1);
    return outer < 0 ? undefined : [...parts.slice(0, outer), ...parts.slice(inner)].join("/");
}

/**
 * Whether `path` is not there below `root`, as the daemon means it: the first part that is missing stands below real
 * directories. A link on the way counts as there, also one that leads nowhere, and so does a part that nobody can look at.
 */
function isAbsent(root: string, path: string): boolean {
    let current = root === "/" ? "" : root;
    try {
        for (const part of path.split("/")) {
            current = `${current}/${part}`;
            const found = lstatSync(current, { throwIfNoEntry: false });
            if (found === undefined) return true;
            if (!found.isDirectory()) return false;
        }
    } catch {
        // The daemon steps aside for a missing part alone.
    }
    return false;
}

/**
 * Where the package that is pinned at `directory` lies below `root`. `npm install -g` lays the packages of a harness
 * under it, and Pi's own installer lays them beside it. The one under it counts where its `package.json` is there. The
 * daemon steps aside in the same way for each file, and compares its bytes in either place.
 */
function installedAt(root: string, directory: string): string {
    const beside = besideItsParent(directory);
    if (beside === undefined || !isAbsent(root, `${directory}/package.json`)) return directory;
    return isAbsent(root, beside) ? directory : beside;
}

/**
 * Each `packages` key is relative to `root`. The suffix after its last `node_modules/` gives the required package
 * name; the mapped value gives the required version. A package that is not at its key is looked for beside its parent.
 * Each path component below `root` must be a real directory and each `package.json` a regular file. The result
 * identifies the first failing package by the place where it was found, or by its key where it was not, in
 * `directory`, and the failed check in `reason`.
 */
export function installFitsClosure(
    root: string,
    packages: Readonly<Record<string, string>>,
): ClosureFit {
    for (const [pinnedAt, version] of Object.entries(packages)) {
        const directory = installedAt(root, pinnedAt);
        const parts = directory.split("/");
        const marker = parts.lastIndexOf(NODE_MODULES);
        const name = marker < 0 ? "" : parts.slice(marker + 1).join("/");
        let current = root === "/" ? "" : root;
        for (const part of parts) {
            current = `${current}/${part}`;
            let real = false;
            try {
                real =
                    part !== "" &&
                    part !== "." &&
                    part !== ".." &&
                    lstatSync(current, { throwIfNoEntry: false })?.isDirectory() === true;
            } catch {
                real = false;
            }
            if (!real) return { fits: false, directory, reason: "is missing or linked" };
        }
        let installed: unknown;
        try {
            installed = JSON.parse(
                readRegularFileSync(`${current}/package.json`, MAX_PACKAGE_JSON_BYTES, {
                    noFollow: true,
                }),
            );
        } catch {
            return { fits: false, directory, reason: "has no readable package.json" };
        }
        if (!isRecord(installed) || name === "" || installed.name !== name) {
            return { fits: false, directory, reason: "holds another package" };
        }
        if (installed.version !== version) {
            const reason = "holds another version";
            return { fits: false, directory, reason, installed: installed.version };
        }
    }
    return { fits: true };
}
