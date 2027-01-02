import { mkdirSync, symlinkSync } from "node:fs";
import { dirname } from "node:path";

/** The places at which a link is refused to `eidnara daemon stop` too. The host's own test holds the three that are the host's. */
const REFUSED_TO_A_STOP =
    /^(\.eidnara-coordination|eidnara|eidnara\/host-bootstrap(\/[\d.]+)?|eidnara\/run)$/;

interface Said {
    /** Of a notice that comes by itself. */
    readonly isNotice?: boolean;
    /** `false` where the root holds a character that is not shown as it is spelled, so that no command names it. */
    readonly isShown?: boolean;
    /** The number of the one daemon that was found, at a place where a stop is refused. */
    readonly daemon?: number | undefined;
}

/**
 * What is said of a link at `place` below the data root `root`. Written by hand, so that no test takes it from the module that
 * says it. It does not quote an apostrophe.
 */
export function linkedSentence(
    root: string,
    place: string,
    { isNotice = false, isShown = true, daemon }: Said = {},
): string {
    const at = `${root}/${place}`;
    const cannot = `Eidnara cannot use '${at}': it is a symbolic link, and Eidnara needs the directory itself here.`;
    const isStopped = !REFUSED_TO_A_STOP.test(place);
    const isNamed = isShown && !(isNotice && root.length > 40);
    const doctor = isNamed
        ? `\`XDG_DATA_HOME='${root}' eidnara doctor\``
        : "`eidnara doctor` with its HOME and XDG_DATA_HOME";
    if (isNotice && !isStopped)
        return `${cannot} ${doctor} says how to end the daemon and put the directory back.`;
    const stop = isNamed
        ? `, run \`XDG_DATA_HOME='${root}' eidnara daemon stop\``
        : ", run `eidnara daemon stop` with its HOME and XDG_DATA_HOME";
    const ended =
        daemon === undefined
            ? ", make sure that no `eidnara-host` of this data home runs"
            : `, run \`kill ${daemon} && tail --pid=${daemon} -f /dev/null\`, which ends this data home's daemon and waits for its end`;
    const steps = `${cannot} Close every harness${isStopped ? stop : ended}, then remove the link, and move the directory back if you moved it.`;
    if (isNotice) return steps;
    return `${steps} ${
        isShown
            ? `\`namei -l '${at}'\` shows the link.`
            : "A path in question holds characters that cannot be shown, so no command names it here."
    }`;
}

/** Leaves at `at` a link to `moved`, an empty directory of mode 0700, as a person does who moved the directory to another disk. */
export function leaveLink(at: string, moved: string): void {
    mkdirSync(dirname(at), { recursive: true, mode: 0o700 });
    mkdirSync(moved, { recursive: true, mode: 0o700 });
    symlinkSync(moved, at);
}
