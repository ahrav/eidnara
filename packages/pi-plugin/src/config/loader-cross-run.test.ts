import { expect, it } from "bun:test";
import { join } from "node:path";

const OPENCODE = join(import.meta.dir, "../../../opencode-plugin");
const PI = join(import.meta.dir, "../..");

/**
 * Where the two loaders differ: the cases of OpenCode's `src/config/index.test.ts` that fail against Pi's loader, and
 * the cases of Pi's that fail against OpenCode's, each once, with why. A case that fails and is not named here fails the
 * test below, and so does a named one that passes. Twelve of OpenCode's cases judge its readers of one tier and one judges a
 * reader of the fixture, and Pi's cases of a settings file that it does not read judge the notice alone: those call no
 * loader that the mapping replaces, and pass here for that.
 */
const DIFFERS: ReadonlyArray<{ why: string; opencode?: string[]; pi?: string[] }> = [
    {
        why: "Pi's loader alone is told of the file that the start of its run did not read. A process of OpenCode keeps the name that an instance before had read.",
        pi: [
            "loadPiConfig > turns every memory switch off behind a start that did not read the user's file, where the file names a person by now",
        ],
    },
    {
        why: "A session's own file below the checkout's root. OpenCode's loader takes its noes to memory beside the root's file, and what follows for a session is told of there; Pi's reads the root's file alone, as its sessions do.",
        opencode: [
            "tier readers name the refused file and key path > a session goes by the file at the checkout's root and names first a file that the session's own directory holds beside it",
            "tier readers name the refused file and key path > a session takes the root's file only where the user who runs it owns the root",
        ],
    },
    {
        why: "The label of what the parse of both files together says: `[merged config]` in Pi, also where one file loads; in OpenCode `[config]`, or that file's label where one loads. Pi says besides that an invalid field is `in the user config`.",
        pi: [
            "loadPiConfig > prunes an invalid history_summarizer leaf and keeps the summarizer chain",
            "loadPiConfig > project memory switches > names an invalid USER memory leaf as a user field and keeps the PROJECT's valid memory siblings",
            "a substituted key or value in a loader's diagnostics > renders each shape of a rejected value as OpenCode's loader does",
        ],
    },
    {
        why: "A tier's outcome. OpenCode's is `schema-recovery` where the schema or the project's sanitizer refused a value of the file; Pi's says how the file was read. Pi's combined outcome and its recovered keys count what the merged parse refused alone: no value that the sanitizer took out, and no user's value that a project's hides. Two of the cases read a label as well.",
        opencode: [
            "loadPluginConfigDetailed — combined outcome > reports a user-tier schema recovery that a valid project override hides from the merged parse",
            "loadPluginConfigDetailed — combined outcome > does not repeat a user-tier recovery warning the merged parse also reports",
            "loadPluginConfigDetailed — combined outcome > attributes a user-only schema recovery to the user source",
            "loadPluginConfigDetailed — combined outcome > attributes a merged recovery caused by a project value to the project source",
            "loadPluginConfigDetailed — combined outcome > attributes a nested project leaf recovery to the project, not to a user block it merged into",
            "loadPluginConfigDetailed — combined outcome > does not blame the project for a user-only recovery inside a block the project also touches",
            "loadPluginConfigDetailed — combined outcome > marks the project source when the sanitizer strips or constrains a project value",
            "loadPluginConfigDetailed: project memory switches > keeps a user file's memory false beside its own command of a wrong form, and rejects a project true against it",
            "loadPluginConfigDetailed: project memory switches > applies a project false for memory.enabled and memory.auto_promote, keeps a user-tier false over a project true or a non-boolean, and attributes each rejection to the project",
        ],
        pi: [
            "loadPiConfig > keeps protected USER blocks when the PROJECT replaces the parent with a non-object",
            "loadPiConfig > keeps the USER threshold when the PROJECT threshold is wholly invalid",
        ],
    },
    {
        why: "The words for a top level that is no object: `config root must be ...` with the value's shape in Pi, `config top level must be ...` with its type in OpenCode.",
        opencode: ["null", "an array", "a number", "a string", "a boolean"].map(
            (type) =>
                `loadPluginConfigDetailed — non-object top level > treats a user config whose top level is ${type} as a parse error and falls back to defaults`,
        ),
        pi: [
            "loadPiConfig > treats a non-object config root as a parse failure instead of crashing",
            "a substituted key or value in a loader's diagnostics > reports only the length of a number that is the whole file",
            "a substituted key or value in a loader's diagnostics > says of a file that gives no object the same in the warning and in the admission reason: Pi's sentence with the shape, OpenCode's with the type alone",
        ],
    },
    {
        why: "The words for a file that does not load. Pi ends each with `using defaults for this file.` and says `failed to load` also of one that cannot be read, where OpenCode says `failed to read`.",
        pi: [
            "loadPiConfig > folds nothing beside a project tier that cannot be looked at",
            "loadPiConfig > warns and falls back to defaults for invalid JSONC",
        ],
    },
    {
        why: "An advisory on a sensitive path makes the outcome `substitution-failure` in Pi and leaves it `ok` in OpenCode.",
        opencode: [
            "loadPluginConfigDetailed — sensitive-path advisory > does not report a successfully inlined sensitive file as a substitution failure",
        ],
        pi: [
            "a substituted key or value in a loader's diagnostics > binds each failure to its own path, file and message, and an advisory counts for the outcome alone",
        ],
    },
    {
        why: "A project's invalid leaf in a block that the user's file sets too: Pi takes the user's whole block, OpenCode drops the leaf and keeps the rest of both.",
        opencode: [
            "loadPluginConfig — project compaction trust boundary > keeps user history_summarizer.model and disable when the project adds a schema-invalid leaf",
        ],
        pi: [
            "loadPiConfig > keeps the user's agent block when an invalid PROJECT field breaks the merged block",
            "loadPiConfig > project memory switches > keeps each PROJECT false when an invalid PROJECT memory leaf restores the USER memory block",
        ],
    },
    {
        why: "A context_researcher whose `disable` has a wrong form. Pi drops its block and OpenCode keeps it with `disable: true`, so the agent runs in neither.",
        opencode: [
            "loadPluginConfig — secret redaction > keeps the block of a context_researcher whose disable has a wrong form, turned off, and says so",
        ],
        pi: [
            "loadPiConfig > rejects the whole USER context_researcher block when disable is invalid",
        ],
    },
    {
        why: "The words for a user's block that lacks a required leaf. Both loaders drop it: Pi names it as an invalid value, OpenCode says that a field is missing. No block of a project's can lack one, since each key with a required leaf is the user's alone.",
        pi: [
            "loadPiConfig > drops a block whose required leaf is missing instead of failing recovery outright",
        ],
    },
    {
        why: "The schema's own reason for a refused value, which OpenCode prints behind the warning and Pi does not.",
        opencode: [
            "loadPluginConfig — secret redaction > rejects execute_threshold_percentage > 90 with the cache-safety explanation (issue #111)",
        ],
    },
    {
        why: "`disabled_hooks` of both files: OpenCode joins the two lists; Pi, which reads the key nowhere, takes the project's as it takes any other list.",
        opencode: [
            "loadPluginConfig — raw merge preserves user fields not set in project > disabled_hooks union-merges across user and project",
        ],
    },
];

/** The names of the cases that fail where the package's loader is the other one behind the mapping of `preload`. */
function failing(cwd: string, preload: string): string[] {
    const child = Bun.spawnSync(
        [
            process.execPath,
            "test",
            "--preload",
            join(import.meta.dir, "__tests__", preload),
            "src/config/index.test.ts",
        ],
        {
            cwd,
            env: { ...process.env, NO_COLOR: "1", FORCE_COLOR: undefined },
            stdout: "ignore",
            stderr: "pipe",
            timeout: 50_000,
            killSignal: "SIGKILL",
        },
    );
    const output = child.stderr.toString();
    // The runner names each failing case where it fails and once more at the end.
    const names = new Set(
        [...output.matchAll(/^\(fail\) (.*?)(?: \[[\d.]+ms\])?$/gm)].map(([, name]) => name ?? ""),
    );
    expect(output).toMatch(new RegExp(`^ ${names.size} fail$`, "m"));
    // An error outside every case, as in a `describe`, is counted apart and leaves cases out, as a skipped case is.
    expect(output).not.toMatch(/^ \d+ (errors?|skip|todo|filtered out)$/m);
    expect({ exitCode: child.exitCode, signal: child.signalCode ?? null }).toEqual({
        exitCode: names.size > 0 ? 1 : 0,
        signal: null,
    });
    return [...names];
}

for (const [loader, cwd, preload] of [
    ["opencode", OPENCODE, "opencode-through-pi.ts"],
    ["pi", PI, "pi-through-opencode.ts"],
] as const) {
    it(`each case of the ${loader} loader's tests passes against the other loader, or is named with its reason`, () => {
        expect(DIFFERS.filter(({ why }) => why.trim() === "")).toEqual([]);
        const named = DIFFERS.flatMap((group) => group[loader] ?? []);
        expect(failing(cwd, preload).sort()).toEqual(named.sort());
    }, 60_000);
}
