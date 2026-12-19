import { resolveEidnaraUserConfigPath } from "../config/config-paths";
import { shownFilePath } from "../config/schema/eidnara";
import { claimOncePerProcess, releaseProcessClaimForTests } from "./process-claim";

const HOME_DIRECTORY_NOTICE_CLAIMED = Symbol.for("eidnara.home-directory-notice.claimed");

const HOME_DIRECTORY_REASON =
    "this session started in your home directory, or in a directory whose nearest Git repository is your home directory";

export interface HomeDirectoryNoticeWording {
    /** What the harness does in this session; the reason follows it after a colon. */
    effect: string;
    /** A complete sentence with its own final punctuation. */
    detail?: string;
    /** The purpose of the setting, such as "To save project memory here". */
    goal: string;
    harness: string;
    /** How the harness reads a changed user config file; `restart <harness>` by default. */
    reread?: string;
}

export function homeDirectoryNotice(wording: HomeDirectoryNoticeWording): string {
    const restart = `restart ${wording.harness}`;
    const userConfigPath = resolveEidnaraUserConfigPath();
    const remedy =
        userConfigPath === undefined
            ? "No user config is read here, because neither XDG_CONFIG_HOME nor HOME is an absolute path. " +
              `${wording.goal}, set XDG_CONFIG_HOME to an absolute directory, set "allow_home_project": true ` +
              "in eidnara/eidnara.jsonc under it (project config cannot set it), then " +
              `${restart} with that XDG_CONFIG_HOME.`
            : `${wording.goal}, set "allow_home_project": true in ${shownFilePath(userConfigPath)} ` +
              `(project config cannot set it), then ${wording.reread ?? restart}.`;
    const detail = wording.detail === undefined ? "" : ` ${wording.detail}`;
    return `${wording.effect}: ${HOME_DIRECTORY_REASON}.${detail} ${remedy}`;
}

export function claimHomeDirectoryNotice(): boolean {
    return claimOncePerProcess(HOME_DIRECTORY_NOTICE_CLAIMED);
}

export function __resetHomeDirectoryNoticeForTests(): void {
    releaseProcessClaimForTests(HOME_DIRECTORY_NOTICE_CLAIMED);
}
