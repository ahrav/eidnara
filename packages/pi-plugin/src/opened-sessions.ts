import { createHash } from "node:crypto";
import {
    existsSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    realpathSync,
    rmSync,
    statSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { shownPlainText } from "@eidnara/opencode/config/schema/eidnara";
import { writeFileAtomicSync } from "@eidnara/opencode/shared/atomic-file";
import { getEidnaraStorageDir, ownDirectory } from "@eidnara/opencode/shared/data-path";
import { getErrorMessage } from "@eidnara/opencode/shared/error-message";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";

const MAX_NOTE_BYTES = 64 * 1024;

/**
 * One place where Pi kept the file of a session. Pi tells no extension that a session was deleted: it removes the file,
 * and these paths are the one sign of it. Each place has a note of its own, so Pi processes that end a turn at the same
 * moment each add theirs.
 */
export interface Place {
    readonly sessionId: string;
    readonly projectRoot: string;
    readonly sessionFile: string;
    /** Where the file lay behind the links on its path as it was noted. A link can lead elsewhere since. */
    readonly resolvedFile: string;
    /** The name that the session went by as the place was noted. A note from before notes held one has none. */
    readonly name: string | undefined;
}

const directory = (): string => ownDirectory(getEidnaraStorageDir(), "opened-pi");
const hash = (...parts: string[]): string =>
    createHash("sha256").update(JSON.stringify(parts)).digest("hex");
/**
 * The notes of one session begin alike, so one that cannot be read still says whose it is. The person's name is no part
 * of the file's name: a build from before notes held a person's name reads a note only where its file is named so.
 */
export const noteFile = ({ sessionId, projectRoot, sessionFile, resolvedFile }: Place): string =>
    join(directory(), `${hash(sessionId)}-${hash(projectRoot, sessionFile, resolvedFile)}.json`);

/**
 * The daemon deletes most rows by the session's id alone, and Pi takes any id by `--session-id`. Each id of OpenCode's
 * begins with `ses` (`packages/schema/src/session-id.ts` of OpenCode 1.19.6, line 5), and each of the gateway's with
 * `gw-` (`crates/portable-gateway/src/identity.rs#internal_session`).
 */
const canBeAnothers = (sessionId: string): boolean => /^(?:ses|gw-)/.test(sessionId);

/** The place that `file` notes. One that cannot be read, or that has the name or the id of another's, gives none. */
function read(file: string): Place | undefined {
    try {
        const text = readRegularFileSync(file, MAX_NOTE_BYTES, { noFollow: true });
        const place = JSON.parse(text) as Place;
        const isNamed = typeof place.name === "string" && place.name !== "";
        if (!isNamed && place.name !== undefined) return undefined;
        return noteFile(place) === file && !canBeAnothers(place.sessionId) ? place : undefined;
    } catch {
        return undefined;
    }
}

/** Pi makes the file with the first message, and nothing is noted until then. */
export function noteOpened(opened: Omit<Place, "resolvedFile">): void {
    if (canBeAnothers(opened.sessionId) || !existsSync(opened.sessionFile)) return;
    // Pi has a file of it again, so a later deletion of it is told of anew.
    rmSync(toldFile(opened.sessionId, opened.name), { force: true });
    const place = { ...opened, resolvedFile: realpathSync(opened.sessionFile) };
    const file = noteFile(place);
    if (read(file)) return;
    mkdirSync(directory(), { recursive: true, mode: 0o700 });
    writeFileAtomicSync(file, JSON.stringify(place));
}

/**
 * Whether the file is gone from both its paths. One that cannot be looked at counts as there, and so does one whose
 * folder is missing: that can lie on a disk that is not mounted.
 */
function isGone({ sessionFile, resolvedFile }: Place): boolean {
    try {
        return [sessionFile, resolvedFile].every(
            (file) =>
                !lstatSync(file, { throwIfNoEntry: false }) &&
                statSync(dirname(file)).isDirectory(),
        );
    } catch {
        return false;
    }
}

/**
 * The sessions of the project, but `current`, that Pi has no file of at any noted place, each by its places, the newest
 * file name first. One with a note that gives no place is left out. `elsewhere` counts those that were in another
 * project too. Where the asking session goes by the name `person`, one that another name noted in this project is left
 * out and not counted; but where `person` noted it too, the other name's notes of it are passed over instead.
 */
export function goneSessions(
    projectRoot: string,
    current: string,
    person: string | undefined,
): { gone: Place[][]; elsewhere: number } {
    const bySession = new Map<string, (Place | undefined)[]>();
    // One that is not there has no session, and one that cannot be looked at throws.
    const isThere = lstatSync(directory(), { throwIfNoEntry: false }) !== undefined;
    for (const name of isThere ? readdirSync(directory()).sort() : []) {
        if (!name.endsWith(".json")) continue;
        const [owner = ""] = name.split("-", 1);
        bySession.set(owner, [...(bySession.get(owner) ?? []), read(join(directory(), name))]);
    }
    const isHere = (place?: Place) => place?.projectRoot === projectRoot;
    const isAnothers = (place?: Place) =>
        isHere(place) && person !== undefined && ![person, undefined].includes(place?.name);
    const seen = [...bySession.values()].map((places) =>
        places.some((place) => isHere(place) && place?.name === person)
            ? places.filter((place) => !isAnothers(place))
            : places,
    );
    const all = seen.filter(
        (places): places is Place[] =>
            places.some(isHere) &&
            !places.some(isAnothers) &&
            places.every((place) => place && place.sessionId !== current && isGone(place)),
    );
    const fileNameOf = ([place]: Place[]) => basename(place?.sessionFile ?? "");
    const gone = all.filter((places) => places.every(isHere));
    gone.sort((a, b) => fileNameOf(b).localeCompare(fileNameOf(a)));
    return { gone, elsewhere: all.length - gone.length };
}

/**
 * The mark of a gone session that an opening told of, with a prompt behind it. No note of a place ends as it does. Each
 * name has a queue of its own, and so a mark.
 */
export const toldFile = (sessionId: string, person: string | undefined): string =>
    join(directory(), `${hash(sessionId, ...(person === undefined ? [] : [person]))}.told`);

/**
 * The ids of those of {@link goneSessions} that have no mark. Messages of such a session can still wait to be read for
 * memory, an opening hands what waits to a model, and `/eidnara-forget` takes them only ahead of that.
 */
export function untoldGoneSessions(
    projectRoot: string,
    current: string,
    person: string | undefined,
): string[] {
    return goneSessions(projectRoot, current, person)
        .gone.flatMap(([place]) => (place ? [place.sessionId] : []))
        .filter((sessionId) => !existsSync(toldFile(sessionId, person)));
}

/** Marks those of `told` that are still gone: `/eidnara-forget` can have taken the notes of one since. */
export function noteGoneTold(
    projectRoot: string,
    current: string,
    person: string | undefined,
    told: readonly string[],
): void {
    for (const sessionId of untoldGoneSessions(projectRoot, current, person))
        if (told.includes(sessionId)) writeFileAtomicSync(toldFile(sessionId, person), "");
}

/** What an opening says, in the place of {@link goneNotice}, where the record cannot be read. */
export const unreadRecordNotice = (error: unknown): string =>
    `Eidnara cannot tell which sessions you deleted in Pi: ${shownPlainText(getErrorMessage(error), 200)}. This opening reads none of what waits, and your next message lets a model read it.`;

/** What an opening behind a deletion says of `count` such sessions, in the place of reading what waits. */
export function goneNotice(count: number): string {
    const [which, them] = count === 1 ? ["a session", "it"] : [`${count} sessions`, "them"];
    return (
        `Pi has no file any more of ${which} of this project. Messages of ${them} can still wait to be read for memory. ` +
        "This opening reads none that wait, and your next message lets a model read them where one is named for it. " +
        `To delete first what Eidnara stored of ${them}, with what waits, run /eidnara-forget.`
    );
}
