import { resolveEidnaraUserConfigPath } from "../config/config-paths";
import { shownFilePath } from "../config/schema/eidnara";

const HOME_DIRECTORY_NOTICE_CLAIMED = Symbol.for("eidnara.home-directory-notice.claimed");

/** `nextStep` names how the harness picks up a changed user config, such as "restart OpenCode". */
export function homeDirectoryMemoryNotice(nextStep: string): string {
    const userConfigPath = resolveEidnaraUserConfigPath();
    const where =
        userConfigPath === undefined
            ? "the user config file, $XDG_CONFIG_HOME/eidnara/eidnara.jsonc"
            : shownFilePath(userConfigPath);
    return (
        "Eidnara saves no project memory here: this session started in your home directory, or in " +
        "a directory whose nearest Git repository is your home directory. To save memory here, set " +
        `"allow_home_project": true in ${where} (project config cannot set it), then ${nextStep}.`
    );
}

/** Duplicate module instances share the claim through a registered symbol on `globalThis`. */
export function claimHomeDirectoryNotice(): boolean {
    const globals = globalThis as Record<symbol, unknown>;
    if (globals[HOME_DIRECTORY_NOTICE_CLAIMED] === true) return false;
    globals[HOME_DIRECTORY_NOTICE_CLAIMED] = true;
    return true;
}

export function __resetHomeDirectoryNoticeForTests(): void {
    delete (globalThis as Record<symbol, unknown>)[HOME_DIRECTORY_NOTICE_CLAIMED];
}
