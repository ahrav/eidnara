import { shownFilePath, shownPlainText } from "../config/schema/eidnara";
import type { ReadRow } from "./kernel-client";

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

/**
 * Whom the row is kept for, by the form of its `scope_id`: the project, or the one person whose name the session's route
 * names, since the daemon serves no other person's. `undefined` for a row without a scope and for any other form.
 */
export function keptFor(row: ReadRow): "person" | "project" | undefined {
    const scope = /^project:[0-9a-f]{64}(:principal:[0-9a-f]{64})?$/.exec(row.scope_id ?? "");
    if (scope === null) return undefined;
    return scope[1] === undefined ? "project" : "person";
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
