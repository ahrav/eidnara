import { lstatSync, rmSync, type Stats } from "node:fs";

/** The directories the fixtures of this process made or were given, each by its identity on the disk. */
const notedRoots = new Map<string, { dev: number; ino: number }>();

/** Tells, in the test's output, what a fixture did not end or remove. Another user can have chosen the path's name. */
export function nameLeft(path: string, reason: string): void {
    console.warn(`[fixture] left ${path}: ${reason}`.replace(/\p{Cc}/gu, "?"));
}

/**
 * Notes which directory stands at `path`, for `removeFixtureRoot`, and returns `path`. A path is noted where the
 * directory is made, or by the first line that holds it where another function made it. The first note stands until
 * the directory is removed, so a later one never takes a directory put in its place for the noted one.
 */
export function noteFixtureRoot(path: string): string {
    if (!notedRoots.has(path)) {
        const { dev, ino } = lstatSync(path);
        notedRoots.set(path, { dev, ino });
    }
    return path;
}

function reasonToLeave(path: string, stat: Stats | undefined): string | null {
    const noted = notedRoots.get(path);
    if (noted === undefined) return "no fixture noted it";
    if (stat === undefined) return "it is gone";
    if (stat.isSymbolicLink()) return "it is a symbolic link";
    if (!stat.isDirectory() || stat.uid !== process.getuid?.()) {
        return "it is not a directory owned by this user";
    }
    if (stat.dev !== noted.dev || stat.ino !== noted.ino) return "another directory stands there";
    return null;
}

/**
 * Removes the directory noted at `path`. Whatever else stands there is left and named, and so is a noted path that is
 * gone. A second call behind a removal finds neither a note nor a path, and does nothing.
 */
export function removeFixtureRoot(path: string): void {
    const stat = lstatSync(path, { throwIfNoEntry: false });
    if (stat === undefined && !notedRoots.has(path)) return;
    const reason = reasonToLeave(path, stat);
    if (reason !== null) {
        nameLeft(path, reason);
        return;
    }
    rmSync(path, { recursive: true, force: true });
    notedRoots.delete(path);
}
