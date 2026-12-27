/**
 * The words by which each surface names the project whose memory it read. Memory is kept under a root: a session of
 * Pi reads all of it under the root of the checkout. One of OpenCode has its block, capture and list under its own
 * directory, and the agent's memory search, its memory tool and the count under the root of the checkout. The two
 * differ below that root alone. So a caller of Pi gives the root, and one of OpenCode the directory of the session.
 */

import { resolve } from "node:path";
import { shownFilePath } from "../config/schema/eidnara";
import {
    physicalIdentityPath,
    readGitEntry,
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
} from "../features/context/project-identity";

const OWN_PROJECT =
    "This is a linked worktree or a submodule of another checkout. To Eidnara it is a project of its own: nothing stated in that checkout is given or listed here.";

/** The line behind a root whose memory another checkout of the repository does not share, though git ties the two. */
export function ownProjectLines(root: string): string[] {
    return readGitEntry(root)?.isFile ? [OWN_PROJECT] : [];
}

/** `checkout` is absent where `own` is the root of its checkout, or lies in none. */
export function memoryRoots(directory: string): { own: string; checkout?: string } {
    const own = physicalIdentityPath(directory) ?? resolve(directory);
    const checkout = resolveProjectRootDirectory(directory);
    return checkout === own ? { own } : { own, checkout };
}

function unmarkable(checkout: string): string {
    return `An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at ${shownFilePath(checkout)} to list and change its memories.`;
}

export function statusProjectLines(directory: string): string[] {
    const { own, checkout } = memoryRoots(directory);
    return [
        "### Memory Project",
        ...(checkout === undefined
            ? [`- ${shownFilePath(own)}`, ...ownProjectLines(own)]
            : [
                  `- Block, capture and list: ${shownFilePath(own)}`,
                  `- Memory search, memory tool and the count: ${shownFilePath(checkout)}`,
                  unmarkable(checkout),
              ]),
    ];
}

/** What stands ahead of the memories that a search found, or of its miss. */
export function searchProjectLines(directory: string): string[] {
    const { own, checkout } = memoryRoots(directory);
    if (checkout === undefined) return [];
    return [
        `Memory search and the memory tool go by the memories of ${shownFilePath(checkout)}; this session's block, capture and list go by ${shownFilePath(own)}.`,
        unmarkable(checkout),
    ];
}

/** Whether a session in `directory` has a project. One of the home directory waits for `allowsHome`, and a user whose home cannot be looked up has no session. */
function hasProject(directory: string, allowsHome?: boolean): boolean {
    try {
        return resolveProjectIdentityForSession(directory, allowsHome) !== undefined;
    } catch {
        return false;
    }
}

/** Nothing for a directory whose sessions have no project. */
export function doctorProjectLines(directory: string, allowsHome?: boolean): string[] {
    if (!hasProject(directory, allowsHome)) return [];
    const { own, checkout } = memoryRoots(directory);
    return [
        `Project: ${shownFilePath(own)}. Memory is kept under this path; another worktree or clone has its own.`,
        ...(checkout === undefined
            ? ownProjectLines(own)
            : [
                  `A session's memory search, memory tool and count go by ${shownFilePath(checkout)}.`,
              ]),
    ];
}
