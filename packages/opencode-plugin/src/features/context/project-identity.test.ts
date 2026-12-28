import { afterEach, describe, expect, spyOn, test } from "bun:test";
import { type execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
    readGitEntry,
    resolveProjectIdentity,
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
    sessionHasProject,
} from "./project-identity";

function tempDir(): string {
    return mkdtempSync(join(tmpdir(), "eidnara-identity-"));
}

function returningRootCommit(rootCommit: string): typeof execFileSync {
    return (() => `${rootCommit}\n`) as typeof execFileSync;
}

afterEach(() => {
    __resetProjectIdentityForTests();
});

describe("resolveProjectRootDirectory", () => {
    test("a directory containing .git resolves to itself from a nested child", () => {
        const root = tempDir();
        try {
            mkdirSync(join(root, ".git"));
            const nested = join(root, "src", "deep");
            mkdirSync(nested, { recursive: true });
            expect(resolveProjectRootDirectory(nested)).toBe(realpathSync.native(root));
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a directory without .git resolves to its realpath", () => {
        const root = tempDir();
        try {
            const nested = join(root, "child");
            mkdirSync(nested);
            expect(resolveProjectRootDirectory(nested)).toBe(realpathSync.native(nested));
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a symlinked subtree beneath another checkout resolves to the link target's repository", () => {
        const root = tempDir();
        try {
            const outer = join(root, "outer");
            const target = join(root, "target");
            mkdirSync(join(outer, ".git"), { recursive: true });
            mkdirSync(join(target, ".git"), { recursive: true });
            mkdirSync(join(target, "subdir", "deep"), { recursive: true });
            symlinkSync(join(target, "subdir"), join(outer, "link"));
            expect(resolveProjectRootDirectory(join(outer, "link", "deep"))).toBe(
                realpathSync.native(target),
            );
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a symlinked subtree whose target has no .git resolves to the target's realpath, not the outer checkout", () => {
        const root = tempDir();
        try {
            const outer = join(root, "outer");
            const target = join(root, "target", "subdir", "deep");
            mkdirSync(join(outer, ".git"), { recursive: true });
            mkdirSync(target, { recursive: true });
            symlinkSync(join(root, "target", "subdir"), join(outer, "link"));
            expect(resolveProjectRootDirectory(join(outer, "link", "deep"))).toBe(
                realpathSync.native(target),
            );
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a missing directory walks its spelled ancestors to an existing .git", () => {
        const root = tempDir();
        try {
            mkdirSync(join(root, ".git"));
            expect(resolveProjectRootDirectory(join(root, "not", "created"))).toBe(
                realpathSync.native(root),
            );
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("readGitEntry", () => {
    test("git itself leaves a file in a linked worktree and a submodule, and a directory in a first checkout and a clone", () => {
        const base = realpathSync(tempDir());
        const inherited = Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_"));
        const env = {
            ...Object.fromEntries(inherited),
            GIT_CONFIG_NOSYSTEM: "1",
            GIT_CONFIG_GLOBAL: "/dev/null",
        };
        const git = (...args: string[]) => {
            const identity = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
            const options = [...identity, "-c", "protocol.file.allow=always"];
            const { status, stderr } = spawnSync("git", [...options, ...args], { cwd: base, env });
            expect(status, String(stderr)).toBe(0);
        };
        try {
            git("init", "-q", "first");
            git("-C", "first", "commit", "-q", "--allow-empty", "-m", "one");
            git("-C", "first", "worktree", "add", "-q", join(base, "linked"));
            git("clone", "-q", join(base, "first"), "clone");
            git("-C", "clone", "submodule", "add", "-q", join(base, "first"), "module");
            mkdirSync(join(base, "plain"));
            const isFile = (name: string) => readGitEntry(join(base, name))?.isFile;
            expect(isFile("linked")).toBe(true);
            expect(isFile("clone/module")).toBe(true);
            expect(isFile("first")).toBe(false);
            expect(isFile("clone")).toBe(false);
            expect(readGitEntry(join(base, "plain"))).toBeUndefined();
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });

    test("counts a creation time in whole milliseconds, and gives none where the time is not above zero", () => {
        const base = realpathSync(tempDir());
        writeFileSync(join(base, ".git"), "gitdir: /elsewhere\n");
        const stats = fs.statSync(join(base, ".git"));
        const stat = spyOn(fs, "statSync").mockReturnValue(stats);
        try {
            // `Date.now()` drops the fraction, so an entry of this millisecond would be ahead of it.
            stats.birthtimeMs = 1_798_407_682_890.5;
            expect(readGitEntry(base)).toEqual({ isFile: true, createdAtMs: 1_798_407_682_890 });
            // The change time stands beside it, and is not taken in its place.
            stats.birthtimeMs = 0;
            expect(stats.ctimeMs).toBeGreaterThan(0);
            expect(readGitEntry(base)).toStrictEqual({ isFile: true });
        } finally {
            stat.mockRestore();
            rmSync(base, { recursive: true, force: true });
        }
    });

    test("gives the time at which the entry itself was made, and no later change of the entry or its root moves it", () => {
        const base = realpathSync(tempDir());
        const linked = join(base, "linked");
        const first = join(base, "first");
        /** An instant that is apart from what was made before it and behind it by more than a tick of the file system's clock. */
        const instant = () => {
            Bun.sleepSync(30);
            const now = Date.now();
            Bun.sleepSync(30);
            return now;
        };
        try {
            for (const root of [linked, first]) mkdirSync(root);
            const behindTheRoots = instant();
            writeFileSync(join(linked, ".git"), "gitdir: /elsewhere\n");
            mkdirSync(join(first, ".git"));
            const behindTheEntries = instant();
            const made = [linked, first].map((root) => readGitEntry(root)?.createdAtMs);
            for (const time of made) {
                expect(time).toBeGreaterThanOrEqual(behindTheRoots);
                expect(time).toBeLessThan(behindTheEntries);
            }
            writeFileSync(join(linked, ".git"), "gitdir: /elsewhere/again\n");
            writeFileSync(join(first, ".git", "index"), "");
            for (const root of [linked, first]) writeFileSync(join(root, "a.txt"), "");
            expect([linked, first].map((root) => readGitEntry(root)?.createdAtMs)).toEqual(made);
            expect(readGitEntry(base)).toBeUndefined();
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });
});

describe("resolveProjectIdentity directory fallback", () => {
    test("refuses the exact canonical home directory unless the user opts in", () => {
        const fakeHome = tempDir();
        try {
            __setProjectIdentityTestHooks({ homeDirectory: () => fakeHome });
            expect(resolveProjectIdentityForSession(fakeHome)).toBeUndefined();
            expect(
                resolveProjectIdentityForSession(join(fakeHome, "a-project")),
            ).not.toBeUndefined();
        } finally {
            rmSync(fakeHome, { recursive: true, force: true });
        }
    });

    test("uses the canonical home directory's stable dir identity when opted in", () => {
        const fakeHome = tempDir();
        try {
            __setProjectIdentityTestHooks({ homeDirectory: () => fakeHome });
            const canonicalHome = realpathSync.native(fakeHome);
            const expected = `dir:${createHash("md5").update(canonicalHome, "utf8").digest("hex").slice(0, 12)}`;

            expect(resolveProjectIdentityForSession(fakeHome, true)).toBe(expected);
        } finally {
            rmSync(fakeHome, { recursive: true, force: true });
        }
    });

    test("resolves a project identity when sandbox policy denies realpath for the home directory", () => {
        const project = tempDir();
        const deniedHome = tempDir();
        const originalNative = realpathSync.native;
        const permissionDenied = (): NodeJS.ErrnoException => {
            const error = new Error("sandbox denied realpath") as NodeJS.ErrnoException;
            error.code = "EPERM";
            return error;
        };
        __setProjectIdentityTestHooks({ homeDirectory: () => deniedHome });
        Object.defineProperty(realpathSync, "native", {
            configurable: true,
            value: (() => {
                throw permissionDenied();
            }) as typeof realpathSync.native,
        });

        try {
            const expected = `dir:${createHash("md5")
                .update(project, "utf8")
                .digest("hex")
                .slice(0, 12)}`;
            expect(resolveProjectIdentityForSession(project)).toBe(expected);
        } finally {
            Object.defineProperty(realpathSync, "native", {
                configurable: true,
                value: originalNative,
            });
            rmSync(project, { recursive: true, force: true });
            rmSync(deniedHome, { recursive: true, force: true });
        }
    });

    test("keeps a contained repository distinct from the home identity", () => {
        const fakeHome = tempDir();
        const contained = join(fakeHome, "contained");
        try {
            mkdirSync(contained);
            mkdirSync(join(contained, ".git"));
            __setProjectIdentityTestHooks({
                execFileSync: returningRootCommit("abc1234"),
                homeDirectory: () => fakeHome,
            });
            const homeIdentity = resolveProjectIdentityForSession(fakeHome, true);
            const containedIdentity = resolveProjectIdentityForSession(contained, true);

            expect(homeIdentity).toBeDefined();
            expect(containedIdentity).toBe("git:abc1234");
            expect(containedIdentity).not.toBe(homeIdentity);
        } finally {
            rmSync(fakeHome, { recursive: true, force: true });
        }
    });

    test("requires home opt-in when a child inherits the home git repository", () => {
        const fakeHome = tempDir();
        const child = join(fakeHome, "nested", "project");
        try {
            mkdirSync(join(fakeHome, ".git"));
            mkdirSync(child, { recursive: true });
            __setProjectIdentityTestHooks({
                execFileSync: returningRootCommit("def5678"),
                homeDirectory: () => fakeHome,
            });
            const expectedHomeIdentity = `dir:${createHash("md5")
                .update(realpathSync.native(fakeHome), "utf8")
                .digest("hex")
                .slice(0, 12)}`;

            expect(resolveProjectIdentityForSession(fakeHome)).toBeUndefined();
            expect(resolveProjectIdentityForSession(child)).toBeUndefined();
            expect(resolveProjectIdentityForSession(fakeHome, true)).toBe(expectedHomeIdentity);
            expect(resolveProjectIdentityForSession(child, true)).toBe(expectedHomeIdentity);
        } finally {
            rmSync(fakeHome, { recursive: true, force: true });
        }
    });
    test("says whether a session has a project without starting Git, as the presence of the identity says it", () => {
        const fakeHome = tempDir();
        const elsewhere = tempDir();
        const child = join(fakeHome, "nested", "project");
        const contained = join(fakeHome, "contained");
        let gitStarts = 0;
        try {
            mkdirSync(join(fakeHome, ".git"));
            mkdirSync(child, { recursive: true });
            mkdirSync(join(contained, ".git"), { recursive: true });
            mkdirSync(join(elsewhere, ".git"));
            __setProjectIdentityTestHooks({
                execFileSync: (() => {
                    gitStarts += 1;
                    return "abc1234\n";
                }) as typeof execFileSync,
                homeDirectory: () => fakeHome,
            });
            // By the home rule: the home directory and a directory of the repository that starts there have a project with the opt-in alone; a repository of its own, below the home directory or elsewhere, has one.
            const cases: [directory: string, allowHomeProject: boolean, has: boolean][] = [
                [fakeHome, false, false],
                [fakeHome, true, true],
                [child, false, false],
                [child, true, true],
                [contained, false, true],
                [elsewhere, false, true],
            ];
            for (const [directory, allowHomeProject, has] of cases) {
                expect(sessionHasProject(directory, allowHomeProject)).toBe(has);
            }
            expect(gitStarts).toBe(0);
            for (const [directory, allowHomeProject, has] of cases) {
                expect(
                    resolveProjectIdentityForSession(directory, allowHomeProject) !== undefined,
                ).toBe(has);
            }
            // Naming the two repositories of their own is what asks Git.
            expect(gitStarts).toBe(2);
        } finally {
            rmSync(fakeHome, { recursive: true, force: true });
            rmSync(elsewhere, { recursive: true, force: true });
        }
    });

    test("flips dir: fallback to git: once a repo gains its first commit (no stale cache)", () => {
        const dir = tempDir();
        try {
            const first = resolveProjectIdentity(dir);
            expect(first).toMatch(/^dir:[0-9a-f]{12}$/);
            expect(resolveProjectIdentity(dir)).toBe(first);

            mkdirSync(join(dir, ".git"));
            __setProjectIdentityTestHooks({ execFileSync: returningRootCommit("abc1234") });

            const second = resolveProjectIdentity(dir);
            expect(second).toBe("git:abc1234");
            expect(second).not.toBe(first);
            expect(resolveProjectIdentity(dir)).toBe(second);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("derives a deterministic identity from grafted-history repos (multiple root commits)", () => {
        const dir = tempDir();
        try {
            mkdirSync(join(dir, ".git"));
            // Git may return multiple root commits after unrelated histories are merged.
            // Git may enumerate those root commits in different orders.
            // resolveProjectIdentity selects the lexicographically smallest root commit rather than the first result.
            __setProjectIdentityTestHooks({
                execFileSync: (() => "7e96b9e\n1e394c2\n4058752\n") as typeof execFileSync,
            });
            expect(resolveProjectIdentity(dir)).toBe("git:1e394c2");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("reuses a parent repository identity for subdirectory transient git failures", () => {
        const dir = tempDir();
        try {
            mkdirSync(join(dir, ".git"));
            __setProjectIdentityTestHooks({ execFileSync: returningRootCommit("def5678") });
            const parentIdentity = resolveProjectIdentity(dir);
            const subdir = join(dir, "nested", "child");
            mkdirSync(subdir, { recursive: true });

            __setProjectIdentityTestHooks({
                execFileSync: (() => {
                    throw new Error("temporary git failure");
                }) as typeof execFileSync,
            });

            expect(resolveProjectIdentity(subdir)).toBe(parentIdentity);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });
});
