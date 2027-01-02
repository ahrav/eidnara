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

export function shownPersonName({ name }: Pick<NamedPerson, "name">): string {
    return shownPlainText(name, MAX_SHOWN_WORDS_CHARS);
}

/**
 * Whom the row is kept for, by the form of its `scope_id`: the project, or the one person whose name the session's route
 * names, since the daemon serves no other person's. `undefined` for a row without a scope and for any other form.
 */
export function keptFor(row: { scope_id: string | null }): "person" | "project" | undefined {
    const scope = /^project:[0-9a-f]{64}(:principal:[0-9a-f]{64})?(:grant:[0-9a-f]{32})*$/.exec(
        row.scope_id ?? "",
    );
    if (scope === null) return undefined;
    return scope[1] === undefined ? "project" : "person";
}

/**
 * The marks of the memory servers by whose access the agent learned what the row says, as their own answers hold them;
 * absent for any other row. A tool that shows the row to a model shows them too: the daemon knows by them that the session
 * was shown it.
 */
export function accessOf(row: { scope_id: string | null }): { access?: string } {
    const digits = [...(row.scope_id ?? "").matchAll(/:grant:([0-9a-f]{32})/g)].map(([, it]) => it);
    return digits.length === 0
        ? {}
        : { access: digits.map((it) => `eidnara-grant-${it}`).join(",") };
}

/** The line by which each status says under whose name the session's route was opened. */
export function personLine(person: NamedPerson | undefined): string {
    if (person === undefined) return "Name: none";
    return `Name: ${shownPersonName(person)} (from ${shownFilePath(person.file)}, read at ${timeOf(person.readAtMs)})`;
}

/**
 * {@link personLine} for a session of OpenCode, whose memory commands go over a route of their own: where `memory`, their
 * client, reads under another name than `person`, a second line says so. No client stands for a session without them, and
 * one stands also where the plugin reads memory as off, since the user's list and three marks go out there.
 */
export function sessionNameLines(
    person: NamedPerson | undefined,
    memory: { person(): NamedPerson | undefined } | undefined,
): string {
    const reader = memory ? memory.person() : person;
    if (reader?.name === person?.name) return personLine(person);
    const how = reader ? `as "${shownPersonName(reader)}"` : "under no name";
    return `${personLine(person)}\nThe memory commands of this session read ${how}; restart the OpenCode server so that the session has one name.`;
}
