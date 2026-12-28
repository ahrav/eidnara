import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { writeFileAtomicSync } from "@eidnara/opencode/shared/atomic-file";
import { getEidnaraStorageDir } from "@eidnara/opencode/shared/data-path";

/**
 * Where Pi kept the files of one session's id, a new place last. Pi tells no extension that a session was deleted: it
 * removes the file, and these paths are the one sign of it.
 */
export interface OpenedSession {
    readonly sessionId: string;
    readonly places: readonly { readonly projectRoot: string; readonly sessionFile: string }[];
}

const directory = (): string => join(getEidnaraStorageDir(), "opened-pi");
export const noteFile = (sessionId: string): string =>
    join(directory(), `${createHash("sha256").update(sessionId).digest("hex")}.json`);

function read(file: string): OpenedSession | undefined {
    try {
        const session = JSON.parse(readFileSync(file, "utf8")) as OpenedSession;
        return noteFile(session.sessionId) === file ? session : undefined;
    } catch {
        return undefined;
    }
}

/** Pi makes the file with the first answer, and nothing is noted until then. */
export function noteOpened(sessionId: string, projectRoot: string, sessionFile: string): void {
    const file = noteFile(sessionId);
    const places = read(file)?.places ?? [];
    const isNoted = places.some(
        (place) => place.projectRoot === projectRoot && place.sessionFile === sessionFile,
    );
    if (isNoted || !existsSync(sessionFile)) return;
    mkdirSync(directory(), { recursive: true, mode: 0o700 });
    const noted = { sessionId, places: [...places, { projectRoot, sessionFile }] };
    writeFileAtomicSync(file, JSON.stringify(noted));
}

/**
 * Whether each file is gone. One that cannot be looked at counts as there, and so does one whose folder is missing: that
 * can lie on a disk that is not mounted.
 */
function isGone({ places }: OpenedSession): boolean {
    try {
        return places.every(
            ({ sessionFile: file }) =>
                !lstatSync(file, { throwIfNoEntry: false }) &&
                statSync(dirname(file)).isDirectory(),
        );
    } catch {
        return false;
    }
}

/** The file that was noted last. */
export const fileOf = ({ places }: OpenedSession): string => places.at(-1)?.sessionFile ?? "";

/** The sessions of the project, but `current`, that Pi has no file of in any place, the newest name first. */
export function goneSessions(projectRoot: string, current: string): OpenedSession[] {
    const names = existsSync(directory()) ? readdirSync(directory()) : [];
    return names
        .flatMap((name) => read(join(directory(), name)) ?? [])
        .filter(({ places }) => places.some((place) => place.projectRoot === projectRoot))
        .filter((session) => session.sessionId !== current && isGone(session))
        .sort((a, b) => basename(fileOf(b)).localeCompare(basename(fileOf(a))));
}

/** Whether no file is back and no place was noted since `session` was read. */
export const isStillGone = (session: OpenedSession): boolean =>
    JSON.stringify(read(noteFile(session.sessionId))) === JSON.stringify(session) &&
    isGone(session);
