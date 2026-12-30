import { shownFilePath, shownPlainText } from "../config/schema/eidnara";
import { timeOf } from "./model-usage";

/** The person that a user file names, whose name a route is opened with. */
export interface NamedPerson {
    readonly name: string;
    /** The user file that the name was read from. */
    readonly file: string;
    readonly readAtMs: number;
}

export function namedPerson(name: string | undefined, file: string): NamedPerson | undefined {
    return name === undefined ? undefined : { name, file, readAtMs: Date.now() };
}

/** What a surface shows at most of a name or of the words that a person looks for. */
export const MAX_SHOWN_WORDS_CHARS = 60;

export function shownPersonName({ name }: NamedPerson): string {
    return shownPlainText(name, MAX_SHOWN_WORDS_CHARS);
}

/** The line by which each status says under whose name the session's route was opened. */
export function personLine(person: NamedPerson | undefined): string {
    if (person === undefined) return "Name: none";
    return `Name: ${shownPersonName(person)} (from ${shownFilePath(person.file)}, read at ${timeOf(person.readAtMs)})`;
}

/**
 * {@link personLine} for a session of OpenCode, whose memory commands go over a route of their own: where `memory`, their
 * client, reads under another name than `person`, a second line says so. No client stands for a session without them.
 */
export function sessionNameLines(
    person: NamedPerson | undefined,
    memory: { enabled: boolean; person(): NamedPerson | undefined } | undefined,
): string {
    const reader = memory?.enabled ? memory.person() : person;
    if (reader?.name === person?.name) return personLine(person);
    const how = reader ? `as "${shownPersonName(reader)}"` : "under no name";
    return `${personLine(person)}\nThe memory commands of this session read ${how}; restart the OpenCode server so that the session has one name.`;
}
