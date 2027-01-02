import { afterAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { buildName } from "./build-name";

const scratch = realpathSync(mkdtempSync(join(tmpdir(), "build-name-")));
afterAll(() => rmSync(scratch, { recursive: true, force: true }));

// A git of its own: no configuration of the machine or the user, and no repository above the scratch directory.
function git(...args: string[]): string {
    const run = spawnSync("git", args, {
        cwd: scratch,
        encoding: "utf8",
        env: {
            PATH: process.env.PATH,
            GIT_CONFIG_GLOBAL: "/dev/null",
            GIT_CONFIG_NOSYSTEM: "1",
            GIT_AUTHOR_NAME: "a",
            GIT_AUTHOR_EMAIL: "a@example.invalid",
            GIT_COMMITTER_NAME: "a",
            GIT_COMMITTER_EMAIL: "a@example.invalid",
        },
    });
    if (run.status !== 0) throw new Error(run.stderr);
    return run.stdout.trim();
}

describe("the name of a build", () => {
    // Rejects a name from another tag than a release's, one that leaves a changed file unsaid, and one that takes a build's own
    // output, which no commit holds, for a change.
    test("is the release's tag, else the commit, and says where a tracked file differs", () => {
        const name = (given?: string) => buildName(scratch, given ?? "");
        expect(name()).toBeUndefined();
        git("init", "--quiet");
        writeFileSync(join(scratch, "tracked"), "one\n");
        git("add", "tracked");
        git("commit", "--quiet", "--message", "one");
        const commit = git("rev-parse", "HEAD").slice(0, 10);
        expect(name()).toBe(commit);
        git("tag", "evaluation-2027.01.02");
        writeFileSync(join(scratch, "output"), "of a build\n");
        expect(name()).toBe(commit);
        git("tag", "eidnara-2027.01.03");
        expect(name()).toBe("eidnara-2027.01.03");
        writeFileSync(join(scratch, "tracked"), "two\n");
        expect(name()).toBe("eidnara-2027.01.03-changed");
        expect(name("eidnara-2027.01.04")).toBe("eidnara-2027.01.04");
        for (const given of ["two words", "a\nb", "x".repeat(65)])
            expect(() => name(given)).toThrow("EIDNARA_BUILD_NAME");
    });
});
