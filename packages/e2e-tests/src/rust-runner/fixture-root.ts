import { type BigIntStats, lstatSync, rmSync } from "node:fs";

/** The directories the fixtures of this process made or were given, each by its identity on the disk. */
const notedRoots = new Map<string, { dev: bigint; ino: bigint; inUse: boolean }>();

/** Tells, in the test's output, what a fixture did not end or remove. Another user can have chosen the path's name. */
export function nameLeft(path: string, reason: string): void {
    console.warn(`[fixture] left ${path}: ${reason}`.replace(/\p{Cc}/gu, "?"));
}

/**
 * Notes which directory stands at `path`, for `removeFixtureRoot`, and returns `path`. A path is noted where the
 * directory is made, or by the first line that holds it where another function made it. The first note stands until
 * the directory is removed, so a later one never takes a directory put in its place for the noted one. A host that starts
 * on the root notes it `inUse`.
 */
export function noteFixtureRoot(path: string, inUse = false): string {
    const noted = notedRoots.get(path);
    const { dev, ino } = noted ?? lstatSync(path, { bigint: true });
    notedRoots.set(path, { dev, ino, inUse: inUse || noted?.inUse === true });
    return path;
}

function identityAt(path: string): BigIntStats | undefined {
    return lstatSync(path, { bigint: true, throwIfNoEntry: false });
}

/** Why the directory at `path` is not known to be the noted one; `null` where it is. */
export function reasonToLeave(path: string): string | null {
    const stat = identityAt(path);
    const noted = notedRoots.get(path);
    if (noted === undefined) return "no fixture noted it";
    if (stat === undefined) return "it is gone";
    if (stat.isSymbolicLink()) return "it is a symbolic link";
    if (!stat.isDirectory() || stat.uid !== BigInt(process.getuid?.() ?? -1)) {
        return "it is not a directory owned by this user";
    }
    if (stat.dev !== noted.dev || stat.ino !== noted.ino) return "another directory stands there";
    return null;
}

/**
 * Removes the directory noted at `path`. Whatever else stands there is left and named, and so is a path that is gone, and
 * a directory in which another noted root stands that a host uses or that is not the noted one.
 */
export function removeFixtureRoot(path: string): void {
    const inner = [...notedRoots].find(
        ([root, { inUse }]) =>
            root.startsWith(`${path}/`) &&
            identityAt(root) !== undefined &&
            (inUse || reasonToLeave(root) !== null),
    );
    const reason = reasonToLeave(path) ?? (inner ? `${inner[0]} still stands` : null);
    if (reason !== null) {
        nameLeft(path, reason);
        return;
    }
    rmSync(path, { recursive: true, force: true });
    notedRoots.delete(path);
}
