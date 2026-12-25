import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { hideProjectDirectories } from "./issue-projects";

const roots: string[] = [];
const asWritten = (text: string) => text;

/** A repository with a package in it, in a directory with a company's name. */
function repository(): string {
    const root = mkdtempSync(join(tmpdir(), "eidnara-projects-"));
    roots.push(root);
    const project = join(root, "acme", "bluebird");
    mkdirSync(join(project, ".git"), { recursive: true });
    mkdirSync(join(project, "packages", "api"), { recursive: true });
    return project;
}

afterEach(() => {
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("hideProjectDirectories", () => {
    it("writes one name for one project wherever its directory stands, and keeps what is below it", () => {
        const project = repository();
        const other = join(project, "..", "redwing");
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
        const sanitize = (text: string) => text.replaceAll("/Users/alice", "~");
        const report = sanitize("dir=/Users/alice/work/acme");
        expect(hideProjectDirectories(report, ["/Users/alice/work/acme"], sanitize)).toBe(
            "dir=[project]",
        );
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
        const report = `/ and ${homedir()} and ${homedir()}/work/acme`;
        expect(hideProjectDirectories(report, ["/", homedir()], asWritten)).toBe(report);
        expect(
            hideProjectDirectories(report, [homedir(), join(homedir(), "work", "acme")], asWritten),
        ).toBe(`/ and ${homedir()} and [project 2]`);
    });
});
