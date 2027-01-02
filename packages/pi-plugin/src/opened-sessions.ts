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
import { writeFileAtomicSync } from "@eidnara/opencode/shared/atomic-file";
import { getEidnaraStorageDir } from "@eidnara/opencode/shared/data-path";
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

const directory = (): string => join(getEidnaraStorageDir(), "opened-pi");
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
    // Pi has a file of it again, so a later deletion of it is told of anew, and its answer is asked for anew.
    removeMarks(opened.sessionId, opened.name);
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

/** Whether no file stands at either path now, for whatever reason. */
const isAway = ({ sessionFile, resolvedFile }: Place): boolean =>
    !existsSync(sessionFile) && !existsSync(resolvedFile);

const isHere = (projectRoot: string) => (place?: Place) => place?.projectRoot === projectRoot;

const isOthers = (projectRoot: string, person: string | undefined) => (place?: Place) =>
    isHere(projectRoot)(place) &&
    person !== undefined &&
    ![person, undefined].includes(place?.name);

/** The sessions that were noted in the project, each by its places in every project: `undefined` is one whose note gives
 * none. Where `person` noted a session here, another name's notes of its id here are of another session and left out. */
function notedSessions(projectRoot: string, person: string | undefined): (Place | undefined)[][] {
    const bySession = new Map<string, (Place | undefined)[]>();
    for (const name of existsSync(directory()) ? readdirSync(directory()).sort() : []) {
        if (!name.endsWith(".json")) continue;
        const [owner = ""] = name.split("-", 1);
        bySession.set(owner, [...(bySession.get(owner) ?? []), read(join(directory(), name))]);
    }
    const isOwn = isHere(projectRoot);
    const isAnothers = isOthers(projectRoot, person);
    return [...bySession.values()]
        .filter((places) => places.some(isOwn))
        .map((places) =>
            places.some((place) => isOwn(place) && place?.name === person)
                ? places.filter((place) => !isAnothers(place))
                : places,
        );
}

/**
 * The sessions of the project, but `current`, that Pi has no file of at any noted place, each by its places, the newest
 * file name first. One with a note that gives no place is left out. `elsewhere` counts those that were in another
 * project too. Where the asking session goes by the name `person`, one that another name alone noted in this project is
 * left out and not counted.
 */
export function goneSessions(
    projectRoot: string,
    current: string,
    person: string | undefined,
): { gone: Place[][]; elsewhere: number } {
    const isAnothers = isOthers(projectRoot, person);
    const all = notedSessions(projectRoot, person).filter(
        (places): places is Place[] =>
            !places.some(isAnothers) &&
            places.every((place) => place && place.sessionId !== current && isGone(place)),
    );
    const fileNameOf = ([place]: Place[]) => basename(place?.sessionFile ?? "");
    const gone = all.filter((places) => places.every(isHere(projectRoot)));
    gone.sort((a, b) => fileNameOf(b).localeCompare(fileNameOf(a)));
    return { gone, elsewhere: all.length - gone.length };
}

/** That a screen told of a gone session with a prompt behind it, that a run with no screen wrote the line of it, or that
 * `/eidnara-forget` was answered with no. */
const MARKS = ["told", "written", "kept"] as const;
type Mark = (typeof MARKS)[number];
/** The file of a mark. No note of a place ends as one does. Each name has a queue of its own, and so its marks. */
export const markFile = (
    sessionId: string,
    person: string | undefined,
    mark: Mark = "told",
): string =>
    join(directory(), `${hash(sessionId, ...(person === undefined ? [] : [person]))}.${mark}`);

/** Takes the marks of a session away, where Pi has a file of it again or the daemon has deleted it. */
export function removeMarks(sessionId: string, person: string | undefined): void {
    for (const mark of MARKS) rmSync(markFile(sessionId, person, mark), { force: true });
}

/**
 * The sessions whose waiting messages no model reads, since Pi has no file of them: until `/eidnara-forget` is answered
 * for one, its file is back or opened at its new place, or its messages end by their age. One that the command does not
 * show is among them, as where its folder is missing, Pi has it open, another name noted it or one of its notes is damaged:
 * nothing of it is deleted by this.
 */
export const unreadSessions = (projectRoot: string, person: string | undefined): string[] =>
    notedSessions(projectRoot, person)
        .map((places) => places.filter((place) => place !== undefined))
        .filter((places) => places.every(isAway))
        .flatMap(([place]) => (place ? [place.sessionId] : []))
        .filter((sessionId) => !existsSync(markFile(sessionId, person, "kept")));

/** The ids of those of {@link goneSessions} that nobody was told of, or that `isWritten` tells: a screen tells once more of
 * one that a run with no screen has written of, since nobody may have read that. */
export const untoldGoneSessions = (
    projectRoot: string,
    current: string,
    person: string | undefined,
    isWritten = false,
): string[] => {
    const marks = MARKS.filter((mark) => isWritten || mark !== "written");
    return goneSessions(projectRoot, current, person)
        .gone.flatMap(([place]) => (place ? [place.sessionId] : []))
        .filter(
            (sessionId) => !marks.some((mark) => existsSync(markFile(sessionId, person, mark))),
        );
};

/** Marks those of `told` that are still gone: `/eidnara-forget` can have taken the notes of one since. */
export function noteGoneTold(
    projectRoot: string,
    current: string,
    person: string | undefined,
    told: readonly string[],
    isWritten = false,
): void {
    const mark = isWritten ? "written" : "told";
    for (const sessionId of untoldGoneSessions(projectRoot, current, person, isWritten))
        if (told.includes(sessionId)) writeFileAtomicSync(markFile(sessionId, person, mark), "");
}

/** What is said of `count` such sessions, once for each. */
export function goneNotice(count: number): string {
    const [which, them, choose] =
        count === 1
            ? ["a session", "it", "choose the session"]
            : [`${count} sessions`, "them", "choose each"];
    return (
        `Pi has no file any more of ${which} of this project. What still waits of ${them} is not read for memory, and your next message does not change that. ` +
        `Run /eidnara-forget and ${choose}: yes deletes what Eidnara stored of it, no has what waits read. ` +
        `Without an answer it ends unread, as every message does that no model has read.`
    );
}
