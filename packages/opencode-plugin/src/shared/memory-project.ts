/**
 * The words by which each surface names the project whose memory it read. Memory is kept under a root: a session of
 * Pi reads all of it under the root of the checkout. One of OpenCode has its block, capture and list under its own
 * directory, and the agent's memory search, its memory tool and the count under the root of the checkout. The two
 * differ below that root alone. So a caller of Pi gives the root, and one of OpenCode the directory of the session.
 */

import { resolve } from "node:path";
import type { LoadedOffSources } from "../config/project-security";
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
 * Block, capture and list use `session`. When `root !== session`, memory search and the memory tool use `checkout`.
 * A caller that has read memory passes the `root` it read under.
 */
export function memoryRoots(
    directory: string,
    root = resolveProjectRootDirectory(directory),
): { session: string; checkout?: string } {
    const session = physicalIdentityPath(directory) ?? resolve(directory);
    return root === session ? { session } : { session, checkout: root };
}

function unmarkable(checkout: string): string {
    return `An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at ${shownFilePath(checkout)} to list and change its memories.`;
}

export function statusProjectLines(directory: string, root?: string): string[] {
    const { session, checkout } = memoryRoots(directory, root);
    return [
        "### Memory Project",
        ...(checkout === undefined
            ? [`- ${shownFilePath(session)}`, ...ownProjectLines(session)]
            : [
                  `- Block, capture and list: ${shownFilePath(session)}`,
                  `- Memory search, memory tool and the count: ${shownFilePath(checkout)}`,
                  unmarkable(checkout),
              ]),
    ];
}

/**
 * What the list, `show` and a mark of a session below a checkout's root say behind their answer: they go by the
 * session's own directory, and the checkout's memories, which the search goes by, are listed from a session started at
 * its root. Nothing in a session whose two roots are one.
 */
export function listProjectLines(directory: string): string[] {
    const { session, checkout } = memoryRoots(directory);
    if (checkout === undefined) return [];
    return [
        `The list, show and a mark of this session go by ${shownFilePath(session)}, and not by the memories of ${shownFilePath(checkout)}.`,
        unmarkable(checkout),
    ];
}

/** When the root of a search and that of its session differ, the prefix of the answer says which operations use each root. */
export function searchProjectLead(directory: string, root: string): string {
    const { session, checkout } = memoryRoots(directory, root);
    if (checkout === undefined) return "";
    return `Memory search and the memory tool go by the memories of ${shownFilePath(checkout)}; this session's block, capture and list go by ${shownFilePath(session)}.\n${unmarkable(checkout)}\n\n`;
}

/** `shownFilePath` budgets the path suffix in UTF-16 units; `widthOf` measures the displayed path in columns. */
export function shownRootEnd(root: string, columns: number, widthOf: (text: string) => number) {
    let shown = shownFilePath(root);
    for (let limit = columns; limit > 0 && widthOf(shown) > columns; limit--) {
        shown = shownFilePath(root, limit);
    }
    return shown;
}

/**
 * Whether the sessions of `directory` go by the home directory, which is no project until `allowsHome`. `undefined` for a
 * user whose home cannot be looked up, who has no session.
 */
function isHomeWithoutProject(directory: string, allowsHome?: boolean): boolean | undefined {
    try {
        return goesByHome(directory) && allowsHome !== true;
    } catch {
        return undefined;
    }
}

/**
 * What a doctor warns of in a directory whose sessions have no project, since it goes by the home directory. Nothing where
 * no configuration was `loaded` or the user's own file gave no object: that file can set the key all the same, and the
 * doctor says what is wrong with it.
 */
export function noProjectWarning(
    directory: string,
    loaded?: { config: LoadedOffSources & { allow_home_project?: boolean } },
): string | undefined {
    const { memoryOffSources = [], allow_home_project } = loaded?.config ?? {};
    const isUnread = memoryOffSources.some(({ tier, unread }) => tier === "user" && unread);
    return loaded && !isUnread && isHomeWithoutProject(directory, allow_home_project)
        ? 'Eidnara has no project for a session in this directory: its project root is your home directory, which is a project only where your own file sets "allow_home_project": true.'
        : undefined;
}

/** Nothing for a directory whose sessions have no project. */
export function doctorProjectLines(directory: string, allowsHome?: boolean): string[] {
    if (isHomeWithoutProject(directory, allowsHome) !== false) return [];
    const { session, checkout } = memoryRoots(directory);
    return [
        `Project: ${shownFilePath(session)}. Memory is kept under this path; another worktree or clone has its own.`,
        ...(checkout === undefined
            ? ownProjectLines(session)
            : [
                  `A session's memory search, memory tool and count go by ${shownFilePath(checkout)}.`,
              ]),
    ];
}
