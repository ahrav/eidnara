import { lstatSync } from "node:fs";
import { isRecord } from "./record-type-guard";
import { readRegularFileSync } from "./regular-file";

const MAX_PACKAGE_JSON_BYTES = 1024 * 1024;

/**
 * Each `packages` key is relative to `root`. The suffix after its last `node_modules/` gives the required package
 * name; the mapped value gives the required version. Each path component below `root` must be a real directory and
 * each `package.json` a regular file.
 */
export function installFitsClosure(
    root: string,
    packages: Readonly<Record<string, string>>,
): boolean {
    for (const [directory, version] of Object.entries(packages)) {
        const marker = directory.lastIndexOf("node_modules/");
        if (marker < 0) return false;
        const name = directory.slice(marker + "node_modules/".length);
        try {
            let current = root === "/" ? "" : root;
            for (const part of directory.split("/")) {
                if (part === "" || part === "." || part === "..") return false;
                current = `${current}/${part}`;
                if (lstatSync(current, { throwIfNoEntry: false })?.isDirectory() !== true)
                    return false;
            }
            const installed: unknown = JSON.parse(
                readRegularFileSync(`${current}/package.json`, MAX_PACKAGE_JSON_BYTES, {
                    noFollow: true,
                }),
            );
            if (!isRecord(installed) || installed.name !== name || installed.version !== version) {
                return false;
            }
        } catch {
            return false;
        }
    }
    return true;
}
