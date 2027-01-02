import { dirname, isAbsolute, sep } from "node:path";

const S_ISVTX = 0o1000;
const ROOT_UID = 0;
/** The id that Linux shows for every user and every group that a user namespace does not map. */
const OVERFLOW_ID = 65_534;
/** The directories that Eidnara makes in a data root, as `MANAGED_DIR_NAMES` in `crates/lease/src/ancestry.rs`. */
const MANAGED_DIR_NAMES: readonly string[] = ["eidnara", ".eidnara-coordination"];

/**
 * Whether `directory` gets no exception for the user's private group, so that `othersCanRename` is asked about it as
 * `strict`: the file system's root, a directory that has the name of one that Eidnara makes, and all below such a one.
 * Eidnara makes those with no write bit for the group, and no program of the user made the root. A relative path does not
 * name what lies above it, so each directory of one is held strictly too. The spelling of a path shows nothing about who
 * made it, so a name only ever takes the exception away, and once it has, it does so for all that lies below.
 */
export function isHeldStrictly(directory: string): boolean {
    return (
        !isAbsolute(directory) ||
        dirname(directory) === directory ||
        directory.split(sep).some((name) => MANAGED_DIR_NAMES.includes(name))
    );
}

/**
 * Whether somebody but the user and root can rename the entries of a directory. The sticky bit leaves that to each
 * entry's owner. Unless `strict` holds, the group's write bit counts for nothing where the group is the user's private
 * one, whose id is the process's group and equals the user's: a umask of 002 leaves that bit on each directory that a
 * program makes. Root's group can have members, and the overflow id stands for many groups. Node and Bun have no call that
 * reads an access list, so a directory that carries one passes here and is refused by the host, which asks for it.
 * `others_cannot_rename` in `crates/lease/src/ancestry.rs` is the same rule, and `ancestor-vectors.json` holds the
 * cases of both.
 */
export function othersCanRename(
    directory: { mode: number; gid: number },
    user: { uid: number | undefined; gid: number | undefined },
    strict: boolean,
): boolean {
    const privateGroup =
        user.uid !== ROOT_UID &&
        user.uid !== OVERFLOW_ID &&
        user.uid === user.gid &&
        user.uid === directory.gid;
    const writable = privateGroup && !strict ? 0o002 : 0o022;
    return (directory.mode & writable) !== 0 && (directory.mode & S_ISVTX) === 0;
}

/**
 * Whether a directory with a connection file, below one of the mode `above`, is the door of a daemon under another user
 * than `uid`: everyone can read it, and that user alone can change it. In a sticky directory that others can write
 * anybody can have made it, so it is no door there. All that stands above it is judged as for any other directory as
 * well. `Holder::of` in `crates/host-runtime/src/connection_file.rs` is the same rule.
 */
export function isDoor(
    directory: { uid: number; mode: number },
    above: number,
    uid: number | undefined,
): boolean {
    return (
        directory.uid !== uid &&
        directory.uid !== OVERFLOW_ID &&
        ((directory.mode | above) & 0o022) === 0
    );
}
