import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { hideProjectDirectories } from "./issue-projects";

const roots: string[] = [];
const asWritten = (text: string) => text;

/** A directory of the test's own. */
function temporary(): string {
    const root = mkdtempSync(join(tmpdir(), "eidnara-projects-"));
    roots.push(root);
    return root;
}

/** Has a `.git` of its own, so no checkout that this machine has around it is its project. */
function checkout(...path: [string, ...string[]]): string {
    const project = join(...path);
    mkdirSync(join(project, ".git"), { recursive: true });
    return project;
}

/** A repository with a package in it, in a directory with a company's name. */
function repository(): string {
    const project = checkout(temporary(), "acme", "bluebird");
    mkdirSync(join(project, "packages", "api"), { recursive: true });
    return project;
}

afterEach(() => {
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("hideProjectDirectories", () => {
    it("writes one name for one project wherever its directory stands, and keeps what is below it", () => {
        const project = repository();
        const other = checkout(project, "..", "redwing");
        const directories = [join(project, "packages", "api"), project, other];
        for (const [text, expected] of [
            [
                `- Project directory: ${project}/packages/api`,
                "- Project directory: [project]/packages/api",
            ],
            [`open '${project}/.eidnara/eidnara.jsonc'`, "open '[project]/.eidnara/eidnara.jsonc'"],
            [`at load (file://${project}/src/x.ts:1:2)`, "at load (file://[project]/src/x.ts:1:2)"],
            [`It stands in ${project}.`, "It stands in [project]."],
            [`{"directory": "${other}"}`, '{"directory": "[project 2]"}'],
        ] as const) {
            expect(hideProjectDirectories(text, directories, asWritten), text).toBe(expected);
        }
        for (const text of [`${project}-old/notes.md`, `${project}.bak`, `/mnt${project}`]) {
            expect(hideProjectDirectories(text, directories, asWritten), text).toBe(text);
        }
    });

    it("looks for the directory as the report writes it", () => {
        const alice = temporary();
        const project = checkout(alice, "work", "acme");
        const sanitize = (text: string) => text.replaceAll(alice, "~");
        const report = sanitize(`dir=${project}`);
        expect(report).toBe("dir=~/work/acme");
        expect(hideProjectDirectories(report, [project], sanitize)).toBe("dir=[project]");
    });

    it.if(process.platform !== "win32")("knows a project by its link too", () => {
        const project = repository();
        const link = join(project, "..", "..", "shortcut");
        symlinkSync(project, link);
        const report = `${link}/packages/api and ${project}/README.md`;
        expect(hideProjectDirectories(report, [join(link, "packages", "api")], asWritten)).toBe(
            "[project]/packages/api and [project]/README.md",
        );
    });

    it("takes neither the home directory nor the root of the file system for a project", () => {
        const home = temporary();
        const project = checkout(home, "work", "acme");
        const before = process.env.HOME;
        process.env.HOME = home;
        try {
            const report = `/ and ${home} and ${project}`;
            expect(hideProjectDirectories(report, ["/", home], asWritten)).toBe(report);
            expect(hideProjectDirectories(report, [home, project], asWritten)).toBe(
                `/ and ${home} and [project 2]`,
            );
        } finally {
            if (before === undefined) delete process.env.HOME;
            else process.env.HOME = before;
        }
    });
});
