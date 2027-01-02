import { afterEach, describe, expect, spyOn, test } from "bun:test";
import { execFile, execFileSync } from "node:child_process";
import {
    chmodSync,
    Dir,
    type Dirent,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    rmdirSync,
    rmSync,
    symlinkSync,
} from "node:fs";
import {
    chmod,
    cp,
    mkdir,
    mkdtemp,
    readFile,
    realpath,
    rename,
    rm,
    rmdir,
    symlink,
    utimes,
    writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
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
// The fixtures' Git reads no setting of the machine or of the user, as the provider's own reads none. It keeps the tags
// as files, which the tests below change by hand.
const GIT_ENV = {
    PATH: process.env.PATH,
    GIT_CONFIG_GLOBAL: "/dev/null",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_DEFAULT_REF_FORMAT: "files",
};

/** False for root, for a process with the right to list each directory, and on a file system that takes no modes. */
function aModeClosesADirectory(): boolean {
    const directory = mkdtempSync(join(tmpdir(), "fs-observer-mode-"));
    try {
        chmodSync(directory, 0o000);
        readdirSync(directory);
        return false;
    } catch (error) {
        return (error as NodeJS.ErrnoException).code === "EACCES";
    } finally {
        rmdirSync(directory);
    }
}
const canCloseDirectories = process.platform === "linux" && aModeClosesADirectory();

/** Runs `attempt` in a directory of its own. False where it fails as `isUnknown` says; any other failure is a fault. */
function canDo(attempt: (directory: string) => void, isUnknown: RegExp): boolean {
    const directory = mkdtempSync(join(tmpdir(), "fs-observer-can-"));
    try {
        attempt(directory);
        return true;
    } catch (error) {
        if (!isUnknown.test(String(error))) throw error;
        return false;
    } finally {
        rmSync(directory, { recursive: true });
    }
}
const canNameBytes =
    process.platform === "linux" &&
    canDo(
        (directory) =>
            mkdirSync(Buffer.concat([Buffer.from(`${directory}/`), Buffer.from([0xff])])),
        /EILSEQ|EINVAL/,
    );
// Git knows the format from 2.45 on.
const canReftable = canDo(
    (directory) =>
        execFileSync("git", ["init", "--ref-format=reftable", directory], {
            env: GIT_ENV,
            stdio: "pipe",
        }),
    /unknown (option|ref storage format)/,
);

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
    const { stdout } = await execFileAsync("git", ["-C", repo, ...args], {
        encoding: "utf8",
        env: GIT_ENV,
    });
    return stdout.trim();
}

async function createRepository(
    ...init: string[]
): Promise<{ repo: string; firstSha: string; tags: string }> {
    // A character of two bytes stands in each repository's path.
    const repo = await temporaryDirectory("fs-observer-gît-");
    await git(repo, "init", "--initial-branch=main", ...init);
    await git(repo, "config", "user.name", "FS Observer Test");
    await git(repo, "config", "user.email", "fs-observer@example.invalid");
    await writeFile(join(repo, "state.txt"), "one\n");
    await git(repo, "add", "state.txt");
    await git(repo, "commit", "-m", "first");
    const firstSha = await git(repo, "rev-parse", "HEAD");
    return { repo, firstSha, tags: join(repo, ".git", "refs", "tags") };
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

    // Rejects a poll that keeps a told tip while the configured commit, given by a name, stands at the tip, past it or
    // beside its line: the condition has ended there, and its return is an event, in a shallow clone too where Git shows
    // it, and where only a branch is shallow that the tip has nothing to do with. Rejects one as well that drops the tip
    // where the clone does not show whether that commit is an ancestor.
    test("git_commit_after fires again when the configured branch passes the tip and comes back", async () => {
        const { repo, firstSha } = await createRepository();
        await git(repo, "branch", "first");
        const baseSha = await commit(repo, "base\n");
        const tip = await commit(repo, "tip\n");
        const past = await commit(repo, "past\n");
        const clone = await temporaryDirectory();
        await git(clone, "clone", "--no-local", "--depth=3", "--no-single-branch", repo, ".");
        // This one holds the whole history and is shallow by name, since it is cut at the first commit of all.
        const whole = await temporaryDirectory();
        await git(whole, "clone", "--no-local", "--depth=4", repo, ".");
        expect(await readFile(join(whole, ".git", "shallow"), "utf8")).toBe(`${firstSha}\n`);
        // To this one the base has no parent by the user's own word, and nothing is hidden.
        const grafted = await temporaryDirectory();
        await git(grafted, "clone", "--no-local", repo, ".");
        await writeFile(join(grafted, ".git", "info", "grafts"), `${baseSha}\n`);
        // Git means to read no grafts from 3.0 on.
        const history = await git(grafted, "rev-list", "--count", baseSha);
        expect(["1", "2"]).toContain(history);
        const other = await createRepository();
        await commit(other.repo, "other\n");
        await git(repo, "fetch", "--depth=1", other.repo, "main:other");
        const grafts = history === "1" ? [grafted] : [];
        for (const repo_path of [repo, clone, whole, ...grafts]) {
            const config = { kind: "git_commit_after", repo_path, ref: tip, sha: "base" } as const;
            // A file can have a commit's name.
            await writeFile(join(repo_path, tip), "");
            const author = ["-c", "user.name=Test", "-c", "user.email=test@example.invalid"];
            const add = (...parent: string[]) =>
                git(repo_path, ...author, "commit-tree", "-m", "new", `${tip}^{tree}`, ...parent);
            const [beside, apart] = [await add("-p", baseSha), await add()];
            // `first` is an ancestor of the tip and `apart` is none. The clone can show neither.
            const nothingEnds = repo_path === grafted ? [] : [firstSha];
            if (repo_path === clone) nothingEnds.push(apart);
            await git(repo_path, "branch", "base", baseSha);
            let last = await poll(config);
            const ids = last.events.map((event) => event.id);
            for (const moved of [firstSha, tip, past, beside, apart]) {
                await git(repo_path, "branch", "--force", "base", moved);
                last = await poll(config, last.scalar);
                expect(last.events).toHaveLength(0);
                await git(repo_path, "branch", "--force", "base", baseSha);
                last = await poll(config, last.scalar);
                const told = last.events.map((event) => event.observed.sha);
                expect(told).toEqual(nothingEnds.includes(moved) ? [] : [tip]);
                ids.push(...last.events.map((event) => event.id));
            }
            expect(new Set(ids).size).toBe(6 - nothingEnds.length);
        }
    }, 30_000);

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
        const { repo, tags } = await createRepository();
        await git(repo, "tag", "v1");
        await git(repo, "tag", "v2");
        const config = { kind: "git_tag_matching", repo_path: repo, pattern: "v*" } as const;
        const before = await poll(config);
        const broken = join(tags, "v2");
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
    test.skipIf(!canCloseDirectories)(
        "git_tag_matching refuses a poll over a directory of tags that cannot be listed",
        async () => {
            const { repo, firstSha, tags } = await createRepository();
            for (const tag of ["kept/in/v1", "v1"]) await git(repo, "tag", tag);
            // Git also lists the tags of a directory that a link in the tags' directory leads to, and a link to a
            // tag's file as a tag.
            const [linked, far] = [await temporaryDirectory(), await temporaryDirectory()];
            await writeFile(join(linked, "v2"), `${firstSha}\n`);
            await writeFile(join(far, "v4"), `${firstSha}\n`);
            await symlink(far, join(linked, "far"));
            await symlink(linked, join(tags, "link"));
            await symlink(join(tags, "v1"), join(tags, "v3"));
            const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
            const before = await poll(config);
            const told = ["kept/in/v1", "link/far/v4", "link/v2", "v1", "v3"];
            expect(before.events.map((event) => event.observed.tag)).toEqual(told);
            // Mode 100 can be entered and not listed. `kept` holds a directory alone, which Git passes over in
            // silence where it cannot enter `kept`.
            for (const [directory, mode] of [
                [tags, 0o000],
                [tags, 0o100],
                [join(tags, "kept"), 0o400],
                [linked, 0o000],
                [far, 0o000],
                [join(tags, ".."), 0o100],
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

    // Rejects a walk that takes a directory's name for text: names that differ in a byte which is no text are one name to
    // it, which is the name of another directory, here of a fenced one, or of none. Rejects a fence as well that is open
    // where the data directory itself has such a name behind a link of text.
    test.skipIf(!canNameBytes)(
        "git_tag_matching reads each directory whose name is no text",
        async () => {
            const { repo, firstSha, tags } = await createRepository();
            await git(repo, "tag", "kept/v1");
            const below = (parent: string, byte: number, rest = "") =>
                Buffer.concat([Buffer.from(`${parent}/`), Buffer.from([byte]), Buffer.from(rest)]);
            const managed = "/eidnara/run";
            const place = await temporaryDirectory();
            const data = join(place, "data");
            const fenced = join(data, managed);
            await mkdir(below(place, 0xfd, managed), { recursive: true });
            await symlink(below(place, 0xfd), data);
            await symlink(fenced, join(place, "\ufffd"));
            const linked = [0xfe, 0xff].map((byte) => below(place, byte));
            for (const [index, directory] of linked.entries()) {
                await mkdir(directory);
                await writeFile(Buffer.concat([directory, Buffer.from("/v1")]), `${firstSha}\n`);
                await symlink(directory, join(tags, `link-${index}`));
            }
            const own = below(tags, 0xff);
            await mkdir(own);
            const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
            const told = ["kept/v1", "link-0/v1", "link-1/v1"];
            const tagsTold = async (repo_path: string) =>
                (await poll({ ...config, repo_path }, null, undefined, data)).events.map(
                    (event) => event.observed.tag,
                );
            // A link into the fenced root shows that the walk reads the directory in which it stands.
            const isRead = async (repo_path: string, directory: Buffer) => {
                const link = Buffer.concat([directory, Buffer.from("/fenced")]);
                await symlink(fenced, link);
                await expect(tagsTold(repo_path)).rejects.toMatchObject({ code: "fenced_path" });
                await rm(link);
            };
            expect(await tagsTold(repo)).toEqual(told);
            for (const directory of [Buffer.from(tags), ...linked, own])
                await isRead(repo, directory);

            // A worktree with a name of text, whose repository moves to a place with none.
            const worktree = join(await temporaryDirectory(), "worktree");
            await git(repo, "worktree", "add", "--detach", worktree);
            const moved = below(place, 0xfc);
            await rename(join(repo, ".git"), moved);
            const pointer = [Buffer.from("gitdir: "), moved, Buffer.from("/worktrees/worktree\n")];
            await writeFile(join(worktree, ".git"), Buffer.concat(pointer));
            expect(await tagsTold(worktree)).toEqual(told);
            const kept = Buffer.concat([moved, Buffer.from("/refs/tags/kept")]);
            await isRead(worktree, kept);
        },
    );

    // Rejects a walk that reads a directory which the fence closes, where a link among the tags leads to it or above it,
    // or a namespace has a fenced name; and one that follows a name which Git passes over.
    test("git_tag_matching refuses a directory of tags that the fence closes", async () => {
        const { repo, tags } = await createRepository();
        await git(repo, "tag", "v1");
        const home = await temporaryDirectory("fs-observer-hôme-");
        const data = join(home, ".local", "share");
        const fenced = join(data, "eidnara", "run", "tags");
        const lease = join(home, "tags.lease");
        for (const directory of [fenced, lease]) await mkdir(directory, { recursive: true });
        for (const name of [".archive", "closed.lock"]) {
            await mkdir(join(tags, name));
            await symlink(fenced, join(tags, name, "link"));
        }
        for (const name of [".link", "link.lock"]) await symlink(fenced, join(tags, name));
        const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
        const told = await poll(config, null, home);
        expect(told.events.map((event) => event.observed.tag)).toEqual(["v1"]);
        const isRefused = () =>
            expect(poll(config, null, home)).rejects.toMatchObject({ code: "fenced_path" });
        for (const target of [fenced, data, lease]) {
            await symlink(target, join(tags, "link"));
            await isRefused();
            await rm(join(tags, "link"));
        }
        await git(repo, "tag", "car.lease/v1");
        await isRefused();
    });

    // Rejects a poll that answers from a repository in a fenced root, which a checkout elsewhere points to, where no
    // directory of loose tags meets the fence: the tags are packed and none is there, or the format has none.
    for (const format of ["files", "reftable"]) {
        test.skipIf(format === "reftable" && !canReftable)(
            `git_tag_matching refuses a checkout whose repository stands in a fenced root, its refs as ${format}`,
            async () => {
                const home = await temporaryDirectory("fs-observer-home-");
                const fenced = join(home, ".local", "share", "eidnara", "run");
                await mkdir(fenced, { recursive: true });
                const place = join(fenced, format);
                const init = [`--separate-git-dir=${place}`];
                if (format !== "files") init.push(`--ref-format=${format}`);
                const { repo } = await createRepository(...init);
                await git(repo, "tag", "v1");
                await git(repo, "pack-refs", "--all");
                await rm(join(place, "refs", "tags"), { recursive: true, force: true });
                const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
                expect((await poll(config)).events).toHaveLength(1);
                await expect(poll(config, null, home)).rejects.toMatchObject({
                    code: "fenced_path",
                });
            },
        );
    }

    // Rejects a walk that ends the poll at a link which Git passes over: one that leads to itself, one that leads below a
    // tag's file, and one whose target goes through a missing directory and back out of it, here to a fenced place.
    // Rejects a walk too that a ring of links makes endless.
    test("git_tag_matching passes over a link that leads nowhere and comes to the end of a ring", async () => {
        const { repo, tags } = await createRepository();
        await git(repo, "tag", "v1");
        const home = await temporaryDirectory("fs-observer-home-");
        await mkdir(join(home, ".local", "share", "eidnara", "run"), { recursive: true });
        // No tag stands in the ring: behind so many links Git now and then takes a tag's file for a broken one.
        await mkdir(join(tags, "ring"));
        for (const [name, target] of [
            ["itself", "itself"],
            ["below", "v1/below"],
            ["missing", `${home}/missing/../.local/share/eidnara/run`],
            ["ring/round", "."],
        ] as const) {
            await symlink(target, join(tags, name));
        }
        const config = { kind: "git_tag_matching", repo_path: repo, pattern: "v*" } as const;
        const told = await poll(config, null, home);
        expect(told.events.map((event) => event.observed.tag)).toEqual(["v1"]);
    });

    // Rejects a walk that counts one link for a name whose link leads to a further one: it comes to a fenced directory that
    // Git does not reach; and one that stops short of the system's forty.
    test.skipIf(process.platform !== "linux")(
        "git_tag_matching counts each link on the way as the system does",
        async () => {
            const { repo, tags } = await createRepository();
            await git(repo, "tag", "v1");
            const home = await temporaryDirectory("fs-observer-home-");
            const fenced = join(home, ".local", "share", "eidnara", "run");
            await mkdir(fenced, { recursive: true });
            const place = await temporaryDirectory();
            const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
            // One link leads to the first directory, and two from each to the next: thirty-nine at the last.
            await symlink(join(place, "0"), join(tags, "chain"));
            for (let index = 0; index < 20; index += 1) {
                await mkdir(join(place, String(index)));
                if (index === 0) continue;
                await symlink(join(place, String(index)), join(place, `to-${index}`));
                await symlink(join(place, `to-${index}`), join(place, String(index - 1), "next"));
            }
            const end = join(place, "19", "end");
            const further = join(place, "further");
            for (const target of [fenced, "/proc/sys"]) {
                await symlink(target, end);
                await expect(poll(config, null, home)).rejects.toMatchObject({
                    code: "fenced_path",
                });
                await rm(end);
                await symlink(target, further);
                await symlink(further, end);
                const told = await poll(config, null, home);
                expect(told.events.map((event) => event.observed.tag)).toEqual(["v1"]);
                for (const link of [end, further]) await rm(link);
            }
        },
    );

    // Rejects a walk that keeps a link in the path of what stands behind it. That path is longer here than the system takes
    // one, and Git, which starts in the repository, reads the directory.
    test.skipIf(process.platform !== "linux")(
        "git_tag_matching follows a link out of a repository that stands very deep",
        async () => {
            const { repo, firstSha } = await createRepository();
            let deep = await temporaryDirectory();
            while (Buffer.byteLength(deep) < 3_850) deep = join(deep, "d".repeat(100));
            await cp(join(repo, ".git"), join(deep, ".git"), { recursive: true });
            const linked = await temporaryDirectory();
            const name = Array(3).fill("n".repeat(100)).join("/");
            await mkdir(join(linked, name), { recursive: true });
            await writeFile(join(linked, name, "v1"), `${firstSha}\n`);
            await symlink(linked, join(deep, ".git", "refs", "tags", "link"));
            const told = await poll({ kind: "git_tag_matching", repo_path: deep, pattern: "*" });
            expect(told.events.map((event) => event.observed.tag)).toEqual([`link/${name}/v1`]);
        },
    );

    // Rejects a walk that looks at a name only where it reads it: a directory that waits for its turn becomes a link to a
    // fenced directory, or one by which Git alone comes there and this process to nothing.
    test.skipIf(process.platform !== "linux")(
        "git_tag_matching looks at a name among the tags when its turn comes",
        async () => {
            const { repo, firstSha, tags } = await createRepository();
            const home = await temporaryDirectory("fs-observer-home-");
            const run = join(home, ".local", "share", "eidnara", "run");
            await mkdir(run, { recursive: true });
            await writeFile(join(run, "told"), `${firstSha}\n`);
            const late = join(tags, "late");
            let target = "";
            const entries = Dir.prototype[Symbol.asyncIterator];
            const replacing = spyOn(Dir.prototype, Symbol.asyncIterator).mockImplementation(
                async function* (this: Dir) {
                    yield* entries.call(this);
                    if (!lstatSync(late).isDirectory()) return;
                    if (!String(this.path).endsWith("/refs/tags")) return;
                    rmdirSync(late);
                    symlinkSync(target, late);
                },
            );
            try {
                const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" } as const;
                for (target of [run, `/proc/self/cwd/${relative(repo, run)}`]) {
                    await mkdir(late);
                    await expect(poll(config, null, home)).rejects.toMatchObject({
                        code: "fenced_path",
                    });
                    expect(await git(repo, "tag", "--list")).toBe("late/told");
                    await rm(late);
                }
            } finally {
                replacing.mockRestore();
            }
        },
    );

    // Rejects a walk over files in a repository that keeps its tags in a table: Git reads none of them there.
    test.skipIf(!canReftable)(
        "git_tag_matching reads no directory in a repository of the reftable format",
        async () => {
            const { repo, tags } = await createRepository("--ref-format=reftable");
            await git(repo, "tag", "v1");
            const home = await temporaryDirectory("fs-observer-home-");
            const fenced = join(home, ".local", "share", "eidnara", "run");
            for (const directory of [fenced, tags]) await mkdir(directory, { recursive: true });
            await symlink(fenced, join(tags, "link"));
            const config = { kind: "git_tag_matching", repo_path: repo, pattern: "v*" } as const;
            const told = await poll(config, null, home);
            expect(told.events.map((event) => event.observed.tag)).toEqual(["v1"]);
        },
    );

    // Rejects a walk that refuses a poll at the README's limit or answers one above it; one that counts a directory once
    // which Git reads by two links; and one that counts a name which Git passes over.
    test("git_tag_matching counts the names that Git reads up to the limit", async () => {
        const { repo, tags } = await createRepository();
        const shared = await temporaryDirectory();
        for (const link of ["a", "b"]) await symlink(shared, join(tags, link));
        await writeFile(join(tags, "old.lock"), "");
        // A packed tag is no name in a directory.
        await git(repo, "tag", "v0");
        await git(repo, "pack-refs", "--all");
        // Each of the three readings that count gives so many names more that they and the two links make 8,388,608.
        const more = (8_388_608 - 2) / 3;
        const entries = Dir.prototype[Symbol.asyncIterator];
        const filled = spyOn(Dir.prototype, Symbol.asyncIterator).mockImplementation(
            async function* (this: Dir) {
                yield* entries.call(this);
                const file = { name: "x", isFile: () => true } as Dirent;
                for (let index = 0; index < more; index += 1) yield file;
            },
        );
        try {
            const config = { kind: "git_tag_matching", repo_path: repo, pattern: "v*" } as const;
            const told = await poll(config);
            expect(told.events.map((event) => event.observed.tag)).toEqual(["v0"]);
            await git(repo, "tag", "v1");
            await expect(poll(config)).rejects.toMatchObject({
                code: "git_error",
                message: expect.stringContaining("too many entries"),
            });
        } finally {
            filled.mockRestore();
        }
    }, 60_000);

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
        execFileSync("git", ["-C", repo, "update-ref", "--stdin"], {
            input: updates,
            env: GIT_ENV,
        });
        const listing = execFileSync("git", ["-C", repo, "tag", "--list", "--no-column", "v*"], {
            encoding: "utf8",
            maxBuffer: 64 * 1024 * 1024,
            env: GIT_ENV,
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

    // Rejects a poll that drops a told tip where a fetch brings its history behind the question for its descent.
    test.skipIf(process.platform === "win32")(
        "git_commit_after keeps a told tip whose history comes in the course of a poll",
        async () => {
            const { repo, firstSha } = await createRepository();
            await git(repo, "branch", "first");
            await commit(repo, "two\n");
            const client = await temporaryDirectory();
            await git(client, "clone", "--no-local", "--no-single-branch", repo, ".");
            const config = { kind: "git_commit_after", repo_path: client, sha: firstSha } as const;
            const told = await poll(config);
            expect(told.events).toHaveLength(1);
            await git(client, "fetch", "--depth=1", "origin", "main");
            const bin = await temporaryDirectory();
            const home = await temporaryDirectory("fs-observer-home-");
            const path = `${bin}:${process.env.PATH}`;
            const real = Bun.which("git");
            // This Git fails where the roots are asked. The message names no commit, since both came from Git.
            const failing = `#!/bin/sh\ncase "$*" in *rev-list*) exit 3 ;; esac\nexec ${real} "$@"\n`;
            await writeFile(join(bin, "git"), failing, { mode: 0o755 });
            const failed = await invoke({ scalar: told.scalar, config }, home, path);
            expect(JSON.parse(failed.stderr).message).toBe(
                `Could not inspect ${client}: git rev-list --max-parents=0 --pretty=raw ended with 3; ` +
                    "Git's own words are not repeated, since they can quote a file",
            );
            // This one does not know the first question and repeats it.
            const old = `#!/bin/sh\ncase "$*" in *--is-shallow*) echo "$4"; exit ;; esac\nexec ${real} "$@"\n`;
            await writeFile(join(bin, "git"), old);
            const asked = await invoke({ scalar: told.scalar, config }, home, path);
            expect(JSON.parse(asked.stdout)).toEqual({ events: [], scalar: told.scalar });
            // This Git fetches the history once it has answered the question.
            const script = `#!/bin/sh
${real} "$@"
status=$?
case "$*" in *merge-base*) ${real} -C '${client}' fetch --quiet --unshallow origin 2>/dev/null ;; esac
exit $status
`;
            await writeFile(join(bin, "git"), script);
            const between = await invoke({ scalar: told.scalar, config }, home, path);
            expect(between.exitCode).toBe(0);
            expect(await git(client, "rev-parse", "--is-shallow-repository")).toBe("false");
            const { events, scalar } = JSON.parse(between.stdout);
            expect(events).toEqual([]);
            expect((await poll(config, scalar)).events).toHaveLength(0);
        },
    );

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
            // The commits that a comparison names came from Git's standard output.
            if (command.includes("merge-base")) expect(message).not.toMatch(/[0-9a-f]{40}/);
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

    /** A repository, a fenced directory, and a link's target by which Git alone comes from the one to the other. */
    async function fencedByProcess() {
        const home = await temporaryDirectory("fs-observer-home-");
        const run = join(home, ".local", "share", "eidnara", "run");
        await mkdir(run, { recursive: true });
        const { repo, firstSha, tags } = await createRepository();
        await writeFile(join(run, "told"), `${firstSha}\n`);
        const config = { kind: "git_tag_matching", repo_path: repo, pattern: "*" };
        const isRefused = async () => {
            const result = await invoke({ scalar: null, config }, home);
            expect(result.stdout).toBe("");
            expect(JSON.parse(result.stderr).code).toBe("fenced_path");
        };
        const byProcess = `/proc/self/cwd/${relative(repo, run)}`;
        return { repo, tags, run, byProcess, isRefused };
    }

    // Rejects a walk that looks for a link's end in this process alone. Git starts in the repository and comes to the
    // fenced directory; this process starts elsewhere and finds nothing there.
    test.skipIf(process.platform !== "linux")(
        "git_tag_matching refuses a link that leads Git elsewhere than this process",
        async () => {
            const { repo, tags, byProcess, isRefused } = await fencedByProcess();
            const between = join(await temporaryDirectory(), "between");
            await symlink(byProcess, between);
            const listed = join(tags, "link");
            const near = relative(tags, between);
            // Two ways that end at no directory: below a file, and at one.
            const noWay = ["/proc/self/status/below", "/dev/fd/0"];
            for (const target of [byProcess, between, near, ...noWay]) {
                await symlink(target, listed);
                if (!noWay.includes(target)) {
                    expect(await git(repo, "tag", "--list")).toBe("link/told");
                }
                await isRefused();
                await rm(listed);
            }
            await rmdir(tags);
            await symlink(byProcess, tags);
            expect(await git(repo, "tag", "--list")).toBe("told");
            await isRefused();
        },
    );

    // Rejects the same walk where it takes the name of a link for text: one further on the way, the link's own, or that of
    // the namespace around it.
    test.skipIf(!canNameBytes)(
        "git_tag_matching refuses such a link also where a name is no text",
        async () => {
            const { tags, run, byProcess, isRefused } = await fencedByProcess();
            const odd = (parent: string) =>
                Buffer.concat([Buffer.from(`${parent}/`), Buffer.from([0xff])]);
            const further = odd(await temporaryDirectory());
            await symlink(byProcess, further);
            await symlink(further, join(tags, "link"));
            await isRefused();
            await rm(join(tags, "link"));
            for (const target of [byProcess, run]) {
                await symlink(target, odd(tags));
                await isRefused();
                await rm(odd(tags));
            }
            await mkdir(odd(tags));
            await symlink(byProcess, Buffer.concat([odd(tags), Buffer.from("/link")]));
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
