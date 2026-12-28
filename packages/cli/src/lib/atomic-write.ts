import { randomBytes } from "node:crypto";
import {
    chmodSync,
    lstatSync,
    mkdirSync,
    readlinkSync,
    realpathSync,
    renameSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { basename, dirname, join, resolve } from "node:path";

/**
 * An existing symlink resolves to its target, so `renameSync` replaces the target, not the link.
 * A dangling symlink resolves to its missing target, preserving the link.
 * The staged file is created no more permissively than the existing regular file.
 * A failed write or rename removes the staged sibling before the error propagates.
 * Callers need not create the parent directory.
 *
 * A symlink resolves to its target before renameSync, preserving the symlink.
 */
export function writeFileAtomic(targetPath: string, data: string): void {
    replaceFileAtomic(resolveLinkTarget(targetPath), data);
}

/**
 * {@link writeFileAtomic} for a path that `resolveLinkTarget` has resolved and whose text the caller has compared. A
 * link that took the place of that file since is replaced and not followed.
 */
export function replaceFileAtomic(finalPath: string, data: string): void {
    mkdirSync(dirname(finalPath), { recursive: true });
    const mode = existingFileMode(finalPath);
    const tmpPath = `${finalPath}.${process.pid}.${randomBytes(6).toString("hex")}.tmp`;
    try {
        writeFileSync(tmpPath, data, { encoding: "utf-8", mode: mode ?? 0o666 });
        // open(2) masks the creation mode with the umask; chmod restores the exact bits.
        if (mode !== undefined) chmodSync(tmpPath, mode);
        renameSync(tmpPath, finalPath);
    } catch (error) {
        rmSync(tmpPath, { force: true });
        throw error;
    }
}

const MAX_LINK_HOPS = 32;

/**
 * A read-modify-write that reads through a symlink and then writes through it
 * again resolves the link twice, and a link retargeted in between makes the
 * write land on the new target with the old target's contents. Callers resolve
 * once and use the result for both the read and the write, or write through
 * `writeOverRead`, which compares the target of the write with the text that was read.
 * A missing file is named by the real path of its nearest directory that exists, so
 * that it has one name, and a link among its directories that moves later leads nowhere else.
 */
export function resolveLinkTarget(path: string): string {
    try {
        return realpathSync.native(path);
    } catch {
        // realpath rejects a dangling link, so the chain is followed by hand to its missing end.
        // A chain that never reaches a non-link is an error: renaming over the unresolved entry would replace the user's link with a file.
        const seen = new Set<string>();
        let current = path;
        for (let hop = 0; hop < MAX_LINK_HOPS; hop++) {
            let link: string;
            try {
                const entry = lstatSync(current, { throwIfNoEntry: false });
                if (!entry?.isSymbolicLink()) return byRealParent(current);
                link = readlinkSync(current);
            } catch {
                return current;
            }
            if (seen.has(current)) {
                throw new Error(
                    `symlink cycle while resolving config target ${path} at ${current}`,
                );
            }
            seen.add(current);
            current = resolve(dirname(byRealParent(current)), link);
        }
        throw new Error(
            `symlink chain for config target ${path} exceeds ${MAX_LINK_HOPS} hops at ${current}`,
        );
    }
}

function byRealParent(path: string): string {
    const parent = dirname(path);
    if (parent === path) return path;
    try {
        return join(realpathSync.native(parent), basename(path));
    } catch {
        return join(byRealParent(parent), basename(path));
    }
}

function existingFileMode(path: string): number | undefined {
    try {
        const stat = statSync(path, { throwIfNoEntry: false });
        return stat?.isFile() ? stat.mode & 0o777 : undefined;
    } catch {
        return undefined;
    }
}
