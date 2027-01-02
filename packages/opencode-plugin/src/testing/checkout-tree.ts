import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { KernelClientResolver } from "../shared/kernel-client";

/** What the memory surfaces say of a root whose `.git` entry is a file, word for word. */
export const OWN_PROJECT_SENTENCE =
    "This is a linked worktree or a submodule of another checkout. To Eidnara it is a project of its own: nothing stated in that checkout is given or listed here.";

/** What both harnesses say in a folder of the checkout at `root`, word for word. */
export const sharedFolderSentence = (root: string) =>
    `This folder lies in the checkout ${root} and shares its memory.`;

/** What OpenCode says in a folder of that checkout under which Eidnara already keeps something, word for word. */
export const ownFolderSentence = (root: string) =>
    `This folder lies in the checkout ${root} and keeps a memory of its own, apart from it.`;

/** What the daemon counts under the key of a folder where `method` asks, with `held` over an empty folder's answer. */
export function folderCounts(method: string, held: Record<string, unknown> = {}) {
    if (method === "eidnara_note") {
        const { note = "No session notes or conditional notes." } = held;
        return { content: [{ type: "text", text: `## Notes\n\n${note}` }], isError: false };
    }
    const queue = { pending: 0, prepared: 0, completed: 0, failed: 0 };
    const counts = method === "kernel.project.show" ? { memories: 0 } : queue;
    const known = Object.keys(held).filter((name) => name === "state" || name in counts);
    const own = Object.fromEntries(known.map((name) => [name, held[name]]));
    return { state: { kind: "available" }, ...counts, ...own };
}

/** Whether `method` with `body` is one of the three questions whether a folder is used. The note tool's own read names more. */
export const asksOfFolder = (method: string, body: unknown) =>
    method === "kernel.project.show" ||
    method === "memory.capture.status" ||
    (method === "eidnara_note" &&
        Object.keys((body as { arguments: object }).arguments).join() === "action,filter");

/** What the memory surfaces say of a checkout made `age` whose project has a memory for the block, word for word. */
export const youngCheckoutSentence = (age: string) =>
    `This checkout was made ${age}. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.`;

/**
 * Directories as git lays them out: `first` holds a `.git` directory, `linked` a `.git` file, `below` and
 * `belowLinked` lie inside them, and `plain` is in no checkout. The test removes the tree.
 */
export function checkoutTree() {
    const base = realpathSync(mkdtempSync(join(tmpdir(), "checkout-tree-")));
    const first = join(base, "first");
    const linked = join(base, "linked");
    const below = join(first, "services", "api");
    const belowLinked = join(linked, "services");
    const plain = join(base, "plain");
    for (const directory of [join(first, ".git"), below, belowLinked, plain]) {
        mkdirSync(directory, { recursive: true });
    }
    writeFileSync(join(linked, ".git"), `gitdir: ${join(first, ".git", "worktrees", "linked")}\n`);
    const remove = () => rmSync(base, { recursive: true, force: true });
    return { base, first, linked, below, belowLinked, plain, remove };
}

/** `resolve` for a user whose own settings file names `folders` in `memory.beside_checkout`. */
export const naming =
    (resolve: KernelClientResolver, ...folders: string[]): KernelClientResolver =>
    (scope) =>
        Object.assign(resolve(scope), { besideCheckout: folders });
