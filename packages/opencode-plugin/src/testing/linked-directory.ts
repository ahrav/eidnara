import { mkdirSync, symlinkSync } from "node:fs";
import { dirname } from "node:path";

/** The five places at which a link is refused to `eidnara daemon stop` too, as a run of the host showed. */
const REFUSED_TO_A_STOP =
    /\/(\.eidnara-coordination|eidnara|eidnara\/host-bootstrap(\/[\d.]+)?|eidnara\/run)$/;

/**
 * What is said of a link at `at`. Where `isShown` is false, `at` holds a character that is not shown as it is spelled, so no
 * command names it. Written by hand, so that no test takes it from the module that says it.
 */
export function linkedSentence(at: string, isShown = true): string {
    const root = at.replace(/\/(\.eidnara-coordination|eidnara(\/.*)?)$/, "");
    return (
        `Eidnara cannot use '${at}': it is a symbolic link, and Eidnara needs the directory itself here. Close every harness, run ` +
        (isShown
            ? `\`XDG_DATA_HOME='${root}' eidnara daemon stop\``
            : "`eidnara daemon stop` with its HOME and XDG_DATA_HOME") +
        (REFUSED_TO_A_STOP.test(at)
            ? " (where a link stops that too, wait a minute and go on)"
            : "") +
        ", then remove the link and move the directory back. " +
        (isShown
            ? `\`namei -l '${at}'\` shows the link.`
            : "A path in question holds characters that cannot be shown, so no command stands here.")
    );
}

/** Leaves at `at` a link to `moved`, an empty directory of mode 0700, as a person does who moved the directory to another disk. */
export function leaveLink(at: string, moved: string): void {
    mkdirSync(dirname(at), { recursive: true, mode: 0o700 });
    mkdirSync(moved, { recursive: true, mode: 0o700 });
    symlinkSync(moved, at);
}
