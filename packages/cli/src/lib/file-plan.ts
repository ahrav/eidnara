import { existsSync, lstatSync, mkdirSync, realpathSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { writeFileAtomicSync } from "@eidnara/opencode/shared/atomic-file";
import { readJsoncBytes } from "@eidnara/opencode/shared/jsonc-parser";

/** One file that a command rewrites, with the whole text that it gets. */
export interface PlannedFile {
    /** The path as the user knows it, which can be a link. */
    readonly path: string;
    /** Where the write lands; see {@link resolveTarget}. */
    readonly file: string;
    /** The text that `after` was made from, or `null` where there was no file. */
    readonly before: string | null;
    readonly after: string;
}

/**
 * The file that the system finds at `path`, or `path` itself where nothing is there. A caller resolves
 * once and reads and writes what comes back, so a link that is turned in between leads neither astray.
 * Where nothing is there yet a directory above can still be turned; a file found at the write stops it.
 * A link that the system cannot follow, at `path` or above it, is refused: where its text would lead is
 * not computed.
 */
export function resolveTarget(path: string): string {
    if (lstatSync(path, { throwIfNoEntry: false }) === undefined) {
        const above = dirname(path);
        if (above !== path) resolveTarget(above);
        return resolve(path);
    }
    try {
        return realpathSync.native(path);
    } catch (error) {
        const { code } = error as NodeJS.ErrnoException;
        throw new Error(
            `${path} is a link that cannot be followed (${code}). Put right what it leads to, or remove the link`,
            { cause: error },
        );
    }
}

/** A write that failed. The message says what is written and what is not. */
export class UnwrittenFilesError extends Error {
    constructor(
        readonly written: readonly PlannedFile[],
        left: readonly PlannedFile[],
        cause: unknown,
    ) {
        const names = (files: readonly PlannedFile[]) => files.map(({ path }) => path).join(", ");
        const reason = cause instanceof Error ? cause.message : String(cause);
        super(
            `Could not write ${left[0]?.path}: ${reason}.\n` +
                `Written: ${names(written) || "nothing"}. Not written: ${names(left)}.`,
            { cause },
        );
        this.name = "UnwrittenFilesError";
    }
}

/**
 * Writes each file that changes, once and in the order given, and undoes nothing: the order has to leave
 * the user with a harness that works behind every write, and a second run goes on where this one stopped.
 * It stops at the first file that cannot be written or that no longer holds the text its plan was made
 * from. The look and the write are two steps, so a save between them is lost.
 */
export function writePlanned(
    files: readonly PlannedFile[],
    afterWrite: (path: string) => void = () => {},
): void {
    const due = files.filter(({ before, after }) => before !== after);
    const written: PlannedFile[] = [];
    try {
        for (const planned of due) {
            const { path, file, before, after } = planned;
            if ((existsSync(file) ? readJsoncBytes(file) : null) !== before) {
                throw new Error("it changed after it was read");
            }
            mkdirSync(dirname(file), { recursive: true });
            writeFileAtomicSync(file, after);
            written.push(planned);
            afterWrite(path);
        }
    } catch (error) {
        throw new UnwrittenFilesError(written, due.slice(written.length), error);
    }
}

/** Whether `error` ended a run that had written some of its files. */
export function stoppedPartWay(error: unknown): boolean {
    return error instanceof UnwrittenFilesError && error.written.length > 0;
}

/** The last line of a setup that `error` ended. */
export function describeStop(error: unknown): string {
    return stoppedPartWay(error)
        ? "Setup stopped part-way: what is written stays. Run setup again to finish it."
        : "Setup stopped: nothing was changed.";
}
