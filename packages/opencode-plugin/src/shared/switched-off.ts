import { basename } from "node:path";
import type { LoadedOffSources } from "../config/project-security";
import { shownFilePath } from "../config/schema/eidnara";
import { userFileNow, userPath } from "./asked-models";
import { hostName } from "./credential-notice";
import { configRoot, parseDaemonFoldAuthority } from "./fold-authority-status";

/**
 * What a status of either harness says of the switches that are off, each by its file, where `loaded` is of the load at the
 * start and `summary` of the daemon's answer, or none. The user's file is read as it stands now. It tells what the files
 * say and not what follows of it: the daemon can read another user file, which is named then and not looked at. `stored`
 * is `text` for a session or a log that keeps it, with no directory in it. Both are empty where there is nothing to say.
 * `isKnown` is whether the harness can tell what goes on in the daemon while capture is off. It can where both read one
 * user file, which is admitted, holds no token and is the one of the start: what that one switches off the harness has
 * from its load. In every other case a status lists the files and is silent on the rest.
 */
export function switchedOff(loaded: LoadedOffSources = {}, summary?: unknown) {
    const { switchesOff = [], admission, isFleeting, mark } = userFileNow();
    const { userConfigPath: daemons, stalledBy } = parseDaemonFoldAuthority(summary);
    const path = userPath() ?? "";
    const isOther = daemons && daemons !== path && configRoot(daemons) !== configRoot(path);
    const isOfStart = loaded.startMark === undefined || loaded.startMark === mark;
    const say = (shown: (path: string) => string): string => {
        const files = [switchesOff, loaded.projectSwitchesOff ?? []];
        const texts = files.flatMap(([first, ...rest]) => {
            if (!first) return [];
            const says = [first, ...rest].map((it) => it.says).join(", ");
            const file = shown(first.shownPath);
            return first.tier === "user"
                ? `Switched off in your own file ${file}: ${says}.`
                : `Switched off in the project's file ${file}, as the file stood when ${hostName()} started: ${says}.`;
        });
        if (isOther)
            texts.push(
                `Eidnara's daemon reads another file as your own (${shown(shownFilePath(daemons))}) than this harness (${shown(shownFilePath(path)) || "none"}). What the daemon's file switches off is not read here.`,
                stalledBy ? `At the daemon's last look, ${stalledBy}.` : "",
            );
        return texts.join(" ").trimEnd();
    };
    return {
        text: say((it) => it),
        stored: say(basename),
        isKnown: !isOther && isOfStart && !isFleeting && admission?.status === "admitted",
    };
}
