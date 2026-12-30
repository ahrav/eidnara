/**
 * The words by which each surface names the project whose memory it read. Memory is kept under a root: that of the
 * checkout which holds the session's directory, or the directory itself outside of one. Both harnesses go by it for all
 * of a session, and in a folder below it they say so in one sentence.
 */

import { resolve } from "node:path";
import { shownFilePath } from "../config/schema/eidnara";
import {
    goesByHome,
    physicalIdentityPath,
    readGitEntry,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";
import { formatAge } from "./format-age";

const OWN_PROJECT =
    "This is a linked worktree or a submodule of another checkout. To Eidnara it is a project of its own: nothing stated in that checkout is given or listed here.";

const YOUNG_CHECKOUT_MS = 7 * 24 * 60 * 60 * 1000;

/**
 * What is said of a checkout made within seven days whose project has a memory that can enter the block: its path may
 * have held another checkout before. A memory carries no time of its making, so nothing says whether one is older than
 * the checkout. Where the file system, or a runtime that is refused `statx`, gives the change time as the creation
 * time, a `.git` directory reads as made at its last change, such as a commit.
 */
export function youngCheckoutNotice(
    createdAtMs: number | undefined,
    nowMs: number,
    blockMemories: number,
): string | undefined {
    if (blockMemories === 0 || createdAtMs === undefined) return undefined;
    const ageMs = nowMs - createdAtMs;
    if (ageMs < 0 || ageMs >= YOUNG_CHECKOUT_MS) return undefined;
    return `This checkout was made ${formatAge(createdAtMs, nowMs)}. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.`;
}

/**
 * The lines behind a root, by one read of its `.git` entry: that another checkout of the repository does not share its
 * memory, though git ties the two, and when a young checkout was made. A surface that gives no
 * count of the memories that can enter the block says nothing of the latter.
 */
export function ownProjectLines(root: string, blockMemories = 0): string[] {
    const entry = readGitEntry(root);
    const young = youngCheckoutNotice(entry?.createdAtMs, Date.now(), blockMemories);
    return [...(entry?.isFile ? [OWN_PROJECT] : []), ...(young === undefined ? [] : [young])];
}

/**
 * That a session's `directory` shares the memory of the checkout that holds it, or `undefined` where it is that `root`
 * itself. A caller that has read memory passes the `root` it read under.
 */
export function sharedFolderNotice(
    directory: string,
    root = resolveProjectRootDirectory(directory),
): string | undefined {
    const own = physicalIdentityPath(directory) ?? resolve(directory);
    if (own === (physicalIdentityPath(root) ?? root)) return undefined;
    return `This folder lies in the checkout ${shownFilePath(root)} and shares its memory.`;
}

/** What stands under the root of a session in `directory`: that they share memory, and the lines of {@link ownProjectLines}. */
export function sessionProjectLines(directory: string, root: string, blockMemories = 0): string[] {
    const shared = sharedFolderNotice(directory, root);
    return [...(shared === undefined ? [] : [shared]), ...ownProjectLines(root, blockMemories)];
}

export function statusProjectLines(
    directory: string,
    root = resolveProjectRootDirectory(directory),
): string[] {
    return [
        "### Memory Project",
        `- ${shownFilePath(root)}`,
        ...sessionProjectLines(directory, root),
    ];
}

/** `shownFilePath` budgets the path suffix in UTF-16 units; `widthOf` measures the displayed path in columns. */
export function shownRootEnd(root: string, columns: number, widthOf: (text: string) => number) {
    let shown = shownFilePath(root);
    for (let limit = columns; limit > 0 && widthOf(shown) > columns; limit--) {
        shown = shownFilePath(root, limit);
    }
    return shown;
}

/** Whether a session in `directory` has a project. One of the home directory waits for `allowsHome`, and a user whose home cannot be looked up has no session. */
function hasProject(directory: string, allowsHome?: boolean): boolean {
    try {
        return !goesByHome(directory) || allowsHome === true;
    } catch {
        return false;
    }
}

/** Nothing for a directory whose sessions have no project. */
export function doctorProjectLines(directory: string, allowsHome?: boolean): string[] {
    if (!hasProject(directory, allowsHome)) return [];
    const root = resolveProjectRootDirectory(directory);
    return [
        `Project: ${shownFilePath(root)}. Memory is kept under this path; another worktree or clone has its own.`,
        ...ownProjectLines(root),
    ];
}
