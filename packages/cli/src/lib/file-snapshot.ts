import { lstatSync, mkdirSync, unlinkSync } from "node:fs";
import { dirname } from "node:path";
import { readJsoncBytes } from "@eidnara/opencode/shared/jsonc-parser";
import { replaceFileAtomic, resolveLinkTarget } from "./atomic-write";

interface TrackedFile {
    /** The path the caller named, which may be a symlink. */
    path: string;
    /** The regular file a write through `path` lands on, as `resolveLinkTarget` names it. */
    target: string;
}

/** What a write did to a file, for `WrittenFiles` to take back. */
export interface FileWrite extends TrackedFile {
    /** `null` where there was no file. */
    before: string | null;
    /** `null` where the file is gone. */
    after: string | null;
}

/** Why a writer left `path` as it is. `writer` is what ran, and `command` runs it again. */
export function changedMeanwhile(
    path: string,
    writer = "setup",
    command = "eidnara setup",
): string {
    return `${path} changed while ${writer} was running, so ${writer} wrote nothing there and that edit is kept. Run \`${command}\` again.`;
}

/**
 * Writes `after` in the place of `before`, the text that the caller read at `path`, `null` where there was no file. Where
 * the file holds another text by now, or the path cannot be resolved any more, it writes nothing and throws `refusal`. The
 * link is resolved once for the look and the write. An edit that is saved between the two is lost.
 */
export function writeOverRead(
    path: string,
    before: string | null,
    after: string,
    refusal: string = changedMeanwhile(path),
): FileWrite {
    let target: string;
    try {
        target = resolveLinkTarget(path);
    } catch (cause) {
        throw new Error(refusal, { cause });
    }
    if (currentText(target) !== before) throw new Error(refusal);
    replaceFileAtomic(target, after);
    return { path, target, before, after };
}

/**
 * The text of `target`, a path that was resolved, as the writers read it, and `null` where there is no file. It throws
 * where it cannot be read, and where a link has taken its place: that leads to a file that nobody compared. A file without
 * a byte is not opened, since Pi's reader does not open one either.
 */
function textOf(target: string): string | null {
    const entry = lstatSync(target, { throwIfNoEntry: false });
    if (entry === undefined) return null;
    if (entry.isSymbolicLink()) throw new Error(`${target} became a link`);
    return entry.isFile() && entry.size === 0 ? "" : readJsoncBytes(target);
}

/** {@link textOf}, and `undefined` where that throws. */
export function currentText(target: string): string | null | undefined {
    try {
        return textOf(target);
    } catch {
        return undefined;
    }
}

/**
 * The files that a run of setup may write, of which it can take back what it wrote: another program can save any of them
 * while setup runs. What {@link WrittenFiles.record} was handed is setup's alone. {@link WrittenFiles.run} takes each
 * change within its step for setup's.
 */
export class WrittenFiles {
    /** By target: the text ahead of setup's write and the one behind it. */
    private readonly written = new Map<string, FileWrite>();

    constructor(private readonly files: readonly TrackedFile[]) {}

    /** Notes a write that setup made; `undefined` is a writer that had nothing to write. */
    record(write: FileWrite | undefined): void {
        if (write === undefined) return;
        const earlier = this.written.get(write.target);
        // A text that another program saved between two writes of setup is not taken back either.
        const before = earlier?.after === write.before ? earlier.before : write.before;
        this.written.set(write.target, { ...write, before });
    }

    /**
     * For the conflict repair alone, which does not say what it wrote. Runs `step`, which writes at once, and records each
     * file that holds another text behind it, also where it throws. Each change between the two looks counts as setup's,
     * so what another program saves within the step is taken back with it.
     */
    run<T>(step: () => T): T {
        const before = this.files.map(({ target }) => currentText(target));
        try {
            return step();
        } finally {
            for (const [index, { path, target }] of this.files.entries()) {
                const was = before[index];
                const is = currentText(target);
                if (was === undefined || is === undefined || was === is) continue;
                this.record({ path, target, before: was, after: is });
            }
        }
    }

    /**
     * Puts each file that still holds what setup wrote back to the text ahead of that, the last one first, and removes one
     * that setup made. It goes on behind a failure, and then throws with the paths that it could not put back and with
     * those that somebody has changed since, which stay as they are. One that stands as it did ahead of setup needs
     * nothing. The look and the write are two steps: a save between them is lost.
     */
    undo(): void {
        const failed: string[] = [];
        const changed: string[] = [];
        for (const [target, { path, before, after }] of [...this.written].reverse()) {
            const now = currentText(target);
            if (now === before) continue;
            if (now !== after) {
                changed.push(path);
                continue;
            }
            try {
                if (before === null) {
                    unlinkSync(target);
                } else {
                    mkdirSync(dirname(target), { recursive: true });
                    replaceFileAtomic(target, before);
                }
            } catch {
                failed.push(path);
            }
        }
        const reasons = [
            ...(failed.length > 0 ? [`Could not restore: ${failed.join(", ")}`] : []),
            ...(changed.length > 0
                ? [`Changed after setup wrote it, so left as it is: ${changed.join(", ")}`]
                : []),
        ];
        if (reasons.length > 0) throw new Error(reasons.join(". "));
    }
}

/**
 * A file that two paths name is tracked once. Throws when a path cannot be looked at, or when an existing target cannot be
 * read as the writers read it, since nothing could put it back: the caller stops before any write instead.
 */
export function trackFiles(paths: Iterable<string>): WrittenFiles {
    const files: TrackedFile[] = [];
    for (const path of paths) {
        // `resolveLinkTarget` passes over a path that cannot be looked at, and this throws.
        lstatSync(path, { throwIfNoEntry: false });
        // Resolving the link preserves a dangling link: `undo` removes its target, not the link. A writer resolves it the
        // same way, so that a file has one record.
        const target = resolveLinkTarget(path);
        if (files.some((file) => file.target === target)) continue;
        try {
            textOf(target);
        } catch (error) {
            throw new Error(`Cannot read ${target} to record it for rollback`, { cause: error });
        }
        files.push({ path, target });
    }
    return new WrittenFiles(files);
}
