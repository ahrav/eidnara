import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");

function read(path: string): string {
    return readFileSync(join(ROOT, path), "utf8");
}

// Joins every run of whitespace to one space, so a claim matches whatever line breaks the prose wraps it in.
function joined(text: string): string {
    return text.replace(/\s+/g, " ").trim();
}

// The bullet labeled `label` under the README's "What it does" heading: its first line and the indented
// lines that continue it, up to the next bullet, blank line, or heading. A bullet of that label elsewhere in
// the file is no match.
function bullet(readme: string, label: string): string {
    const lines = readme.split("\n");
    const heading = lines.indexOf("## What it does");
    if (heading < 0) throw new Error('README has no "## What it does" heading');
    const next = lines.findIndex((line, at) => at > heading && line.startsWith("#"));
    const section = lines.slice(heading + 1, next < 0 ? lines.length : next);
    const first = section.findIndex((line) => line.startsWith(`- **${label}.**`));
    if (first < 0) throw new Error(`README has no ${label} bullet under "## What it does"`);
    const rest = section.slice(first + 1);
    const end = rest.findIndex((line) => !line.startsWith("  "));
    return joined([section[first], ...rest.slice(0, end < 0 ? rest.length : end)].join("\n"));
}

// The README states what `eidnara_search` reaches as the code does: on OpenCode the tool binds the Git
// worktree root of the session's directory (`resolveProjectRootDirectory` in
// `packages/opencode-plugin/src/tools/eidnara-search/execute.ts`), while the block and capture bind the
// directory OpenCode reports; on Pi every surface binds the Git worktree root of the working directory. The
// wire contract keeps the named-file records out of the search projection, and a stale mark makes a rule
// labeled on explicit search and hidden from the block.
describe("README search claim", () => {
    test("the wire contract keeps named-file records out of search", () => {
        expect(joined(read("docs/host-wire-protocol.md"))).toContain(
            "The search projection publishes none of the records, so `eidnara_search` ranks none, and a `kernel.read` page returns them with `domain_id` `named-files`.",
        );
    });

    test("the Search bullet claims no reach past the search projection", () => {
        const search = bullet(read("README.md"), "Search");
        expect(search).not.toContain("every stored memory");
        expect(search).not.toContain("this project's stored memory");
        expect(search).toContain("The list of named files is not searchable.");
    });

    test("the Search bullet names the project the tool searches on each harness", () => {
        const search = bullet(read("README.md"), "Search");
        expect(search).toContain("including the statements and open work a block leaves out.");
        expect(search).toContain("On Pi the tool searches the session's project, the one its block and capture use.");
        expect(search).toContain(
            "On OpenCode it searches the project of the Git worktree root that holds the session's directory, or of that directory outside a repository, while the block and capture use the directory itself,",
        );
        expect(search).toContain("which binds the same project as `eidnara_search`.");
    });

    test("the Search bullet says what search returns for a stale rule", () => {
        expect(bullet(read("README.md"), "Search")).toContain(
            "A rule marked stale leaves the block, and `eidnara_search` still returns it, marked `trust=[labeled]`.",
        );
    });

    test("the Project memory bullet credits the list of named files to Pi's recorder, not to extraction", () => {
        const memory = bullet(read("README.md"), "Project memory");
        expect(memory).toContain("extract what the user stated: standing rules and open work.");
        expect(memory).not.toContain("the documents the user named");
        expect(memory).toContain(
            "In a Pi session working in the project's root, the daemon also records each project file that a user message named and the agent then opened with `read` or named in a `bash` command.",
        );
    });

    test("a bullet is read under its heading, up to the next bullet", () => {
        const readme = [
            "# Title",
            "",
            "- **Search.** a bullet above the heading",
            "",
            "## What it does",
            "",
            "- **Search.** one",
            "  two",
            "- **Other.** three",
            "",
            "## Next",
            "",
            "- **Search.** below the section",
        ].join("\n");
        expect(bullet(readme, "Search")).toBe("- **Search.** one two");
        expect(bullet(readme, "Other")).toBe("- **Other.** three");
        expect(() => bullet(readme.replace("- **Search.** one", "- **Kept.** one"), "Search")).toThrow(
            'README has no Search bullet under "## What it does"',
        );
        expect(() => bullet("- **Search.** one", "Search")).toThrow('README has no "## What it does" heading');
    });
});
