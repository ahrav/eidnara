// The shared part of the generated root vectors: a tree's entries, their build under a directory, and the
// plugin's answer for one case. An outside seat's research lane (h80, attack, review); no gate runs it.
import { chmodSync, existsSync, mkdirSync, realpathSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import path from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
} from "../../../../packages/opencode-plugin/src/features/context/project-identity";

/** One entry of a tree, with paths relative to the tree's directory. `under` is a link's absolute target, given
 *  relative to the tree's directory; `closed` is a directory that nobody may enter once the tree stands. */
export type Entry =
    | { dir: string }
    | { file: string }
    | { link: string; to: string }
    | { link: string; under: string }
    | { closed: string };

export interface Case {
    /** The mapped directory's spelling, relative to the tree's directory. */
    directory: string;
    /** The home directory's spelling, relative to the tree's directory, or none. */
    home: string | null;
    /** The plugin's root under the runtime that generated the case, relative to the tree's directory. */
    plugin: string | null;
    /** Whether the folded spelling resolves, and to a directory: where it does not, the vectors of
     *  `root-parity.json` name a difference, and the gateway binds nothing. */
    resolves: boolean;
    is_dir: boolean;
    /** The answer the contract gives the gateway: the plugin's, or none under a named difference. */
    expected: string | null;
}

export interface Tree {
    name: string;
    tree: Entry[];
    cases: Case[];
}

/** Refuses a directory under a checkout: a `.git` above the trees would be the root of every case with none. */
export function assertNoGitAbove(directory: string): void {
    for (let above = directory; above !== path.dirname(above); above = path.dirname(above)) {
        if (existsSync(path.join(above, ".git"))) throw new Error(`${above} holds .git`);
    }
}

export function buildTree(base: string, entries: Entry[]): void {
    mkdirSync(base);
    for (const entry of entries) {
        if ("dir" in entry) mkdirSync(path.join(base, entry.dir));
        else if ("file" in entry) writeFileSync(path.join(base, entry.file), "gitdir: elsewhere\n");
        else if ("under" in entry) symlinkSync(path.join(base, entry.under), path.join(base, entry.link));
        else if ("link" in entry) symlinkSync(entry.to, path.join(base, entry.link));
    }
    for (const entry of entries) {
        if ("closed" in entry) chmodSync(path.join(base, entry.closed), 0o000);
    }
}

const relativeTo = (base: string, root: string): string => path.relative(base, root) || ".";

/** Whether a home directory's spelling holds a parent component. */
export const holdsParent = (home: string | null): boolean =>
    home !== null && home.split("/").includes("..");

/** The plugin's answer for one case of the tree at `base`, under the runtime that runs this file. */
export function answer(
    base: string,
    directory: string,
    home: string | null,
): Pick<Case, "plugin" | "resolves" | "is_dir" | "expected"> {
    __resetProjectIdentityForTests();
    __setProjectIdentityTestHooks({
        // Joined by hand: `path.join` would fold a parent component out of either spelling.
        homeDirectory: () => (home === null ? path.join(base, "no-home") : `${base}/${home}`),
        // Git answers one root commit, so no case starts a process.
        execFileSync: (() => "0123456789abcdef0123456789abcdef01234567\n") as never,
    });
    const spelled = `${base}/${directory}`;
    const binds = resolveProjectIdentityForSession(spelled, false) !== undefined;
    const plugin = binds ? relativeTo(base, resolveProjectRootDirectory(spelled)) : null;
    __resetProjectIdentityForTests();
    __setProjectIdentityTestHooks({});
    let resolves = false;
    let isDir = false;
    try {
        const real = realpathSync.native(path.resolve(spelled));
        resolves = true;
        isDir = statSync(real).isDirectory();
    } catch {
        // The folded spelling does not resolve.
    }
    return { plugin, resolves, is_dir: isDir, expected: resolves && isDir ? plugin : null };
}

export const runtime = (): string =>
    process.versions.bun ? `bun ${process.versions.bun}` : `node ${process.versions.node}`;
