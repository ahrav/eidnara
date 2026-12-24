import { homedir } from "node:os";
import { join, resolve } from "node:path";

import type { OpenCodeConfigDirOptions, OpenCodeConfigPaths } from "./opencode-config-dir-types";

export type {
    OpenCodeBinaryType,
    OpenCodeConfigDirOptions,
    OpenCodeConfigPaths,
} from "./opencode-config-dir-types";

/** The host's global directory, which it reads beside an `OPENCODE_CONFIG_DIR` too. */
export function getGlobalOpenCodeConfigDir(): string {
    if (process.platform === "win32") {
        return join(homedir(), ".config", "opencode");
    }

    return join(process.env.XDG_CONFIG_HOME || join(homedir(), ".config"), "opencode");
}

function getCliConfigDir(): string {
    const envConfigDir = process.env.OPENCODE_CONFIG_DIR?.trim();
    return envConfigDir ? resolve(envConfigDir) : getGlobalOpenCodeConfigDir();
}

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
