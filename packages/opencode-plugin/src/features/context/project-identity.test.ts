import { afterEach, describe, expect, test } from "bun:test";
import type { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
    resolveProjectIdentity,
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
    resolveSessionProjectRootDirectory,
    sessionDirectoryResolvesToHome,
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

function homeIdentity(home: string): string {
    const hash = createHash("md5").update(realpathSync.native(home), "utf8").digest("hex");
    return `dir:${hash.slice(0, 12)}`;
}

/** The fixture uses `.git/HEAD` to model a home repository created by `git init`. */
function homeCheckout(): string {
    const home = realpathSync.native(tempDir());
    mkdirSync(join(home, ".git"));
    writeFileSync(join(home, ".git", "HEAD"), "ref: refs/heads/main\n");
    __setProjectIdentityTestHooks({
        execFileSync: returningRootCommit("abc1234"),
        homeDirectory: () => home,
    });
    return home;
}

describe("home-directory sessions and nested .git markers", () => {
    test("an empty .git directory in a child of a home checkout keeps the child in the home directory", () => {
        const home = homeCheckout();
        const child = join(home, "scratch");
        try {
            mkdirSync(join(child, ".git"), { recursive: true });

            expect(sessionDirectoryResolvesToHome(child)).toBe(true);
            expect(resolveProjectIdentityForSession(child)).toBeUndefined();
            expect(resolveProjectIdentityForSession(child, true)).toBe(homeIdentity(home));
            expect(resolveSessionProjectRootDirectory(child)).toBe(home);
        } finally {
            rmSync(home, { recursive: true, force: true });
        }
    });

    test.each([
        ["a .git file that does not name a gitdir", (marker: string) => writeFileSync(marker, "x")],
        ["an empty .git file", (marker: string) => writeFileSync(marker, "")],
    ])("%s in a child of a home checkout keeps the child in the home directory", (_, writeMarker) => {
        const home = homeCheckout();
        const child = join(home, "scratch");
        try {
            mkdirSync(child);
            writeMarker(join(child, ".git"));

            expect(resolveProjectIdentityForSession(child)).toBeUndefined();
        } finally {
            rmSync(home, { recursive: true, force: true });
        }
    });

    test.each([
        [
            "a .git directory with HEAD",
            (marker: string) => {
                mkdirSync(marker);
                writeFileSync(join(marker, "HEAD"), "ref: refs/heads/main\n");
            },
        ],
        [
            "a .git file that names its gitdir",
            (marker: string) => writeFileSync(marker, "gitdir: ../.git/worktrees/nested\n"),
        ],
    ])("a child of a home checkout with %s keeps its own identity", (_, writeMarker) => {
        const home = homeCheckout();
        const nested = join(home, "nested");
        try {
            mkdirSync(nested);
            writeMarker(join(nested, ".git"));

            expect(sessionDirectoryResolvesToHome(nested)).toBe(false);
            expect(resolveProjectIdentityForSession(nested)).toBe("git:abc1234");
            expect(resolveSessionProjectRootDirectory(nested)).toBe(nested);
        } finally {
            rmSync(home, { recursive: true, force: true });
        }
    });

    test("an empty .git directory below a home directory that is no repository keeps its own identity", () => {
        const home = realpathSync.native(tempDir());
        const project = join(home, "project");
        try {
            mkdirSync(join(project, ".git"), { recursive: true });
            __setProjectIdentityTestHooks({
                execFileSync: returningRootCommit("abc1234"),
                homeDirectory: () => home,
            });

            expect(sessionDirectoryResolvesToHome(project)).toBe(false);
            expect(resolveProjectIdentityForSession(project)).toBe("git:abc1234");
        } finally {
            rmSync(home, { recursive: true, force: true });
        }
    });

    test("one opted-in resolution reads the home directory once and hashes that path", () => {
        const first = realpathSync.native(tempDir());
        const second = realpathSync.native(tempDir());
        const reads: string[] = [];
        try {
            __setProjectIdentityTestHooks({
                homeDirectory: () => {
                    const home = reads.length === 0 ? first : second;
                    reads.push(home);
                    return home;
                },
            });

            expect(resolveProjectIdentityForSession(first, true)).toBe(homeIdentity(first));
            expect(reads).toEqual([first]);
        } finally {
            rmSync(first, { recursive: true, force: true });
            rmSync(second, { recursive: true, force: true });
        }
    });

    test("a home directory inside an enclosing checkout routes to itself, and a sibling to the checkout", () => {
        const outer = realpathSync.native(tempDir());
        const home = join(outer, "home");
        const sibling = join(outer, "sibling");
        try {
            mkdirSync(join(outer, ".git"));
            writeFileSync(join(outer, ".git", "HEAD"), "ref: refs/heads/main\n");
            mkdirSync(home);
            mkdirSync(sibling);
            __setProjectIdentityTestHooks({
                execFileSync: returningRootCommit("fed4321"),
                homeDirectory: () => home,
            });

            expect(resolveSessionProjectRootDirectory(home)).toBe(home);
            expect(resolveProjectIdentityForSession(home)).toBeUndefined();
            expect(resolveProjectIdentityForSession(home, true)).toBe(homeIdentity(home));
            expect(resolveSessionProjectRootDirectory(sibling)).toBe(outer);
            expect(resolveProjectIdentityForSession(sibling)).toBe("git:fed4321");
        } finally {
            rmSync(outer, { recursive: true, force: true });
        }
    });
});
