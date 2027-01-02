import { afterEach, describe, expect, test } from "bun:test";
import { execFile, execFileSync } from "node:child_process";
import {
    chmod,
    mkdir,
    mkdtemp,
    realpath,
    rename,
    rm,
    rmdir,
    symlink,
    utimes,
    writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import {
    type ProviderConfig,
    type ProviderScalar,
    runProvider,
    validateProviderConfig,
} from "./provider";

const execFileAsync = promisify(execFile);
const temporaryDirectories: string[] = [];
// The fixtures read no configuration of the machine or of the user, as the provider reads none.
// They keep the refs as files, which some tests change by hand.
Object.assign(process.env, {
    GIT_CONFIG_GLOBAL: "/dev/null",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_DEFAULT_REF_FORMAT: "files",
});

async function temporaryDirectory(prefix = "fs-observer-"): Promise<string> {
    const directory = await realpath(await mkdtemp(join(tmpdir(), prefix)));
    temporaryDirectories.push(directory);
    return directory;
}

afterEach(async () => {
    await Promise.all(
        temporaryDirectories.splice(0).map((directory) => rm(directory, { recursive: true })),
    );
});

async function poll(
    config: ProviderConfig,
    scalar: ProviderScalar | null = null,
    homeDirectory?: string,
    dataDirectory?: string,
) {
    return runProvider(
        { scalar, config },
        {
            homeDirectory,
            dataDirectory:
                dataDirectory ??
                (homeDirectory ? join(homeDirectory, ".local", "share") : undefined),
            now: () => 1_786_320_000_000,
        },
    );
}

async function git(repo: string, ...args: string[]): Promise<string> {
    const { stdout } = await execFileAsync("git", ["-C", repo, ...args], { encoding: "utf8" });
    return stdout.trim();
}

async function createRepository(): Promise<{ repo: string; firstSha: string }> {
    const repo = await temporaryDirectory("fs-observer-git-");
    await git(repo, "init", "--initial-branch=main");
    await git(repo, "config", "user.name", "FS Observer Test");
    await git(repo, "config", "user.email", "fs-observer@example.invalid");
    await writeFile(join(repo, "state.txt"), "one\n");
    await git(repo, "add", "state.txt");
    await git(repo, "commit", "-m", "first");
    return { repo, firstSha: await git(repo, "rev-parse", "HEAD") };
}

async function commit(repo: string, content: string): Promise<string> {
    await writeFile(join(repo, "state.txt"), content);
    await git(repo, "add", "state.txt");
    await git(repo, "commit", "-m", content.trim());
    return git(repo, "rev-parse", "HEAD");
}

describe("filesystem predicates", () => {
    test("file_contains fires in the requested direction and stays quiet when unchanged", async () => {
        const directory = await temporaryDirectory();
        const path = join(directory, "status.txt");
        await writeFile(path, "ready\n");
        const config = { kind: "file_contains", path, needle: "ready" } as const;

        const first = await poll(config);
        expect(first.events).toHaveLength(1);
        expect(first.events[0]?.observed).toEqual({ contains: true });
        expect((await poll(config, first.scalar)).events).toHaveLength(0);

        await writeFile(path, "waiting\n");
        expect((await poll(config, first.scalar)).events).toHaveLength(0);

        const absent = await poll({ ...config, absent: true });
        expect(absent.events).toHaveLength(1);
        expect(absent.events[0]?.observed).toEqual({ contains: false });
    });

    test("file_contains refuses a FIFO or device node instead of blocking on open", async () => {
        const directory = await temporaryDirectory();
        const fifo = join(directory, "pipe");
        await execFileAsync("mkfifo", [fifo]);
        await expect(
            poll({ kind: "file_contains", path: fifo, needle: "ready" }),
        ).rejects.toMatchObject({ code: "unreadable_path" });
        await expect(
            poll({ kind: "file_contains", path: "/dev/zero", needle: "ready" }),
        ).rejects.toMatchObject({ code: "unreadable_path" });
    }, 3_000);

    test("file_contains scans a file larger than one read chunk, including a needle across the seam", async () => {
        const directory = await temporaryDirectory();
        const path = join(directory, "large.log");
        const chunk = 64 * 1024;
        const filler = "x".repeat(chunk * 3 - 3);
        await writeFile(path, `${filler}needle${"y".repeat(chunk)}`);
        const result = await poll({ kind: "file_contains", path, needle: "needle" });
        expect(result.events).toHaveLength(1);
        expect(result.events[0]?.observed).toEqual({ contains: true });
    });

    test("file_contains validates the target before matching an empty needle", async () => {
        const directory = await temporaryDirectory();
        const file = join(directory, "present.txt");
        await writeFile(file, "anything");
        const matched = await poll({ kind: "file_contains", path: file, needle: "" });
        expect(matched.events[0]?.observed).toEqual({ contains: true });

        await expect(
            poll({ kind: "file_contains", path: directory, needle: "" }),
        ).rejects.toMatchObject({ code: "unreadable_path" });
        await expect(
            poll({ kind: "file_contains", path: "/dev/zero", needle: "" }),
        ).rejects.toMatchObject({ code: "unreadable_path" });
    });

    test("file_contains rejects a needle larger than one scan chunk before allocating for it", () => {
        const limit = 64 * 1024;
        expect(
            validateProviderConfig({
                kind: "file_contains",
                path: "/tmp/x",
                needle: "a".repeat(limit),
            }),
        ).toMatchObject({ success: true });
        expect(
            validateProviderConfig({
                kind: "file_contains",
                path: "/tmp/x",
                needle: "a".repeat(limit + 1),
            }),
        ).toMatchObject({ success: false, reason: expect.stringContaining("needle") });
        // The bound is on UTF-8 bytes, not UTF-16 code units.
        expect(
            validateProviderConfig({
                kind: "file_contains",
                path: "/tmp/x",
                needle: "\u00e9".repeat(limit / 2 + 1),
            }),
        ).toMatchObject({ success: false });
    });

    test("path_exists treats missing as an observation and supports gone", async () => {
        const directory = await temporaryDirectory();
        const path = join(directory, "result.json");
        const existsConfig = { kind: "path_exists", path } as const;

        const missing = await poll(existsConfig);
        expect(missing.events).toHaveLength(0);
        await writeFile(path, "{}\n");
        const appeared = await poll(existsConfig, missing.scalar);
        expect(appeared.events).toHaveLength(1);
        expect((await poll(existsConfig, appeared.scalar)).events).toHaveLength(0);

        await rm(path);
        const gone = await poll({ ...existsConfig, gone: true }, appeared.scalar);
        expect(gone.events).toHaveLength(1);
        expect(gone.events[0]?.observed).toEqual({ exists: false });
    });

    test("mtime_after emits each later mtime once", async () => {
        const directory = await temporaryDirectory();
        const path = join(directory, "build.out");
        await writeFile(path, "one");
        const firstTime = new Date("2026-08-10T00:00:00.000Z");
        await utimes(path, firstTime, firstTime);

        const quiet = await poll({ kind: "mtime_after", path, since_ms: firstTime.getTime() + 1 });
        expect(quiet.events).toHaveLength(0);

        const config = { kind: "mtime_after", path, since_ms: firstTime.getTime() - 1 } as const;
        const first = await poll(config);
        expect(first.events).toHaveLength(1);
        expect((await poll(config, first.scalar)).events).toHaveLength(0);

        const secondTime = new Date(firstTime.getTime() + 10_000);
        await utimes(path, secondTime, secondTime);
        const second = await poll(config, first.scalar);
        expect(second.events).toHaveLength(1);
        expect(second.events[0]?.id).not.toBe(first.events[0]?.id);

        // An mtime that falls below the threshold and later returns to a value already reported re-fires with a new identity.
        const belowThreshold = new Date(firstTime.getTime() - 10_000);
        await utimes(path, belowThreshold, belowThreshold);
        const quietAgain = await poll(config, second.scalar);
        expect(quietAgain.events).toHaveLength(0);
        await utimes(path, secondTime, secondTime);
        const repeated = await poll(config, quietAgain.scalar);
        expect(repeated.events).toHaveLength(1);
        expect(repeated.events[0]?.id).not.toBe(second.events[0]?.id);
    });

    test("boolean occurrences have stable replay ids and distinct transition ids", async () => {
        const directory = await temporaryDirectory();
        const path = join(directory, "flag");
        await writeFile(path, "yes");
        const config = { kind: "path_exists", path } as const;

        const replayA = await poll(config);
        const replayB = await poll(config);
        expect(replayA.events[0]?.id).toBe(replayB.events[0]?.id);

        await rm(path);
        const absent = await poll(config, replayA.scalar);
        await writeFile(path, "again");
        const repeated = await poll(config, absent.scalar);
        expect(repeated.events[0]?.id).not.toBe(replayA.events[0]?.id);
    });

    test("occurrence counters saturate at the largest safe integer the scalar accepts", async () => {
        const directory = await temporaryDirectory();
        const path = join(directory, "flag");
        const config = { kind: "path_exists", path } as const;
        const absent = await poll(config);
        const [key, entry] = Object.entries(absent.scalar.predicates)[0] ?? [];
        if (!key || !entry) throw new Error("scalar has no predicate entry");
        const saturated: ProviderScalar = {
            version: 1,
            predicates: { [key]: { ...entry, occurrence: Number.MAX_SAFE_INTEGER } },
        };

        await writeFile(path, "now present");
        const fired = await poll(config, saturated);
        expect(fired.events).toHaveLength(1);
        expect(fired.scalar.predicates[key]?.occurrence).toBe(Number.MAX_SAFE_INTEGER);
        // The returned scalar must round-trip through parseScalar's safe-integer check.
        expect((await poll(config, fired.scalar)).events).toHaveLength(0);
    });
});

describe("git predicates", () => {
    test("git_commit_after fires for strict descendants and each new commit", async () => {
        const { repo, firstSha } = await createRepository();
        const equal = await poll({
            kind: "git_commit_after",
            repo_path: repo,
            sha: firstSha.slice(0, 10),
        });
        expect(equal.events).toHaveLength(0);

        const secondSha = await commit(repo, "two\n");
        const config = { kind: "git_commit_after", repo_path: repo, sha: firstSha } as const;
        const second = await poll(config, equal.scalar);
        expect(second.events).toHaveLength(1);
        expect(second.events[0]?.observed.sha).toBe(secondSha);
        expect((await poll(config, second.scalar)).events).toHaveLength(0);

        const thirdSha = await commit(repo, "three\n");
        const third = await poll(config, second.scalar);
        expect(third.events[0]?.observed.sha).toBe(thirdSha);
        expect(third.events[0]?.id).not.toBe(second.events[0]?.id);

        // Leaving the descendant and returning to it re-enters the matching state with a new event identity.
        await git(repo, "checkout", "--quiet", "--detach", firstSha);
        const left = await poll(config, third.scalar);
        expect(left.events).toHaveLength(0);
        await git(repo, "checkout", "--quiet", "main");
        const returned = await poll(config, left.scalar);
        expect(returned.events).toHaveLength(1);
        expect(returned.events[0]?.observed.sha).toBe(thirdSha);
        expect(returned.events[0]?.id).not.toBe(third.events[0]?.id);
    });

    // Rejects a poll that stores a tip which is no descendant yet, so that the tip is never told once a fetch shows
    // its history; one that tells a matching tip at every poll; and one that sets the count back where no tip
    // matches, so that a tip which is left and reached again is told under the id of its first event.
    test("git_commit_after fires when fetching history first connects the same tip to its base", async () => {
        const { repo, firstSha } = await createRepository();
        await git(repo, "branch", "base");
        const tip = await commit(repo, "two\n");
        const client = await temporaryDirectory();
        await git(client, "clone", "--no-local", "--depth=1", "--no-single-branch", repo, ".");
        const config = { kind: "git_commit_after", repo_path: client, sha: firstSha } as const;
        const shallow = await poll(config);
        expect(shallow.events).toHaveLength(0);

        await git(client, "fetch", "--unshallow", "origin");
        const complete = await poll(config, shallow.scalar);
        expect(complete.events.map((event) => event.observed.sha)).toEqual([tip]);
        expect((await poll(config, complete.scalar)).events).toHaveLength(0);

        // The told tip loses its history and gets it back with no ref moved: it is not told a second time.
        await git(client, "fetch", "--depth=1", "origin", "main");
        const short = await poll(config, complete.scalar);
        expect(short.events).toHaveLength(0);
        await git(client, "fetch", "--unshallow", "origin");
        expect((await poll(config, short.scalar)).events).toHaveLength(0);

        await git(client, "checkout", "--quiet", "--detach", firstSha);
        const left = await poll(config, complete.scalar);
        expect(left.events).toHaveLength(0);
        await git(client, "checkout", "--quiet", "main");
        const returned = await poll(config, left.scalar);
        expect(returned.events.map((event) => event.observed.sha)).toEqual([tip]);
        expect(returned.events[0]?.id).not.toBe(complete.events[0]?.id);

        // A tip was told, so the count is past 0. A further tip comes with no history, and is told once that shows.
        const next = await commit(repo, "three\n");
        await git(client, "fetch", "--depth=1", "origin", "main");
        await git(client, "reset", "--quiet", "--hard", "FETCH_HEAD");
        const cut = await poll(config, returned.scalar);
        expect(cut.events).toHaveLength(0);
        await git(client, "fetch", "--unshallow", "origin");
        expect((await poll(config, cut.scalar)).events.map((event) => event.observed.sha)).toEqual([
            next,
        ]);

        // An earlier build stored a tip that matched nothing, and told none: the tip is told all the same.
        const key = Object.keys(shallow.scalar.predicates)[0] ?? "";
        const earlier = {
            version: 1,
            predicates: { [key]: { state: next, occurrence: 0 } },
        } as const;
        expect((await poll(config, earlier)).events.map((event) => event.observed.sha)).toEqual([
            next,
        ]);
    });

    test("git_tag_matching tracks new matching tags and semver thresholds", async () => {
        const { repo } = await createRepository();
        await git(repo, "tag", "other-1.0.0");
        const config = {
            kind: "git_tag_matching",
            repo_path: repo,
            pattern: "v*",
            above: "1.0.0",
        } as const;
        const quiet = await poll(config);
        expect(quiet.events).toHaveLength(0);

        await git(repo, "tag", "v1.0.0");
        const thresholdQuiet = await poll(config, quiet.scalar);
        expect(thresholdQuiet.events).toHaveLength(0);
        await git(repo, "tag", "v1.1.0");
        const matching = await poll(config, thresholdQuiet.scalar);
        expect(matching.events).toHaveLength(1);
        expect(matching.events[0]?.observed).toEqual({ tag: "v1.1.0" });
        expect((await poll(config, matching.scalar)).events).toHaveLength(0);

        await git(repo, "tag", "v2.0.0");
        const next = await poll(config, matching.scalar);
        expect(next.events[0]?.id).not.toBe(matching.events[0]?.id);

        // A tag deleted and re-created is observed anew and must not reuse the earlier event's identity.
        await git(repo, "tag", "--delete", "v2.0.0");
        const deleted = await poll(config, next.scalar);
        expect(deleted.events).toHaveLength(0);
        await git(repo, "tag", "v2.0.0");
        const recreated = await poll(config, deleted.scalar);
        expect(recreated.events.map((event) => event.observed)).toEqual([{ tag: "v2.0.0" }]);
        expect(recreated.events[0]?.id).not.toBe(next.events[0]?.id);
    });

    // Rejects a poll that stores the list which Git cut, so that the tag is told a second time once it can be read.
    test("git_tag_matching refuses a listing that Git says skipped a tag", async () => {
        const { repo } = await createRepository();
        await git(repo, "tag", "v1");
        await git(repo, "tag", "v2");
        const config = { kind: "git_tag_matching", repo_path: repo, pattern: "v*" } as const;
        const before = await poll(config);
        const broken = join(repo, ".git", "refs", "tags", "v2");
        await writeFile(broken, "");
        await expect(poll(config, before.scalar)).rejects.toMatchObject({
            code: "git_error",
            message: `Could not inspect ${repo}: git tag --list --no-column --end-of-options v* ended with 0: Git ignores a broken tag`,
        });
        await rm(broken);
        await git(repo, "tag", "v2");
        expect((await poll(config, before.scalar)).events).toHaveLength(0);
    });

    // Rejects a poll that takes Git's list for the whole one where a directory of the loose tags cannot be listed, so
    // that a first poll tells nothing of what stands there and a later one drops its tags and tells them again; one
    // that reads the topmost directory alone, or follows no link to one; and one that takes a repository with no such
    // directory for a fault.
    test.skipIf(process.platform !== "linux" || process.getuid?.() === 0)(
        "git_tag_matching refuses a poll over a directory of tags that cannot be listed",
        async () => {
            const { repo, firstSha } = await createRepository();
            for (const tag of ["kept/in/v1", "v1"]) await git(repo, "tag", tag);
            const tags = join(repo, ".git", "refs", "tags");
            // Git also lists the tags of a directory that a link in the tags' directory leads to, and a link to a
            // tag's file as a tag.
            // The name of the linked directory holds a byte that is no text, which a resolved path does not keep.
            const plain = join(await temporaryDirectory(), "tags");
            const linked = Buffer.concat([Buffer.from(plain), Buffer.from([0xff])]);
            await mkdir(linked);
            await writeFile(Buffer.concat([linked, Buffer.from("/v2")]), `${firstSha}\n`);
            await symlink(linked, join(tags, "link"));
            await symlink(join(tags, "v1"), join(tags, "v3"));
            const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
            const before = await poll(config);
            const told = ["kept/in/v1", "link/v2", "v1", "v3"];
            expect(before.events.map((event) => event.observed.tag)).toEqual(told);
            // Mode 100 can be entered and not listed. `kept` holds a directory alone, which Git passes over in
            // silence where it cannot enter `kept`.
            for (const [directory, mode] of [
                [tags, 0o000],
                [tags, 0o100],
                [join(tags, "kept"), 0o400],
                [linked, 0o000],
            ] as const) {
                await chmod(directory, mode);
                try {
                    for (const scalar of [null, before.scalar]) {
                        await expect(poll(config, scalar)).rejects.toMatchObject({
                            code: "git_error",
                        });
                    }
                } finally {
                    await chmod(directory, 0o700);
                }
            }
            expect((await poll(config, before.scalar)).events).toHaveLength(0);
            // Packed tags need no directory of loose ones.
            await git(repo, "pack-refs", "--all");
            await rm(tags, { recursive: true });
            expect((await poll(config)).events.map((event) => event.observed.tag)).toEqual(told);
        },
    );

    // Rejects a walk that reads a directory which the fence closes, where a link among the tags leads into it.
    test("git_tag_matching refuses a link among the tags that leads into a fenced root", async () => {
        const { repo } = await createRepository();
        const home = await temporaryDirectory("fs-observer-home-");
        const fenced = join(home, ".local", "share", "eidnara", "run", "tags");
        await mkdir(fenced, { recursive: true });
        await symlink(fenced, join(repo, ".git", "refs", "tags", "link"));
        const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
        await expect(poll(config, null, home)).rejects.toMatchObject({ code: "fenced_path" });
    });

    // Rejects a walk that reads a directory once for each road to it, which a ring of links makes endless, and one
    // that asks to list a directory whose name Git passes over.
    test("git_tag_matching reads a linked directory once and passes over what Git passes over", async () => {
        const { repo } = await createRepository();
        await git(repo, "tag", "v1");
        const tags = join(repo, ".git", "refs", "tags");
        await symlink(".", join(tags, "ring"));
        const passedOver = [".archive", "closed.lock"].map((name) => join(tags, name));
        for (const directory of passedOver) await mkdir(directory, { mode: 0o000 });
        try {
            const told = await poll({ kind: "git_tag_matching", repo_path: repo, pattern: "v*" });
            expect(told.events.map((event) => event.observed.tag)).toEqual(["v1"]);
        } finally {
            for (const directory of passedOver) await chmod(directory, 0o700);
        }
    });

    test("git_tag_matching rejects an option-like pattern instead of passing it to git", async () => {
        const { repo } = await createRepository();
        await git(repo, "tag", "other-1.0.0");
        for (const pattern of ["--format=INJECTED-%(refname)", "--", "-n"]) {
            await expect(
                poll({ kind: "git_tag_matching", repo_path: repo, pattern }),
            ).rejects.toMatchObject({ code: "invalid_config" });
        }
    });

    test("git_tag_matching orders prerelease identifiers by ASCII, not locale collation", async () => {
        // SemVer 11.4.2: alphanumeric identifiers compare in ASCII order, so
        // uppercase sorts before lowercase and 1.0.0-RC1 < 1.0.0-beta.
        const { repo } = await createRepository();
        await git(repo, "tag", "v1.0.0-RC1");
        await git(repo, "tag", "v1.0.0-beta");

        const aboveBeta = await poll({
            kind: "git_tag_matching",
            repo_path: repo,
            pattern: "v*",
            above: "1.0.0-beta",
        });
        expect(aboveBeta.events).toHaveLength(0);

        const aboveRc = await poll({
            kind: "git_tag_matching",
            repo_path: repo,
            pattern: "v*",
            above: "1.0.0-RC1",
        });
        expect(aboveRc.events.map((event) => event.observed)).toEqual([{ tag: "v1.0.0-beta" }]);
    });

    test("git_tag_matching compares numeric identifiers exactly beyond the double-precision range", async () => {
        const { repo } = await createRepository();
        // 2^53 and 2^53 + 1 are the same IEEE-754 double.
        await git(repo, "tag", "v9007199254740993.0.0");
        await git(repo, "tag", "v1.0.0-9007199254740993");
        const config = { kind: "git_tag_matching", repo_path: repo, pattern: "v*" } as const;

        const aboveCore = await poll({ ...config, above: "9007199254740992.0.0" });
        expect(aboveCore.events.map((event) => event.observed)).toEqual([
            { tag: "v9007199254740993.0.0" },
        ]);
        const abovePrerelease = await poll({ ...config, above: "1.0.0-9007199254740992" });
        expect(abovePrerelease.events.map((event) => event.observed)).toEqual([
            { tag: "v1.0.0-9007199254740993" },
            { tag: "v9007199254740993.0.0" },
        ]);
    });

    test("git_tag_matching rejects identifiers outside the SemVer grammar", async () => {
        for (const above of [
            "1.0.0-01",
            "1.0.0-alpha..1",
            "1.0.0-",
            "1.0.0-.a",
            "1.0.0+",
            "1.0.0+a..b",
        ]) {
            expect(
                validateProviderConfig({
                    kind: "git_tag_matching",
                    repo_path: "/tmp/repo",
                    pattern: "v*",
                    above,
                }),
            ).toMatchObject({ success: false, reason: expect.stringContaining(above) });
        }
        for (const above of [
            "1.0.0-0",
            "1.0.0-0a",
            "1.0.0-x.7.z.92",
            "1.0.0-alpha+001",
            "v1.0.0+build.1",
        ]) {
            expect(
                validateProviderConfig({
                    kind: "git_tag_matching",
                    repo_path: "/tmp/repo",
                    pattern: "v*",
                    above,
                }),
            ).toMatchObject({ success: true });
        }

        // An invalid tag is not a version and is never "newer" than the threshold.
        const { repo } = await createRepository();
        await git(repo, "tag", "v2.0.0-01");
        await git(repo, "tag", "v2.0.0-");
        await git(repo, "tag", "v2.0.0-1");
        const result = await poll({
            kind: "git_tag_matching",
            repo_path: repo,
            pattern: "v*",
            above: "1.0.0",
        });
        expect(result.events.map((event) => event.observed)).toEqual([{ tag: "v2.0.0-1" }]);
    });

    test("git_tag_matching lists one tag per line regardless of the repository's column setting", async () => {
        const { repo } = await createRepository();
        await git(repo, "config", "column.tag", "always");
        await git(repo, "tag", "v1.0.0");
        await git(repo, "tag", "v1.1.0");
        await git(repo, "tag", "v1.2.0");
        const result = await poll({ kind: "git_tag_matching", repo_path: repo, pattern: "v*" });
        expect(result.events.map((event) => event.observed)).toEqual([
            { tag: "v1.0.0" },
            { tag: "v1.1.0" },
            { tag: "v1.2.0" },
        ]);
    });

    test("git_tag_matching reads a tag listing larger than the runtime's default buffer", async () => {
        const { repo, firstSha } = await createRepository();
        const count = 18_000;
        const suffix = "x".repeat(40);
        const updates = Array.from(
            { length: count },
            (_, index) =>
                `create refs/tags/v1.0.${index}-${suffix}-${String(index).padStart(8, "0")} ${firstSha}\n`,
        ).join("");
        execFileSync("git", ["-C", repo, "update-ref", "--stdin"], { input: updates });
        const listing = execFileSync("git", ["-C", repo, "tag", "--list", "--no-column", "v*"], {
            encoding: "utf8",
            maxBuffer: 64 * 1024 * 1024,
        });
        expect(Buffer.byteLength(listing, "utf8")).toBeGreaterThan(1024 * 1024);

        const result = await poll({ kind: "git_tag_matching", repo_path: repo, pattern: "v*" });
        expect(result.events).toHaveLength(count);
    }, 20_000);
});

describe("compound scalar behavior", () => {
    test("OR evaluates up to four independent predicates and round-trips its scalar", async () => {
        const directory = await temporaryDirectory();
        const present = join(directory, "present");
        const missing = join(directory, "missing");
        await writeFile(present, "needle");
        const config = {
            any: [
                { kind: "path_exists", path: present },
                { kind: "path_exists", path: missing },
                { kind: "file_contains", path: present, needle: "needle" },
                { kind: "file_contains", path: present, needle: "absent" },
            ],
        } as const;

        const first = await poll(config);
        expect(first.events).toHaveLength(2);
        expect(Object.keys(first.scalar.predicates)).toHaveLength(4);
        expect((await poll(config, first.scalar)).events).toHaveLength(0);
    });

    test("accepts the authoring audit marker but still rejects unknown fields", () => {
        expect(
            validateProviderConfig({
                kind: "path_exists",
                path: "/tmp/future",
                resolved_path_exists: false,
            }),
        ).toEqual({
            success: true,
            config: {
                kind: "path_exists",
                path: "/tmp/future",
                resolved_path_exists: false,
            },
        });
        expect(
            validateProviderConfig({ kind: "path_exists", path: "/tmp/future", guessed: true }),
        ).toMatchObject({ success: false, reason: expect.stringContaining("unknown field") });
    });

    test("the authoring audit marker does not change predicate identity", async () => {
        const directory = await temporaryDirectory();
        const path = join(directory, "result.json");
        await writeFile(path, "{}");
        const first = await poll({ kind: "path_exists", path, resolved_path_exists: false });
        expect(first.events).toHaveLength(1);

        // Authoring regenerates the predicate after the path appears; the
        // stored scalar must still suppress the already-reported observation.
        const regenerated = await poll(
            { kind: "path_exists", path, resolved_path_exists: true },
            first.scalar,
        );
        expect(regenerated.events).toHaveLength(0);
        expect(Object.keys(regenerated.scalar.predicates)).toEqual(
            Object.keys(first.scalar.predicates),
        );
        const unmarked = await poll({ kind: "path_exists", path }, first.scalar);
        expect(unmarked.events).toHaveLength(0);
        expect(unmarked.events).toEqual(regenerated.events);
    });

    test("rejects compounds larger than four", async () => {
        const config = {
            any: Array.from({ length: 5 }, (_, index) => ({
                kind: "path_exists",
                path: `/tmp/${index}`,
            })),
        };
        await expect(runProvider({ scalar: null, config })).rejects.toMatchObject({
            code: "invalid_config",
        });
    });
});

describe("path fence", () => {
    test("refuses every sensitive Eidnara data root", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        for (const root of ["run", "context"]) {
            const path = join(home, ".local", "share", "eidnara", root, "secret.txt");
            await mkdir(join(path, ".."), { recursive: true });
            await writeFile(path, "secret");
            await expect(poll({ kind: "path_exists", path }, null, home)).rejects.toMatchObject({
                code: "fenced_path",
            });
        }
    });

    test("refuses the connection file under the runtime root", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        const path = join(home, ".local", "share", "eidnara", "run", "connection.json");
        await mkdir(join(path, ".."), { recursive: true });
        await writeFile(path, JSON.stringify({ key: "secret" }));

        await expect(
            poll({ kind: "file_contains", path, needle: "secret" }, null, home),
        ).rejects.toMatchObject({ code: "fenced_path" });
    });

    test("refuses a symlink swap after canonicalization", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        const path = join(home, "watched.txt");
        const original = join(home, "watched-original.txt");
        const sensitive = join(home, ".local", "share", "eidnara", "run", "connection.json");
        await writeFile(path, "safe");
        await mkdir(join(sensitive, ".."), { recursive: true });
        await writeFile(sensitive, JSON.stringify({ key: "secret" }));
        await expect(
            runProvider(
                {
                    scalar: null,
                    config: { kind: "file_contains", path, needle: "secret" },
                },
                {
                    homeDirectory: home,
                    dataDirectory: join(home, ".local", "share"),
                    beforePathUseForTests: async () => {
                        await rename(path, original);
                        await symlink(sensitive, path);
                    },
                },
            ),
        ).rejects.toMatchObject({ code: "fenced_path" });
    });

    test.skipIf(process.platform !== "linux")(
        "refuses an ancestor directory swapped for a symlink after the fence check",
        async () => {
            // O_NOFOLLOW applies only to the final component, so this swap opens
            // the fenced file; the descriptor's /proc/self/fd target exposes it.
            const home = await temporaryDirectory("fs-observer-home-");
            const watchedDirectory = join(home, "project");
            const path = join(watchedDirectory, "status.txt");
            const fencedDirectory = join(home, ".local", "share", "eidnara", "run");
            await mkdir(watchedDirectory);
            await writeFile(path, "safe");
            await mkdir(fencedDirectory, { recursive: true });
            await writeFile(join(fencedDirectory, "status.txt"), "secret");
            await expect(
                runProvider(
                    {
                        scalar: null,
                        config: { kind: "file_contains", path, needle: "secret" },
                    },
                    {
                        homeDirectory: home,
                        dataDirectory: join(home, ".local", "share"),
                        beforePathUseForTests: async () => {
                            await rename(watchedDirectory, `${watchedDirectory}-moved`);
                            await symlink(fencedDirectory, watchedDirectory);
                        },
                    },
                ),
            ).rejects.toMatchObject({ code: "fenced_path" });
        },
    );
});

describe("CLI exit discipline", () => {
    async function invoke(input: unknown, home: string, path = process.env.PATH) {
        const cli = fileURLToPath(new URL("./cli.ts", import.meta.url));
        const child = Bun.spawn({
            cmd: ["bun", cli],
            cwd: import.meta.dir,
            env: {
                ...process.env,
                HOME: home,
                PATH: path,
                XDG_DATA_HOME: join(home, ".local", "share"),
            },
            stdin: "pipe",
            stdout: "pipe",
            stderr: "pipe",
        });
        child.stdin.write(JSON.stringify(input));
        child.stdin.end();
        const [exitCode, stdout, stderr] = await Promise.all([
            child.exited,
            new Response(child.stdout).text(),
            new Response(child.stderr).text(),
        ]);
        return { exitCode, stdout, stderr };
    }

    test("returns zero and empty events for a readable unmatched file", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        const path = join(home, "readable.txt");
        await writeFile(path, "waiting");
        const result = await invoke(
            { scalar: null, config: { kind: "file_contains", path, needle: "ready" } },
            home,
        );
        expect(result.exitCode).toBe(0);
        expect(JSON.parse(result.stdout).events).toEqual([]);
        expect(result.stderr).toBe("");
    });

    test("returns nonzero JSON error when a path cannot be read", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        const directory = join(home, "not-a-file");
        await mkdir(directory);
        const result = await invoke(
            {
                scalar: null,
                config: { kind: "file_contains", path: directory, needle: "ready" },
            },
            home,
        );
        expect(result.exitCode).not.toBe(0);
        expect(result.stdout).toBe("");
        expect(JSON.parse(result.stderr)).toMatchObject({ code: "unreadable_path" });
        expect(result.stderr.trim().split("\n")).toHaveLength(1);
    });

    // Rejects a poll whose message repeats what Git says of a file that it cannot read: a line of it, here of one behind
    // the fence to which a link in the repository leads. Each file is read by the command beside it, or ahead of it.
    test("a git_error repeats no line of a file that the repository links to", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        const run = join(home, ".local", "share", "eidnara", "run");
        await mkdir(run, { recursive: true });
        const line = "a-line-from-behind-the-fence";
        await writeFile(join(run, "stand-in"), `${line}\n`);
        for (const [file, kind, command] of [
            ["packed-refs", "git_tag_matching", "git tag --list"],
            ["shallow", "git_commit_after", "git rev-parse --verify HEAD"],
            ["info/grafts", "git_commit_after", "git merge-base --is-ancestor"],
            ["objects/info/alternates", "git_commit_after", "git merge-base --is-ancestor"],
        ] as const) {
            const { repo, firstSha } = await createRepository();
            // The commits themselves are known, and the one between them is lost.
            const lost = await commit(repo, "two\n");
            await commit(repo, "three\n");
            await rm(join(repo, ".git", "objects", lost.slice(0, 2), lost.slice(2)));
            await symlink(join(run, "stand-in"), join(repo, ".git", file));
            const config =
                kind === "git_tag_matching"
                    ? { kind, repo_path: repo, pattern: "*" }
                    : { kind, repo_path: repo, sha: firstSha };
            const result = await invoke({ scalar: null, config }, home);
            expect(result.exitCode).not.toBe(0);
            const { code, message } = JSON.parse(result.stderr);
            expect(code).toBe("git_error");
            expect(message).toContain(command);
            expect(result.stdout + result.stderr).not.toContain(line);
        }
    });

    // Rejects a message that leaves a person with no cause where one can be told without Git's words.
    test("a git_error tells in its own words what can be told", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        const { repo } = await createRepository();
        const sha = "1".repeat(40);
        const message = async (repo_path: string, path?: string) => {
            const config = { kind: "git_commit_after", repo_path, sha };
            const { stderr } = await invoke({ scalar: null, config }, home, path);
            return JSON.parse(stderr).message;
        };
        const asked = (revision: string) =>
            `git rev-parse --verify ${revision}^{commit} ended with`;
        const plain = await temporaryDirectory();
        expect(await message(plain)).toBe(
            `Could not inspect ${plain}: ${asked("HEAD")} 128: the directory is no Git repository`,
        );
        expect(await message(repo)).toBe(
            `Could not inspect ${repo}: ${asked(sha)} 128: the repository has no such commit`,
        );
        // Stand-ins for a Git that meets another owner, and for one that fails with words of no known start.
        for (const [words, cause] of [
            [
                "fatal: detected dubious ownership in repository at",
                ": another user owns it, and no safe.directory is read here",
            ],
            [
                "fatal: something else",
                "; Git's own words are not repeated, since they can quote a file",
            ],
        ]) {
            const bin = await temporaryDirectory();
            const script = `#!/bin/sh\necho '${words}' >&2\nexit 128\n`;
            await writeFile(join(bin, "git"), script, { mode: 0o755 });
            expect(await message(repo, `${bin}:${process.env.PATH}`)).toBe(
                `Could not inspect ${repo}: ${asked("HEAD")} 128${cause}`,
            );
        }
        // The runtime stands beside its own program alone here, and no Git.
        const bare = await temporaryDirectory();
        await symlink(process.execPath, join(bare, "bun"));
        expect(await message(repo, bare)).toBe(
            `Could not inspect ${repo}: ${asked("HEAD")} ENOENT: there is no git on the PATH`,
        );
    });

    // Rejects a walk that looks for a link's end in this process alone. Git starts in the repository and comes to the
    // fenced directory; this process starts elsewhere and finds nothing there.
    test.skipIf(process.platform !== "linux")(
        "git_tag_matching refuses a link that leads Git elsewhere than this process",
        async () => {
            const home = await temporaryDirectory("fs-observer-home-");
            const run = join(home, ".local", "share", "eidnara", "run");
            await mkdir(run, { recursive: true });
            const { repo, firstSha } = await createRepository();
            await writeFile(join(run, "told"), `${firstSha}\n`);
            const byProcess = `/proc/self/cwd/${relative(repo, run)}`;
            const between = join(await temporaryDirectory(), "between");
            await symlink(byProcess, between);
            const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" };
            const listed = join(repo, ".git", "refs", "tags", "link");
            const near = relative(dirname(listed), between);
            // A name on the way that is no text, and a way that ends at a file where a directory is needed.
            const bytes = Buffer.concat([Buffer.from(`${dirname(between)}/`), Buffer.from([0xff])]);
            const noText = join(dirname(between), "no-text");
            await symlink(byProcess, bytes);
            await symlink(bytes, noText);
            const noWay = ["/proc/self/status/below", "/dev/fd/0"];
            const isRefused = async () => {
                const result = await invoke({ scalar: null, config }, home);
                expect(result.stdout).toBe("");
                expect(JSON.parse(result.stderr).code).toBe("fenced_path");
            };
            for (const target of [byProcess, between, near, noText, ...noWay]) {
                await symlink(target, listed);
                if (!noWay.includes(target)) {
                    expect(await git(repo, "tag", "--list")).toBe("link/told");
                }
                await isRefused();
                await rm(listed);
            }
            await rmdir(dirname(listed));
            await symlink(byProcess, dirname(listed));
            expect(await git(repo, "tag", "--list")).toBe("told");
            await isRefused();
        },
    );

    test("returns nonzero for invalid config and fence refusal", async () => {
        const home = await temporaryDirectory("fs-observer-home-");
        const invalidResult = await invoke(
            {
                scalar: null,
                config: { kind: "path_exists", path: home, token: "must-not-be-accepted" },
            },
            home,
        );
        expect(JSON.parse(invalidResult.stderr)).toMatchObject({ code: "invalid_config" });

        const fenced = join(home, ".local", "share", "eidnara", "run", "secret");
        await mkdir(join(fenced, ".."), { recursive: true });
        await writeFile(fenced, "secret");
        const fencedResult = await invoke(
            { scalar: null, config: { kind: "path_exists", path: fenced } },
            home,
        );
        expect(JSON.parse(fencedResult.stderr)).toMatchObject({ code: "fenced_path" });
    });
});
