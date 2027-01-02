import { basename } from "node:path";
import type { SwitchOff } from "../config/project-security";
import { shownFilePath } from "../config/schema/eidnara";
import { userFileNow, userPath } from "./asked-models";
import { configRoot, parseDaemonFoldAuthority } from "./fold-authority-status";

/**
 * What a status of either harness says of the switches that are off, each by its file. The user's file is read as it
 * stands now. `project` are the switches of the project's file by the load, and `summary` is of the daemon's answer, or none.
 * It tells what the files say and not what follows of it: the daemon can read another user file, which is named then and
 * not looked at. `stored` is `text` for a session or a log that keeps it, with no directory in it. Both are empty where
 * there is nothing to say. `stopsSummaries` and `stopsMemory` are whether the daemon goes by the user's file of here and
 * that file says no to them. A file that is refused gets no new summary, and for memory the daemon can still take its word.
 */
export function switchedOff(project: readonly SwitchOff[] = [], summary?: unknown) {
    const { switchesOff: own = [], admission } = userFileNow();
    const { userConfigPath: daemons, stalledBy } = parseDaemonFoldAuthority(summary);
    const isRefused = admission?.status === "unresolved";
    const path = userPath() ?? "";
    const isOne = daemons === path || (daemons && configRoot(daemons) === configRoot(path));
    const say = (shown: (path: string) => string): string => {
        const texts = [own, project].flatMap(([first, ...rest]) => {
            if (!first) return [];
            const says = [first, ...rest].map((it) => it.says).join(", ");
            return `Switched off in ${first.tier === "user" ? "your own" : "the project's"} file ${shown(first.shownPath)}: ${says}.`;
        });
        if (daemons && path && !isOne)
            texts.push(
                `Eidnara's daemon reads another file as your own (${shown(shownFilePath(daemons))}) than this harness (${shown(shownFilePath(path))}). What the daemon's file switches off is not read here.`,
                stalledBy ? `The daemon says that ${stalledBy}.` : "",
            );
        return texts.join(" ").trimEnd();
    };
    return {
        text: say((it) => it),
        stored: say(basename),
        stopsSummaries:
            Boolean(isOne) && (isRefused || own.some(({ says }) => !/^.memory/.test(says))),
        stopsMemory: Boolean(isOne) && own.some(({ says }) => /^.(enabled|memory)/.test(says)),
    };
}
