import { realpathSync } from "node:fs";
import path from "node:path";
import { resolveProjectRootDirectory } from "../features/context/project-identity";
import { detectConfigFile, parseConfigJsonc } from "../shared/jsonc-parser";
import { isRecord } from "../shared/record-type-guard";
import { readRegularFileSync } from "../shared/regular-file";
import { eidnaraProjectConfigBasePath, MAX_CONFIG_TIER_BYTES } from "./config-paths";

/**
 * `checkoutRootDisablesMemory` returns `true` when `directory` resolves below its git checkout
 * root and the root's project file sets `memory.enabled` to `false`. The root file contributes
 * this opt-out alone. A directory that does not resolve, a directory that is its own checkout
 * root, and a root file that is a symbolic link, unreadable, larger than `MAX_CONFIG_TIER_BYTES`,
 * not UTF-8, or not valid JSONC give `false`.
 */
export function checkoutRootDisablesMemory(directory: string): boolean {
    let physical: string;
    try {
        physical = realpathSync.native(path.resolve(directory));
    } catch {
        return false;
    }
    const root = resolveProjectRootDirectory(physical);
    if (root === physical) return false;
    const detected = detectConfigFile(eidnaraProjectConfigBasePath(root));
    if (detected.format === "none") return false;
    try {
        const parsed: unknown = parseConfigJsonc(
            readRegularFileSync(detected.path, MAX_CONFIG_TIER_BYTES, {
                noFollow: true,
                fatalUtf8: true,
            }),
        );
        return isRecord(parsed) && isRecord(parsed.memory) && parsed.memory.enabled === false;
    } catch {
        return false;
    }
}
