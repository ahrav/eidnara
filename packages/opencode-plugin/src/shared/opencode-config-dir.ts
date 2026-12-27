import { homedir } from "node:os";
import { join, resolve } from "node:path";

import { physicalIdentityPath } from "../features/context/project-identity";
import type { OpenCodeConfigDirOptions, OpenCodeConfigPaths } from "./opencode-config-dir-types";

export type {
    OpenCodeBinaryType,
    OpenCodeConfigDirOptions,
    OpenCodeConfigPaths,
} from "./opencode-config-dir-types";

function namedConfigDir(): string | undefined {
    const envConfigDir = process.env.OPENCODE_CONFIG_DIR?.trim();
    return envConfigDir ? resolve(envConfigDir) : undefined;
}

function ownConfigDir(): string {
    if (process.platform === "win32") {
        return join(homedir(), ".config", "opencode");
    }

    return join(process.env.XDG_CONFIG_HOME || join(homedir(), ".config"), "opencode");
}

/**
 * The directories whose configuration OpenCode reads: the person's `own`, and last the one that `OPENCODE_CONFIG_DIR`
 * names. Where both are one place it is `named` alone, since OpenCode's last reading of it is the one that counts.
 * Without a home there is no `own`, which throws only where the variable names nothing either.
 */
export function openCodeConfigDirs(): { own?: string; named?: string } {
    const named = namedConfigDir();
    if (named === undefined) return { own: ownConfigDir() };
    try {
        const own = ownConfigDir();
        const [here, there] = [own, named].map((dir) => physicalIdentityPath(dir) ?? resolve(dir));
        return here === there ? { named } : { own, named };
    } catch {
        return { named };
    }
}

/** The one directory for what is kept in one: that which `OPENCODE_CONFIG_DIR` names, else the person's own. */
export function getOpenCodeConfigDir(_options: OpenCodeConfigDirOptions): string {
    return namedConfigDir() ?? ownConfigDir();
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
