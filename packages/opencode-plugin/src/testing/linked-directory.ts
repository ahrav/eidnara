import { mkdirSync, symlinkSync } from "node:fs";
import { dirname } from "node:path";

/** The four places at which a link is refused to `eidnara daemon stop` too, as a run of the host showed. */
const REFUSED_TO_A_STOP =
    /\/(\.eidnara-coordination|eidnara|eidnara\/host-bootstrap|eidnara\/run)$/;

/** What is said of a link at `at`. Written by hand, so that no test takes it from the module that says it. */
export const linkedSentence = (at: string): string =>
    `Eidnara cannot use '${at}': it is a symbolic link, and Eidnara needs the directory itself here. ` +
    (REFUSED_TO_A_STOP.test(at)
        ? "Close every harness, run `eidnara daemon stop` (where a link stops that too, go on), then remove the link and move the directory back to this place. "
        : "Close every harness, run `eidnara daemon stop`, then remove the link and move the directory back to this place. ") +
    `\`namei -l '${at}'\` shows the link.`;

/** Leaves at `at` a link to `moved`, an empty directory of mode 0700, as a person does who moved the directory to another disk. */
export function leaveLink(at: string, moved: string): void {
    mkdirSync(dirname(at), { recursive: true, mode: 0o700 });
    mkdirSync(moved, { recursive: true, mode: 0o700 });
    symlinkSync(moved, at);
}
