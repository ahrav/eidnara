import { afterEach, beforeEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const GUARD = join(import.meta.dir, "forbid-python-files.sh");
// The `gates` job and `.githooks/pre-commit` reach the guard through this script.
const ENTRY = join(import.meta.dir, "forbid-comment-markers.sh");

let repo: string;

// A hook or `git rebase --exec` exports GIT_DIR and GIT_INDEX_FILE; with them a
// fixture's `git` would write its planted entries into the caller's index. The
// host's Git configuration stays out of the fixture and of the guard's run too.
function isolated(extra: Record<string, string> = {}): Record<string, string | undefined> {
    const inherited = Object.entries(process.env).filter(([key]) => !key.startsWith("GIT_"));
    return { ...Object.fromEntries(inherited), GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1", ...extra };
}

function git(args: string[], input?: string | Buffer): string {
    const result = spawnSync("git", args, { cwd: repo, encoding: "utf8", input, env: isolated() });
    if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${result.stderr}`);
    return result.stdout.trim();
}

// Plants an index entry and no file. The guard reads the index, so a guard that
// walks the working tree passes every planted case, and the test writes no
// Python file, not even to a temporary directory. A name may hold any byte.
function track(name: string | Buffer, content = "plain text\n"): void {
    const blob = git(["hash-object", "-w", "--stdin"], content);
    const path = typeof name === "string" ? Buffer.from(name) : name;
    git(["update-index", "-z", "--index-info"], Buffer.concat([Buffer.from(`100644 ${blob}\t`), path, Buffer.from([0])]));
}

type Run = { script?: string; args?: string[]; cwd?: string; env?: Record<string, string> };

function run({ script = GUARD, args = [], cwd = repo, env }: Run = {}): { status: number | null; stderr: string } {
    const result = spawnSync("bash", [script, ...args], { cwd, encoding: "utf8", env: isolated(env) });
    return { status: result.status, stderr: result.stderr };
}

function expectRefused(named: string, options: Run = {}): void {
    const { status, stderr } = run(options);
    expect(status).toBe(1);
    expect(stderr).toContain(`\n${named}`);
    expect(stderr).not.toContain("kept.ts");
}

beforeEach(() => {
    repo = mkdtempSync(join(tmpdir(), "forbid-python-files-"));
    git(["init", "-q"]);
    track("kept.ts");
});

afterEach(() => {
    rmSync(repo, { recursive: true, force: true });
});

const NAMES = ["tools/gen.py", "stubs/api.pyi", "win.pyw", "notebooks/plot.ipynb", "Tools/GEN.PY"];
test.each(NAMES)("refuses a tracked file named %s", (name) => {
    track(name);
    expectRefused(`${name}\n`);
});

test.each([
    ["env and a version", "#!/usr/bin/env python3\n"],
    ["a bare interpreter path", "#!/usr/bin/python\n"],
    ["a blank, a dotted version and an argument", "#! /usr/local/bin/python3.12 -u\n"],
    ["a long option of env that holds the program", "#!/usr/bin/env --split-string=python3\n"],
    ["a quoted program behind env", `#!/usr/bin/env -S "/usr/bin/python3" -u\n`],
    ["a free-threaded build", "#!/usr/bin/python3.13t\n"],
    ["a name ended by a NUL byte", "#!/usr/bin/python3\0\n"],
    ["another interpreter of the language", "#!/usr/bin/env pypy3\n"],
    ["upper case", "#!/USR/BIN/ENV PYTHON3\n"],
    // A relative path, behind blanks too.
    ["a relative path", "#!./venv/bin/python3\n"],
    ["a blank and a relative path", "#! venv/bin/pypy3\n"],
    // The search's `.` matches no NUL byte, and `grep` without `-a` takes one for a line's end.
    ["a NUL byte ahead of the word", "#!/usr/bin/\0python3\n"],
    // Refused on purpose: the pattern parses nothing, and the cure is another path.
    ["another program from a path that holds the word", "#!/opt/python-tools/bin/bash\n"],
    // A reader that stops after the first line breaks the pipe of a blob larger
    // than a pipe buffer, and under `pipefail` that reads as no match.
    ["a blob larger than a pipe buffer", `#!/usr/bin/env python3\n${"filler\n".repeat(40_000)}`],
    ["a binary blob", "#!/usr/bin/env python3\n\0\0archive"],
    ["a line longer than a pipe buffer", `#!/usr/bin/env python3 ${"x".repeat(100_000)}\n`],
])("refuses a first line that holds Python behind a path: %s", (_form, content) => {
    track("bin/tool", `${content}not a program\n`);
    expectRefused("bin/tool\n");
});

test("accepts files that only look close or only mention Python", () => {
    track("happy");
    track("docs/gen.py.md", "`tools/gen.py` began `#!/usr/bin/python3`:\n\n#!/usr/bin/env python3\n");
    // The first line of another program; a later line holds the word.
    track("run.sh", "#!/usr/bin/env bash\n# python3 is not started here\n");
    // A Rust inner attribute begins `#![`, whatever path it holds, also behind a blank.
    track("src/lib.rs", `#![doc="/usr/bin/python3 is gone"]\n`);
    track("src/main.rs", `#! [doc = "/usr/bin/python3 is gone"]\n`);
    // The same with no blank between `[` and the path, which a pattern that keeps out `[` only right behind `#!` refuses.
    track("src/bin/tool.rs", `#! [doc="/usr/bin/python3 is gone"]\n`);
    // A first line with no `/` ahead of the word.
    track("bin/bare", "#!python3\n");
    // Review holds the rule on a start of an interpreter: the guard reads no source line for one.
    track("src/holder.rs", `/* was Command::new("python3") */\nCommand::new("python3");\n`);
    track("src/run.ts", `spawnSync("python3", []);\n`);
    track("ci/run.sh", "tools=(python3 node)\necho done >&/tmp/python\nexec python3 tool\n");
    track(".githooks/pre-push", "/usr/bin/python3 tool\n");
    track(".github/workflows/ci.yml", "- name: lint; python3 checks\n  shell: python\n  run: python3 -m tool\n");
    track("package.json", `{ "description": "python tool" }\n`);
    expect(run()).toEqual({ status: 0, stderr: "" });
});

test("accepts the repository's own tree, where many files mention Python", () => {
    expect(run({ cwd: join(import.meta.dir, "..") })).toEqual({ status: 0, stderr: "" });
});

// CI scans a clean checkout: nothing is staged and nothing is changed there, so
// a guard that reads a diff or the status passes it. The planted entries have
// no file; the skip-worktree bit marks them as not checked out, which is no change.
test("refuses a path that is committed in a clean checkout", () => {
    track("tools/gen.py");
    const identity = ["-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid", "-c", "commit.gpgsign=false"];
    git([...identity, "commit", "-q", "--no-verify", "-m", "fixture"]);
    git(["update-index", "--skip-worktree", "kept.ts", "tools/gen.py"]);
    expect(git(["status", "--porcelain"])).toBe("");
    expectRefused("tools/gen.py\n", { script: ENTRY });
});

// Each tool fails alone, with a status no caller reads as a match. The search
// fails behind its output, so its candidate reaches the first-line read and is
// named before the run exits 2. `grep` fails in one pass at a time, by its flag.
const grepOn = (flag: string, then: string) => `case " $* " in *" ${flag} "*) ${then} ;; esac\nexec "${Bun.which("grep")}" "$@"`;
test.each([
    ["grep -z of the name pass", grepOn("-z", "exit 3")],
    ["sed", "exit 3"],
    // No count with a status that reads as no match, and a count of 0 with a status that does not.
    ["grep -c that prints no count", grepOn("-c", "exit 1")],
    ["grep -c that prints 0", grepOn("-c", "echo 0; exit 3")],
    ["git grep", `"${Bun.which("git")}" "$@" || exit\n[ "$1" != grep ] || exit 3`],
])("exits 2 on a failed %s, alone and through the entry", (tool, body) => {
    mkdirSync(join(repo, "shim"));
    writeFileSync(join(repo, "shim", tool.split(" ")[0] ?? tool), `#!/bin/sh\n${body}\n`, { mode: 0o755 });
    track("bin/tool", "#!/usr/bin/env python3\n");
    const env = { PATH: `${join(repo, "shim")}:${process.env.PATH}` };
    for (const entry of [{}, { script: ENTRY }, { script: ENTRY, args: ["--staged"] }]) {
        expect(run({ ...entry, env }).status).toBe(2);
    }
});

test("exits 2 where git cannot read a blob it searches", () => {
    const missing = git(["hash-object", "--stdin"], "never written\n");
    git(["update-index", "--add", "--cacheinfo", `100644,${missing},data/gone.bin`]);
    const { status, stderr } = run();
    expect(status).toBe(2);
    expect(stderr).toContain("data/gone.bin");
});

// A caller's tracing writes to stderr, where the search takes any word for a failed read.
test("passes a tree with no Python under a caller's Git tracing", () => {
    expect(run({ env: { GIT_TRACE: "1", GIT_TRACE_SETUP: "1", GIT_TRACE2: "1" } }).status).toBe(0);
    // The global configuration names a target of trace2 with no variable set.
    writeFileSync(join(repo, "host"), "[trace2]\n\tnormalTarget = 1\n\teventTarget = 1\n\tperfTarget = 1\n");
    expect(run({ env: { GIT_CONFIG_GLOBAL: join(repo, "host") } }).status).toBe(0);
});

// Under `submodule.recurse` the search enters a submodule's index, whose paths this index does not hold.
test("reads this repository's index alone under a caller's submodule.recurse", () => {
    git(["init", "-q", "sub"]);
    const blob = git(["-C", "sub", "hash-object", "-w", "--stdin"], "#!/usr/bin/env python3\n");
    git(["-C", "sub", "update-index", "--add", "--cacheinfo", `100644,${blob},bin/tool`]);
    git(["update-index", "--add", "--cacheinfo", `160000,${blob},sub`]);
    track(".gitmodules", `[submodule "sub"]\n\tpath = sub\n\turl = ./sub\n`);
    git(["config", "submodule.sub.url", "./sub"]);
    git(["config", "submodule.recurse", "true"]);
    expect(run()).toEqual({ status: 0, stderr: "" });
});

// A replace ref is local: CI reads the blob the index names, and so must the hook.
test("refuses a first line that a replace ref hides", () => {
    track("bin/tool", "#!/usr/bin/env python3\n");
    git(["replace", git(["rev-parse", ":bin/tool"]), git(["rev-parse", ":kept.ts"])]);
    expectRefused("bin/tool\n");
});

// Git reads a relative GIT_INDEX_FILE from the root, as it exports one to a hook.
test("scans the caller's whole index from a subdirectory, under a relative GIT_DIR and GIT_WORK_TREE too", () => {
    mkdirSync(join(repo, "sub"));
    copyFileSync(join(repo, ".git", "index"), join(repo, ".git", "clean-index"));
    track("tools/gen.py");
    expectRefused("tools/gen.py\n", { cwd: join(repo, "sub") });
    const caller = { cwd: join(repo, "sub"), env: { GIT_DIR: "../.git", GIT_WORK_TREE: ".." } };
    expectRefused("tools/gen.py\n", caller);
    const clean = { ...caller, env: { ...caller.env, GIT_INDEX_FILE: ".git/clean-index" } };
    expect(run(clean)).toEqual({ status: 0, stderr: "" });
    // The other way round: a clean index and a relative one that holds the file. A guard that reads the relative
    // name from the caller's directory reads no index there and passes.
    copyFileSync(join(repo, ".git", "index"), join(repo, ".git", "dirty-index"));
    copyFileSync(join(repo, ".git", "clean-index"), join(repo, ".git", "index"));
    expectRefused("tools/gen.py\n", { cwd: join(repo, "sub"), env: { GIT_INDEX_FILE: ".git/dirty-index" } });
    expectRefused("tools/gen.py\n", { ...caller, env: { ...caller.env, GIT_INDEX_FILE: ".git/dirty-index" } });
});

// Under a UTF-8 locale `grep` takes a name with a byte outside UTF-8 for binary
// data and prints no record of it.
test("refuses a name that holds a byte outside UTF-8, under a UTF-8 locale", () => {
    track(Buffer.concat([Buffer.from("src/caf"), Buffer.from([0xe9]), Buffer.from(".py")]));
    expectRefused("src/caf\uFFFD.py\n", { env: { LC_ALL: "C.UTF-8" } });
});

// A report of bare names reads such a name as two lines, and a name that is a
// newline alone as no line: the verdict is then that the tree holds no Python.
test("refuses a name that holds a newline, on one line of the report", () => {
    track("\n", "#!/usr/bin/env python3\n");
    expectRefused("\\n\n");
    track("tools/a\nb.py");
    expectRefused("tools/a\\nb.py\n");
});

// A colored file name is no path: the first-line read of it fails.
test("refuses in plain words under forced Git colors", () => {
    git(["config", "color.ui", "always"]);
    git(["config", "color.grep.filename", "magenta"]);
    track("bin/tool", "#!/usr/bin/env python3\n");
    expectRefused("bin/tool\n");
});

test("a caller's GIT_INDEX_FILE reaches neither the fixture nor the guard", () => {
    const sentinel = join(repo, "sentinel-index");
    copyFileSync(join(repo, ".git", "index"), sentinel);
    const before = readFileSync(sentinel);
    const inherited = process.env.GIT_INDEX_FILE;
    process.env.GIT_INDEX_FILE = sentinel;
    try {
        track("tools/gen.py");
        expectRefused("tools/gen.py\n");
    } finally {
        if (inherited === undefined) delete process.env.GIT_INDEX_FILE;
        else process.env.GIT_INDEX_FILE = inherited;
    }
    expect(readFileSync(sentinel).equals(before)).toBe(true);
});

for (const args of [[], ["--staged"]]) {
    test(`the gate and hook entry names every offender in the guard's words (${args.join(" ") || "no flag"})`, () => {
        track("tools/gen.py");
        track("stubs/api.pyi");
        track("bin/tool", "#!/usr/bin/env python3\n");
        const direct = run();
        expect(direct.status).toBe(1);
        for (const line of ["tools/gen.py", "stubs/api.pyi", "bin/tool"]) expect(direct.stderr.split("\n")).toContain(line);
        expect(run({ script: ENTRY, args })).toEqual(direct);
    });
}
