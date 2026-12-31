import { principalInUserFile } from "./asked-models";
import { getHarness } from "./harness";
import { type NamedPerson, shownPersonName } from "./named-person";

const quoted = (person: Pick<NamedPerson, "name">): string => `"${shownPersonName(person)}"`;

/**
 * What a session is told whose route goes by `person`, or by nobody, while the user's file as it stands holds another name
 * or none. Whom its statements are kept for is left out while capture `isOff`, since then none is kept. `undefined` where the
 * two agree and where {@link principalInUserFile} cannot tell. The route goes on under the name that it was opened with, until
 * the user takes the step that the last sentence names.
 */
export function newNameText(
    person: NamedPerson | undefined,
    isOff: () => boolean,
): string | undefined {
    const name = principalInUserFile();
    if (name === undefined || name === (person?.name ?? null)) return undefined;
    const now = name === null ? "nobody" : quoted({ name });
    const opened = person ? `as ${quoted(person)}` : "under no name";
    const keeper = person ? `under ${quoted(person)}` : "for the project";
    const kept = isOff() ? "" : `: what you state is kept ${keeper}`;
    const step = getHarness() === "pi" ? "Run /reload" : "Restart OpenCode";
    return `Your file now names ${now}. This session was opened ${opened} and goes on so${kept}. ${step} and start a new session for the new name.`;
}
