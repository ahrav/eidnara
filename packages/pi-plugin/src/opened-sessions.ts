import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readdirSync, realpathSync, statSync } from "node:fs";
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
    /**
     * The name that the route of the Pi that noted the place read as, and none where it named nobody. Two people of
     * one data root can each have a file of one id, since Pi takes any id by `--session-id`: a note belongs to the
     * reader that wrote it, as the daemon keeps the session for that reader.
     */
    readonly principal?: string;
}

const directory = (): string => join(getEidnaraStorageDir(), "opened-pi");
const hash = (...parts: string[]): string =>
    createHash("sha256").update(JSON.stringify(parts)).digest("hex");
/**
 * The notes of one session begin alike, so one that cannot be read still says whose it is. A note that names nobody
 * keeps the name it had before notes held a name.
 */
export const noteFile = ({
    sessionId,
    projectRoot,
    sessionFile,
    resolvedFile,
    principal,
}: Place): string => {
    const where = [projectRoot, sessionFile, resolvedFile];
    return join(
        directory(),
        `${hash(sessionId)}-${hash(...where, ...(principal === undefined ? [] : [principal]))}.json`,
    );
};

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
        return noteFile(place) === file && !canBeAnothers(place.sessionId) ? place : undefined;
    } catch {
        return undefined;
    }
}

/** Pi makes the file with the first message, and nothing is noted until then. */
export function noteOpened(opened: Omit<Place, "resolvedFile">): void {
    if (canBeAnothers(opened.sessionId) || !existsSync(opened.sessionFile)) return;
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
 * The sessions of the project, but `current`, that Pi has no file of at any place that `principal` noted, each by its
 * places, the newest name first. A place that another name noted, or that was noted under a name where `principal` is
 * none, is another reader's: it is not shown, and its file does not keep a session of this reader back. One with a
 * note that gives no place is left out. `elsewhere` counts those that were in another project too.
 */
export function goneSessions(
    projectRoot: string,
    current: string,
    principal?: string,
): { gone: Place[][]; elsewhere: number } {
    const bySession = new Map<string, (Place | undefined)[]>();
    for (const name of existsSync(directory()) ? readdirSync(directory()).sort() : []) {
        if (!name.endsWith(".json")) continue;
        const [owner = ""] = name.split("-", 1);
        const place = read(join(directory(), name));
        if (place && place.principal !== principal) continue;
        bySession.set(owner, [...(bySession.get(owner) ?? []), place]);
    }
    const isHere = (place?: Place) => place?.projectRoot === projectRoot;
    const all = [...bySession.values()].filter(
        (places): places is Place[] =>
            places.some(isHere) &&
            places.every((place) => place && place.sessionId !== current && isGone(place)),
    );
    const nameOf = ([place]: Place[]) => basename(place?.sessionFile ?? "");
    const gone = all.filter((places) => places.every(isHere));
    gone.sort((a, b) => nameOf(b).localeCompare(nameOf(a)));
    return { gone, elsewhere: all.length - gone.length };
}

/**
 * The files of other Pi sessions that the same reader noted under this id in this project and that are still there.
 * Pi takes any id by `--session-id`, and the daemon keeps a session by its id, the project and the reader: two files of
 * one id are one session to it, so each holder's notes reach the other and a fold of one is undone by the other. The
 * file of the asking session, by either of its paths, is not another's.
 */
export function otherFilesOf(
    { sessionId, projectRoot, principal }: Pick<Place, "sessionId" | "projectRoot" | "principal">,
    ownFile: string | undefined,
): string[] {
    if (canBeAnothers(sessionId) || !existsSync(directory())) return [];
    const own = new Set<string>();
    if (ownFile !== undefined) {
        own.add(ownFile);
        try {
            own.add(realpathSync(ownFile));
        } catch {
            // Pi makes the file with the first message: until then the path alone names it.
        }
    }
    const head = `${hash(sessionId)}-`;
    const files = new Set<string>();
    for (const name of readdirSync(directory()).sort()) {
        if (!name.startsWith(head) || !name.endsWith(".json")) continue;
        const place = read(join(directory(), name));
        if (!place || place.projectRoot !== projectRoot || place.principal !== principal) continue;
        if (own.has(place.sessionFile) || own.has(place.resolvedFile)) continue;
        // A file that cannot be looked at is not named: the notice says of the file that it is there.
        if (![place.sessionFile, place.resolvedFile].some((file) => isThere(file))) continue;
        files.add(place.sessionFile);
    }
    return [...files];
}

function isThere(file: string): boolean {
    try {
        return lstatSync(file, { throwIfNoEntry: false }) !== undefined;
    } catch {
        return false;
    }
}
