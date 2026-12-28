import { homedir } from "node:os";
import { join, resolve } from "node:path";

import { physicalIdentityPath } from "../features/context/project-identity";
import type { OpenCodeConfigDirOptions, OpenCodeConfigPaths } from "./opencode-config-dir-types";

export type {
    OpenCodeBinaryType,
    OpenCodeConfigDirOptions,
    OpenCodeConfigPaths,
} from "./opencode-config-dir-types";

function getCliConfigDir(): string {
    const envConfigDir = process.env.OPENCODE_CONFIG_DIR?.trim();
    if (envConfigDir) {
        return resolve(envConfigDir);
    }

    return getOwnConfigDir();
}

function getOwnConfigDir(): string {
    if (process.platform === "win32") {
        return join(homedir(), ".config", "opencode");
    }

    return join(process.env.XDG_CONFIG_HOME || join(homedir(), ".config"), "opencode");
}

/**
 * The directories whose configuration OpenCode reads: the person's `own`, and last the one that `OPENCODE_CONFIG_DIR`
 * names. Where both are one place, OpenCode's later reading of it is the one that counts: `named` alone, or `again` where
 * the variable spells the person's directory as OpenCode does, which then reads it once more ahead of `.opencode/`.
 * Without a home there is no `own`, which throws only where the variable names nothing either.
 */
export function openCodeConfigDirs(): { own?: string; again?: string; named?: string } {
    const variable = process.env.OPENCODE_CONFIG_DIR;
    if (!variable?.trim()) return { own: getOwnConfigDir() };
    const named = getCliConfigDir();
    try {
        const own = getOwnConfigDir();
        if (variable === own) return { again: own };
        const [here, there] = [own, named].map((dir) => physicalIdentityPath(dir) ?? resolve(dir));
        return here === there ? { named } : { own, named };
    } catch {
        return { named };
    }
}

/** The one directory for what is kept in one: that which `OPENCODE_CONFIG_DIR` names, else the person's own. */
export function getOpenCodeConfigDir(_options: OpenCodeConfigDirOptions): string {
    return getCliConfigDir();
}

export function getOpenCodeConfigPaths(options: OpenCodeConfigDirOptions): OpenCodeConfigPaths {
    const configDir = getOpenCodeConfigDir(options);
    return {
        configDir,
        configJson: join(configDir, "opencode.json"),
        configJsonc: join(configDir, "opencode.jsonc"),
        packageJson: join(configDir, "package.json"),
        omoConfig: join(configDir, "eidnara.jsonc"),
    };
}
