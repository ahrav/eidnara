import { existsSync, lstatSync, mkdirSync, unlinkSync } from "node:fs";
import { dirname } from "node:path";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { resolveLinkTarget, writeFileAtomic } from "./atomic-write";

interface TrackedFile {
    /** The path the caller named, which may be a symlink. */
    path: string;
    /** The regular file a write through `path` lands on; equal to `path` when it is not a link. */
    target: string;
}

/** The text of `target`, `null` where there is no file, and `undefined` where it cannot be read. */
function currentText(target: string): string | null | undefined {
    try {
        return existsSync(target) ? readRegularFileSync(target) : null;
    } catch {
        return undefined;
    }
}

/**
 * The files that a run of setup may write, of which it can take back what it wrote and nothing else: another program can
 * save any of them while setup runs.
 */
export class WrittenFiles {
    /** By target: the text ahead of setup's write and the one behind it. */
    private readonly written = new Map<
        string,
        { path: string; before: string | null; after: string | null }
    >();

    constructor(private readonly files: readonly TrackedFile[]) {}

    /**
     * Runs `step`, which writes at once, and notes each file that holds another text behind it, also where it throws. Each
     * change between the two looks counts as setup's, so what another program saves within the step is taken back with it.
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
                const earlier = this.written.get(target);
                // A text that another program saved between two writes of setup is not taken back either.
                const ahead = earlier?.after === was ? earlier.before : was;
                this.written.set(target, { path, before: ahead, after: is });
            }
        }
    }

    /**
     * Puts each file that still holds what setup wrote back to the text ahead of that, the last one first, and removes one
     * that setup made. It goes on behind a failure, and then throws with the paths that it could not put back and with
     * those that somebody has changed since, which stay as they are. The look and the write are two steps: a save between
     * them is lost.
     */
    undo(): void {
        const failed: string[] = [];
        const changed: string[] = [];
        for (const [target, { path, before, after }] of [...this.written].reverse()) {
            if (currentText(target) !== after) {
                changed.push(path);
                continue;
            }
            try {
                if (before === null) {
                    unlinkSync(target);
                } else {
                    mkdirSync(dirname(target), { recursive: true });
                    writeFileAtomic(target, before);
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
 * Paths are deduplicated. Throws when an existing target cannot be read, since nothing could put it back: the caller
 * stops before any write instead.
 */
export function trackFiles(paths: Iterable<string>): WrittenFiles {
    const files: TrackedFile[] = [];
    for (const path of new Set(paths)) {
        let target = path;
        // Resolving the link preserves a dangling link: `undo` removes its target, not the link.
        if (lstatSync(path, { throwIfNoEntry: false })?.isSymbolicLink()) {
            target = resolveLinkTarget(path);
        }
        if (existsSync(target)) {
            try {
                readRegularFileSync(target);
            } catch (error) {
                throw new Error(`Cannot read ${target} to record it for rollback`, {
                    cause: error,
                });
            }
        }
        files.push({ path, target });
    }
    return new WrittenFiles(files);
}
