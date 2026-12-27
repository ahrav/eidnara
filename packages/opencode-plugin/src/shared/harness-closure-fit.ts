import { lstatSync } from "node:fs";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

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
      };

/**
 * Each `packages` key is relative to `root`. The suffix after its last `node_modules/` gives the required package
 * name; the mapped value gives the required version. Each path component below `root` must be a real directory and
 * each `package.json` a regular file. The result identifies the first failing `packages` entry in `directory` and
 * the failed check in `reason`.
 */
export function installFitsClosure(
    root: string,
    packages: Readonly<Record<string, string>>,
): ClosureFit {
    for (const [directory, version] of Object.entries(packages)) {
        const marker = directory.lastIndexOf("node_modules/");
        const name = marker < 0 ? "" : directory.slice(marker + "node_modules/".length);
        let current = root === "/" ? "" : root;
        for (const part of directory.split("/")) {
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
            return { fits: false, directory, reason: "holds another version" };
        }
    }
    return { fits: true };
}
