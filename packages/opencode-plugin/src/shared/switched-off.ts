import { basename } from "node:path";
import type { LoadedOffSources } from "../config/project-security";
import { shownFilePath } from "../config/schema/eidnara";
import { userFileNow, userPath } from "./asked-models";
import { hostName } from "./credential-notice";
import { configRoot, parseDaemonFoldAuthority } from "./fold-authority-status";

/** A summary whose first word on the user's file is not that there is none. */
const UNTOLD = /^(?:(?!; user config ).)*; user config (?!none;)/;

/**
 * What a status of either harness says of the switches that are off, each by its file, where `loaded` is of the load at the
 * start and `summary` of the daemon's answer, or none. The user's file is read as it stands now. It tells what the files
 * say and not what follows of it: the daemon can read another user file, which is named then and not looked at. `stored`
 * is `text` for a session or a log that keeps it, with no directory in it. Both are empty where there is nothing to say.
 * A status tells of what goes on in the daemon where `tellsLater` and `tellsSummaries` hold, and is silent on it in every
 * other case. Both need that nothing speaks against them: the daemon names no other user file, and the harness's own is
 * admitted, holds no token and is the one of the start. What that one switches off the harness has from its load, but for a
 * switch of summaries in a wrong form, which the load passes over and the daemon takes for a no.
 */
export function switchedOff(loaded: LoadedOffSources = {}, summary?: unknown) {
    const { switchesOff = [], admission, isFleeting, mark } = userFileNow();
    const { userConfigPath: daemons, stalledBy } = parseDaemonFoldAuthority(summary);
    const path = userPath() ?? "";
    const isOther = daemons && daemons !== path && configRoot(daemons) !== configRoot(path);
    const say = (shown: (path: string) => string): string => {
        const files = [switchesOff, loaded.projectSwitchesOff ?? []];
        const texts = files.flatMap(([first, ...rest]) => {
            if (!first) return [];
            const says = [first, ...rest].map((it) => it.says).join(", ");
            return first.tier === "user"
                ? `Switched off in your own file ${shown(first.shownPath)}: ${says}.`
                : `Switched off in the project's file ${shown(first.shownPath)}, as the file stood when ${hostName()} loaded it: ${says}.`;
        });
        if (isOther)
            texts.push(
                `Eidnara's daemon reads another file as your own (${shown(shownFilePath(daemons))}) than this harness (${shown(shownFilePath(path)) || "none"}). What the daemon's file switches off is not read here.`,
                stalledBy ? `At the daemon's last try at a summary, ${stalledBy}.` : "",
            );
        return texts.join(" ").trimEnd();
    };
    // A path that was cut or that cannot be read names a file as well, and not which.
    const isUntold = !daemons && UNTOLD.test(JSON.stringify(summary));
    const isOfStart = loaded.startMark === undefined || loaded.startMark === mark;
    const tellsLater =
        !isOther && !isUntold && isOfStart && !isFleeting && admission?.status === "admitted";
    return {
        text: say((it) => it),
        stored: say(basename),
        isOther: Boolean(isOther),
        tellsLater,
        tellsSummaries: tellsLater && switchesOff.every(({ name }) => name.startsWith("memory")),
    };
}
