import { shownFilePath, shownPlainText } from "../config/schema/eidnara";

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
    const readAt = new Date(person.readAtMs).toLocaleString(undefined, {
        dateStyle: "medium",
        timeStyle: "short",
    });
    return `Name: ${shownPersonName(person)} (from ${shownFilePath(person.file)}, read at ${readAt})`;
}
