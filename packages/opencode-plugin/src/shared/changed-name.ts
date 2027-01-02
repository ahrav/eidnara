import { principalInUserFile } from "./asked-models";
import { caughtField } from "./guarded-read";
import { getHarness } from "./harness";
import { type NamedPerson, shownPersonName } from "./named-person";

const quoted = (person: Pick<NamedPerson, "name">): string => `"${shownPersonName(person)}"`;

/**
 * What a session is told whose route goes by `person`, or by nobody, while the user's file holds another name or none.
 * `undefined` where the two agree and where {@link principalInUserFile} cannot tell. Nothing here changes the route: it goes on
 * under its name until it is opened anew, by the step that the last sentence names or by itself, behind a restart of the
 * daemon or a changed provider key, and then takes the name that the process read last. `mode` is Pi's: its terminal alone
 * has `/reload`. What is said of whom things are kept for holds also while capture takes
 * nothing, and not of what the agent's memory tool keeps.
 */
export function newNameText(person: NamedPerson | undefined, mode?: string): string | undefined {
    const name = principalInUserFile();
    if (name === undefined || name === (person?.name ?? null)) return undefined;
    const now = name === null ? "nobody" : quoted({ name });
    const opened = person ? `as ${quoted(person)}` : "under no name";
    const keeper = person ? `under ${quoted(person)}` : "for the project";
    const again = mode === "tui" ? "Run /reload" : "Start Pi again";
    const step = getHarness() === "pi" ? again : "Restart OpenCode";
    return `Your file now names ${now}. This session was opened ${opened} and goes on so: what Eidnara keeps by itself of what you type is kept ${keeper}. ${step} and start a new session for the new name.`;
}

/**
 * What `/eidnara-status` says behind the daemon's refusal of the session. The refusal has one text for each of its causes,
 * so everybody who is refused is told this, and it tells nobody that the session is another person's.
 */
export const REFUSED_STATUS_ADVICE =
    "If you set a name (`principal` in your Eidnara configuration) earlier, set it again.";

/** {@link REFUSED_STATUS_ADVICE} where the `error` of the status call is that refusal. */
export function refusedStatusAdvice(error: unknown): string | undefined {
    return caughtField(error, "code") === "session_unresolved" ? REFUSED_STATUS_ADVICE : undefined;
}

/** {@link newNameText} as the line of a status behind the one of the name, its line break ahead of it, or nothing. */
export function newNameLine(person: NamedPerson | undefined, mode?: string): string {
    const text = newNameText(person, mode);
    return text === undefined ? "" : `\n${text}`;
}
