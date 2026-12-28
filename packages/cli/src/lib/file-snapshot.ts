import { existsSync, mkdirSync, unlinkSync } from "node:fs";
import { dirname } from "node:path";
import { readJsoncBytes } from "@eidnara/opencode/shared/jsonc-parser";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { resolveLinkTarget, writeFileAtomic } from "./atomic-write";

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

/** Whether `target` still reads as it did when a writer read `before`; a file that cannot be read does not. */
function stillReads(target: string, before: string | null): boolean {
    try {
        return readJsoncBytes(target) === before;
    } catch (error) {
        return before === null && (error as NodeJS.ErrnoException).code === "ENOENT";
    }
}

/**
 * Writes `after` in the place of `before`, the text that the caller read at `path`, `null` where there was no file. Where
 * the file holds another text by now it writes nothing and throws `refusal`. The link is resolved once for the look and
 * the write. An edit that is saved between the two is lost.
 */
export function writeOverRead(
    path: string,
    before: string | null,
    after: string,
    refusal: string = changedMeanwhile(path),
): FileWrite {
    const target = resolveLinkTarget(path);
    if (!stillReads(target, before)) throw new Error(refusal);
    writeFileAtomic(target, after);
    return { path, target, before, after };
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
        // Resolving the link preserves a dangling link: `undo` removes its target, not the link. A writer resolves it the
        // same way, so that a file has one record.
        const target = resolveLinkTarget(path);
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
