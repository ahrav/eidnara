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

// `opencode_argv_env_stdin_contract` in `crates/host-runtime/tests/model_execution_subprocess.rs` holds the two
// settings behind these sentences, and `a_model_call_goes_through_the_proxy_of_the_daemons_start` in
// `crates/daemon/tests/lifecycle_cli.rs` what the pinned OpenCode asks with them ahead of its model call.
describe("README network claim", () => {
    test("the network bullet names which hosts the OpenCode of a daemon's model run asks", () => {
        const items = read("README.md").split(/\n(?=- |#)/);
        const network = items.filter((item) => item.startsWith("- The daemon passes the starter's network settings"));
        expect(network.map(joined)).toEqual([
            expect.stringContaining(
                "The OpenCode that the daemon starts for a model run asks the provider, and the hosts that `instructions` in a machine-wide OpenCode configuration (`/etc/opencode`) name. It does not fetch OpenCode's list of models, and it asks the npm registry only where an npm configuration above the data root is one that npm itself refuses.",
            ),
        ]);
    });
});

// The README states what `eidnara_search` reaches as the code does: on OpenCode the tool binds the Git
// worktree root of the session's directory (`resolveProjectRootDirectory` in
// `packages/opencode-plugin/src/tools/eidnara-search/execute.ts`), while the block and capture bind the
// directory OpenCode reports; on Pi every surface binds the Git worktree root of the working directory. The
// wire contract keeps the named-file records out of the search projection. Ranked search permits a rule only
// while its state is current (`judge_selected_for_surface` in `crates/retrieval/src/claims.rs`), so a stale
// mark takes a rule out of the ranked results and the block. Long prose and the unavailable-route
// fallback read the canonical rows, where a stale rule may match and is tagged `stale`. Pi's recorder is
// bounded by `crates/daemon/src/named_files.rs`.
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

    test("the Search bullet says when a stale rule can come back and which words of a long question are searched", () => {
        const search = bullet(read("README.md"), "Search");
        expect(search).toContain(
            "A rule marked stale leaves the block. On a standard installation, where no search is ranked, the tool reads the stored rows and can still return it, behind the rules that are not stale; a search by words then says that it is stale. Where ranked search is available it leaves the ranked results, and a question of more than 16 words can still return it.",
        );
        expect(search).toContain(
            "In the memories a question of more than 16 words is searched by its first 16 different words of two letters or more, and the answer says when it left some out. In the summaries each word of three letters or more counts, apart from common ones. A question may have at most 4,096 bytes and 512 tokens.",
        );
        expect(read("crates/retrieval/src/claims.rs")).toContain(
            "CandidateState::Current => UseVerdict::Permitted(judged.visibility),",
        );
    });

    test("the bullet on moved and copied checkouts says that another worktree, clone or submodule has none of a project's statements", () => {
        expect(bullet(read("README.md"), "Moved and copied checkouts")).toContain(
            "a second clone, a second worktree (`git worktree add`), a submodule. Within one data root no command copies the statements of another one. To take one along, open the old folder in a session, find it with `/eidnara-memory-mark list`, which shows how it starts, and state it again in the new folder.",
        );
    });

    test("the bullet on moved and copied checkouts says how a statement of an earlier checkout at a path leaves the block, behind the sentence on the path", () => {
        expect(bullet(read("README.md"), "Moved and copied checkouts")).toContain(
            " A new project at the path of an earlier one is given the earlier one's statements. Marking one stale by its id, or erasing it by its object id as [Erasing one memory](#erasing-one-memory) says, takes it out of the block. ",
        );
    });

    test("the Project memory bullet credits the list of named files to Pi's recorder, not to extraction", () => {
        const memory = bullet(read("README.md"), "Project memory");
        expect(memory).toContain("extract what the user stated: standing rules and open work.");
        expect(memory).not.toContain("the documents the user named");
        expect(memory).toContain(
            "In a Pi session working in the project's root, the daemon also records the project files that a user message named and the agent then opened with `read` or named in a `bash` command: paths of at most 256 bytes of ASCII letters, digits and `._-/+@`, up to eight from one model request and 64 a session.",
        );
        const recorder = read("crates/daemon/src/named_files.rs");
        expect(recorder).toContain("const MAX_PASS_FILES: usize = 8;");
        expect(recorder).toContain("const MAX_SESSION_FILES: usize = 64;");
        expect(recorder).toContain("const MAX_PATH_BYTES: usize = 256;");
        expect(recorder).toContain("ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '/' | '+' | '@')");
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

// The README says what the store keeps behind a named file, a correction, a dismissed note and the removal in the words
// ruled for #1843, each at the place that the ruling names by the neighbours it quotes. The words are those of that issue's first
// comment; "in your user configuration" and "normally" are the two clauses ruled behind the review. The plugins' answer
// to a named file's id repeats the first sentence (`packages/opencode-plugin/src/shared/memory-mark-command.test.ts`).
// A merge that drops a sentence, moves it, or changes a word of it fails here.
describe("README kept-text claim", () => {
    test("says what keeps a named file out of later sessions, behind the sentence on what is not listed", () => {
        expect(bullet(read("README.md"), "Scope and lifetime")).toContain(
            "and the named files are not listed. No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back. With `memory.auto_inject.enabled` set to `false` in your user configuration it stays out with the whole block, and the record of the path goes when that project's memory is deleted, as [Deleting one project's memory](#deleting-one-projects-memory) says, or with all of the store; the prompt text of a session that was given the list keeps the path until a later request of that session replaces that text, what is stored of that session is deleted, or all of the store is. When a rule no longer applies, run",
        );
    });

    test("says what a correction replaces and keeps, behind the sentences on a stale rule stated again and on where it is named", () => {
        const scope = bullet(read("README.md"), "Scope and lifetime");
        const replaced =
            "The list and the status dialog name it stale. Where memory is off the list does neither this nor the lookup of an earlier id. Where memory takes a statement of yours as the correction of a stored rule, it normally replaces that rule and is kept word for word, with the old value where you name it, so later blocks can hold that value again. The session says behind the turn which rule it replaced, and says so too where your correction was kept for search alone and replaced nothing, unless the rule that it names counts as the later statement under the capture ordering rules (below); then it is kept for search and its session is not told. To have a value out of the block, mark the rule that holds it stale and state the new rule without the value. Where the block of the session in which you stated the stale rule had taken it back, that block can still quote it in the line that says so. ";
        expect(scope).toContain(replaced);
        const [ahead, behind] = scope.split(replaced);
        expect(ahead).toContain(" list 5500 -- --all`. A stale rule leaves the block and stays listed, and stating it again can store it as a new rule. ");
        expect(behind).toContain("The text of a replaced rule stays in the store. Where memory reads a statement of yours late");
    });

    test("says in the One local store bullet that a dismissed note and a deleted session's notes stay", () => {
        expect(bullet(read("README.md"), "One local store")).toContain(
            " A note that the agent wrote with `eidnara_note` and dismissed stays in the Memory Store and can still be read with the `dismissed` or `all` filter, but not by default. The text of a session's notes also stays when that session is deleted. All of it at once can be deleted",
        );
    });

    test("says in the removal's section what OpenCode's own database can keep", () => {
        const [, behind = ""] = read("README.md").split("\n### Removing what Eidnara stored\n");
        expect(joined(behind.split("\n## ")[0] ?? "")).toContain(
            "and your backups. OpenCode's `opencode/opencode.db` and its `-wal` under the data home can keep Eidnara's extraction prompts, including your message and any memories it was compared with, even after the sessions and Eidnara's files are removed. While the plugin is on",
        );
    });
});
