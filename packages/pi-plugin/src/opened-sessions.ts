import { createHash } from "node:crypto";
import {
    existsSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    rmSync,
    statSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { writeFileAtomicSync } from "@eidnara/opencode/shared/atomic-file";
import { getEidnaraStorageDir } from "@eidnara/opencode/shared/data-path";

/**
 * One place where Pi kept the file of a session. Pi tells no extension that a session was deleted: it removes the file,
 * and these paths are the one sign of it. Each place has a note of its own, so Pi processes that end a turn at the same
 * moment each add theirs.
 */
export interface Place {
    readonly sessionId: string;
    readonly projectRoot: string;
    readonly sessionFile: string;
}

/** A session that Pi has no file of any more, with each path where it had one, the newest name first. */
export interface GoneSession {
    readonly sessionId: string;
    readonly files: readonly string[];
}

const directory = (): string => join(getEidnaraStorageDir(), "opened-pi");
const hash = (...parts: string[]): string =>
    createHash("sha256").update(JSON.stringify(parts)).digest("hex");
/** The notes of one session begin alike, so one that cannot be read still says whose it is. */
export const noteFile = ({ sessionId, projectRoot, sessionFile }: Place): string =>
    join(directory(), `${hash(sessionId)}-${hash(projectRoot, sessionFile)}.json`);

/** The place that `file` notes. A file that cannot be read, or that has the name of another note, gives none. */
function read(file: string): Place | undefined {
    try {
        const place = JSON.parse(readFileSync(file, "utf8")) as Place;
        return noteFile(place) === file ? place : undefined;
    } catch {
        return undefined;
    }
}

/**
 * The daemon deletes most rows by the session's id alone, and Pi takes any id by `--session-id`. Each id of OpenCode's
 * begins with these letters: `packages/schema/src/session-id.ts` of OpenCode 1.19.6, line 5.
 */
const canBeOpenCodes = (sessionId: string): boolean => sessionId.startsWith("ses");

/** Pi makes the file with the first message, and nothing is noted until then. */
export function noteOpened(place: Place): void {
    const file = noteFile(place);
    if (canBeOpenCodes(place.sessionId) || read(file) || !existsSync(place.sessionFile)) return;
    mkdirSync(directory(), { recursive: true, mode: 0o700 });
    writeFileAtomicSync(file, JSON.stringify(place));
}

/**
 * Whether the file is gone. One that cannot be looked at counts as there, and so does one whose folder is missing: that
 * can lie on a disk that is not mounted.
 */
function isGone({ sessionFile: file }: Place): boolean {
    try {
        return !lstatSync(file, { throwIfNoEntry: false }) && statSync(dirname(file)).isDirectory();
    } catch {
        return false;
    }
}

/** The newest first, since Pi's name for a file begins with the time. */
const byName = (a: string, b: string): number => basename(b).localeCompare(basename(a));

/**
 * The sessions of the project, but `current`, that Pi has no file of at any noted place, the newest name first. A session
 * with a note that cannot be read is left out. `elsewhere` counts those that are left out for a place in another project.
 */
export function goneSessions(
    projectRoot: string,
    current: string,
): { gone: GoneSession[]; elsewhere: number } {
    const names = existsSync(directory()) ? readdirSync(directory()) : [];
    const bySession = new Map<string, string[]>();
    for (const name of names.filter((one) => one.endsWith(".json")).sort()) {
        const owner = name.split("-", 1)[0] ?? "";
        bySession.set(owner, [...(bySession.get(owner) ?? []), name]);
    }
    const gone: GoneSession[] = [];
    let elsewhere = 0;
    for (const notes of bySession.values()) {
        const places = notes.flatMap((name) => read(join(directory(), name)) ?? []);
        const here = places.filter((place) => place.projectRoot === projectRoot);
        const [first] = here;
        if (!first || places.length < notes.length) continue;
        const { sessionId } = first;
        if (sessionId === current || canBeOpenCodes(sessionId) || !places.every(isGone)) continue;
        if (here.length < places.length) elsewhere += 1;
        else gone.push({ sessionId, files: here.map((place) => place.sessionFile).sort(byName) });
    }
    gone.sort((a, b) => byName(a.files[0] ?? "", b.files[0] ?? ""));
    return { gone, elsewhere };
}

/** Takes away the notes of the places that `session` was listed with. */
export function dropNotes({ sessionId, files }: GoneSession, projectRoot: string): void {
    for (const sessionFile of files)
        rmSync(noteFile({ sessionId, projectRoot, sessionFile }), { force: true });
}
