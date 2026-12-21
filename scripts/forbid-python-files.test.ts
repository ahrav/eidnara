import { afterEach, beforeEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const GUARD = join(import.meta.dir, "forbid-python-files.sh");
// The `gates` job and `.githooks/pre-commit` reach the guard through this script.
const ENTRY = join(import.meta.dir, "forbid-comment-markers.sh");
// Split so that the guard does not read a planted spawn in this file as one.
const PY = ["pyth", "on"].join("");
const PYPY = ["py", "py3"].join("");

let repo: string;

// A hook or `git rebase --exec` exports GIT_DIR and GIT_INDEX_FILE; with them a
// fixture's `git` would write its planted entries into the caller's index.
function isolated(extra: Record<string, string> = {}): Record<string, string | undefined> {
    return { ...Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("GIT_"))), ...extra };
}

function git(args: string[], input?: string | Buffer): string {
    const result = spawnSync("git", args, { cwd: repo, encoding: "utf8", input, env: isolated() });
    if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${result.stderr}`);
    return result.stdout.trim();
}

// Plants an index entry and no file. The guard reads the index, so a guard that
// walks the working tree passes every planted case, and the test writes no
// Python file, not even to a temporary directory.
function track(name: string, content = "plain text\n"): void {
    const blob = git(["hash-object", "-w", "--stdin"], content);
    git(["update-index", "--add", "--cacheinfo", `100644,${blob},${name}`]);
}

interface Run {
    script?: string;
    args?: string[];
    cwd?: string;
    env?: Record<string, string>;
}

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

test.each(["tools/gen.py", "stubs/api.pyi", "win.pyw", "notebooks/plot.ipynb", "Tools/GEN.PY"])(
    "refuses a tracked file named %s",
    (name) => {
        track(name);
        expectRefused(`${name}\n`);
    },
);

test.each([
    ["env and a version", `#!/usr/bin/env ${PY}3\n`],
    ["a bare interpreter path", "#!/usr/bin/python\n"],
    ["a dotted version and an argument", `#! /usr/local/bin/${PY}3.12 -u\n`],
    ["env with an option", `#!/usr/bin/env -S ${PY}3 -u\n`],
    ["env with an option and its operand", `#!/usr/bin/env -S -u DEBUG ${PY}3\n`],
    ["no path", `#!${PY}\n`],
    ["another interpreter of the language", `#!/usr/bin/env ${PYPY}\n`],
    ["upper case", `#!/USR/BIN/ENV ${PY.toUpperCase()}3\n`],
    // A reader that stops after the first line breaks the pipe of a blob larger
    // than a pipe buffer, and under `pipefail` that reads as no match.
    ["a blob larger than a pipe buffer", `#!/usr/bin/env ${PY}3\n${"filler\n".repeat(40_000)}`],
    ["a binary blob", `#!/usr/bin/env ${PY}3\n\0\0archive`],
    ["a line longer than a pipe buffer", `#!/usr/bin/env ${PY}3 ${"x".repeat(100_000)}\n`],
])("refuses a first line that starts Python with %s", (_form, content) => {
    track("bin/tool", `${content}not a program\n`);
    expectRefused("bin/tool\n");
});

test.each([
    ["src/holder.rs", `    let child = std::process::Command::new("/usr/bin/${PY}3")`],
    ["src/versioned.rs", `    Command::new("${PY}3.12").arg("-c");`],
    ["src/pathed.rs", `    Command::new("/opt/build=v2/bin/${PY}3");`],
    ["src/inline.ts", `/* start */ spawnSync("${PY}3", []);`],
    ["ci/quoted.sh", `sh -c "true; ${PY}3"`],
    ["src/run.ts", `const child = spawnSync("${PY}3", ["-c", "1"]);`],
    ["src/run.mjs", `Bun.spawn(["${PY}", "tool"]);`],
    ["src/run.tsx", `execFileSync('${PY}2', []);`],
    ["src/run.cjs", `execSync("${PY}3 tool");`],
    ["src/run.js", `execFile("${PYPY}", []);`],
    ["ci/run.sh", `set -e; exec ${PY}3 tool`],
    ["ci/sub.sh", `out=$(env ${PY}3.12 -c 1)`],
    ["ci/pipe.sh", `cat list | ${PY}`],
    [".githooks/pre-push", `/usr/bin/${PY}3 tool`],
    [".github/workflows/ci.yml", `      - run: ${PY}3 -m tool`],
    [".github/workflows/quoted.yml", `        run: '${PY}3.12 -m tool'`],
    [".github/workflows/shell.yml", `        shell: ${PY}`],
    ["packages/x/package.json", `    "gen": "bun x && ${PY} tool"`],
    ["package.json", `    "gen": "${PY}3 tool"`],
    // Refused on purpose: a line pattern cannot tell a script from another value.
    ["packages/y/package.json", `  "description": "${PY} tool"`],
])("refuses a line of %s that starts a Python interpreter", (name, line) => {
    track(name, `first line\n${line}\n`);
    expectRefused(`${name}:2:${line}\n`);
});

test("accepts files that only look close or only mention Python", () => {
    track("happy");
    track("docs/gen.py.md", `Run \`tools/gen.py\`, which starts with:\n\n#!/usr/bin/env ${PY}3\n`);
    track("run.sh", `#!/usr/bin/env bash\n# ${PY}3 is not started here\necho "${PY}3 is absent"\n`);
    // First lines that hold the word and start another program, or none.
    track("src/lib.rs", `#![doc = "Bindings that replace the ${PY} ones."]\n`);
    track("bin/wrapped", `#!/opt/${PY}-tools/bin/bash\n`);
    track("bin/node", `#!/usr/bin/env -S node --conditions=${PY}\n`);
    track("bin/assigned", `#!/usr/bin/env -S TOOL=/opt/${PYPY} node\n`);
    track("bin/unset", `#!/usr/bin/env -S -u ${PY}3 node\n`);
    track("src/data.rs", `let seen = ["${PY}3", "${PY}3 scripts/migrate"];\nCommand::new("pythonic")\nCommand::new("${PY}...")\n`);
    track("src/tool.ts", `spawnSync("node", ["${PY}3"]);\nconst match = /x/.exec("${PY}3 tool");\n`);
    // Full-line comments that spell a start, and an assignment that starts nothing.
    track("src/docs.rs", `/// Was: Command::new("${PY}3")\n`);
    track("src/docs.ts", `// spawnSync("${PY}3", [])\n/**\n * execSync("${PY}3 tool")\n */\n/* was spawnSync("${PY}3", []) */\n`);
    track("ci/notes.sh", `# gone; ${PY}3 tool (${PY} too)\n# run: ${PY}3 tool\nTOOL=/usr/bin/${PY}3\n`);
    const workflow = [`python-version: "3.12"`, `- name: "${PY} tests"`, `- name: "Default shell: ${PY}3"`, `# was; ${PY}3 tool`];
    track(".github/workflows/ci.yml", `${workflow.join("\n")}\n`);
    track("package.json", `{ "keywords": ["python"], "description": "no python here" }\n`);
    track("fixtures/tools.json", `{ "command": "${PY}3 tool" }\n`);
    expect(run()).toEqual({ status: 0, stderr: "" });
});

test("accepts the repository's own tree, where many files mention Python", () => {
    expect(run({ cwd: join(import.meta.dir, "..") })).toEqual({ status: 0, stderr: "" });
});

// A `-diff` attribute or a NUL byte makes a source file binary to `git grep`.
test("reads a source file that Git takes for binary", () => {
    track(".gitattributes", "*.rs -diff\n");
    track("src/holder.rs", `fn f() {\n    Command::new("${PY}3");\n}\n`);
    track("src/run.ts", `const nul = "\0";\nspawnSync("${PY}3", []);\n`);
    expectRefused(`src/holder.rs:2:    Command::new("${PY}3");\n`);
    expectRefused(`src/run.ts:2:spawnSync("${PY}3", []);\n`);
});

test.each(["GIT_LITERAL_PATHSPECS", "GIT_GLOB_PATHSPECS", "GIT_NOGLOB_PATHSPECS"])(
    "reads nested files under a caller's %s",
    (variable) => {
        track("src/deep/holder.rs", `fn f() {\n    Command::new("${PY}3");\n}\n`);
        expectRefused("src/deep/holder.rs:2:", { env: { [variable]: "1" } });
    },
);

// CI scans a checkout whose index equals HEAD: nothing is staged there, so a
// guard that reads the staged diff alone passes it.
test("refuses a path that is committed and not staged", () => {
    track("tools/gen.py");
    const identity = ["-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid", "-c", "commit.gpgsign=false"];
    git([...identity, "commit", "-q", "--no-verify", "-m", "fixture"]);
    git(["diff", "--cached", "--quiet"]);
    expectRefused("tools/gen.py\n", { script: ENTRY });
});

test("names every offender of every pass", () => {
    track("tools/gen.py");
    track("stubs/api.pyi");
    track("bin/tool", `#!/usr/bin/env ${PY}3\n`);
    track("ci/run.sh", `first line\nexec ${PY}3 tool\n${PY}3 again\n`);
    const { status, stderr } = run();
    expect(status).toBe(1);
    const named = ["tools/gen.py", "stubs/api.pyi", "bin/tool", `ci/run.sh:2:exec ${PY}3 tool`, `ci/run.sh:3:${PY}3 again`];
    for (const line of named) expect(stderr.split("\n")).toContain(line);
});

// Each tool fails alone, with a status no caller reads as a match, while a
// candidate waits for its first-line read.
test.each([
    ["grep", "exit 3"],
    ["sed", "exit 3"],
    ["tr", "exit 3"],
    ["git grep", `[ "$1" = grep ] && exit 3\nexec ${Bun.which("git")} "$@"`],
])("exits 2 where %s fails, alone and through the entry", (tool, body) => {
    mkdirSync(join(repo, "shim"));
    writeFileSync(join(repo, "shim", tool.split(" ")[0] ?? tool), `#!/bin/sh\n${body}\n`, { mode: 0o755 });
    track("bin/tool", `#!/usr/bin/env ${PY}3\n`);
    const env = { PATH: `${join(repo, "shim")}:${process.env.PATH}` };
    for (const entry of [{}, { script: ENTRY }, { script: ENTRY, args: ["--staged"] }]) {
        expect(run({ ...entry, env }).status).toBe(2);
    }
});

test("exits 2 where git cannot read a blob it searches", () => {
    git(["update-index", "--add", "--cacheinfo", `100644,${"1".repeat(40)},data/gone.bin`]);
    const { status, stderr } = run();
    expect(status).toBe(2);
    expect(stderr).toContain("data/gone.bin");
});

test("scans the whole index from a subdirectory", () => {
    mkdirSync(join(repo, "sub"));
    track("tools/gen.py");
    expectRefused("tools/gen.py\n", { cwd: join(repo, "sub") });
});

// Under a UTF-8 locale `grep` takes a name with a byte outside UTF-8 for binary
// data and prints no record of it.
test("refuses a name that holds a byte outside UTF-8, under a UTF-8 locale", () => {
    const blob = git(["hash-object", "-w", "--stdin"], "plain text\n");
    const name = Buffer.concat([Buffer.from("src/caf"), Buffer.from([0xe9]), Buffer.from(".py")]);
    git(["update-index", "-z", "--index-info"], Buffer.concat([Buffer.from(`100644 ${blob}\t`), name, Buffer.from([0])]));
    expectRefused("src/caf\uFFFD.py\n", { env: { LC_ALL: "C.UTF-8" } });
});

// A colored file name is no path: the first-line read of it fails.
test("refuses in plain words under forced Git colors", () => {
    git(["config", "color.ui", "always"]);
    git(["config", "color.grep.filename", "magenta"]);
    track("bin/tool", `#!/usr/bin/env ${PY}3\n`);
    track("src/holder.rs", `fn f() {\n    Command::new("${PY}3");\n}\n`);
    expectRefused("bin/tool\n");
    expectRefused(`src/holder.rs:2:    Command::new("${PY}3");\n`);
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
    test(`the gate and hook entry refuses in the guard's words (${args.join(" ") || "no flag"})`, () => {
        track("tools/gen.py");
        const direct = run();
        expect(direct.status).toBe(1);
        expect(run({ script: ENTRY, args })).toEqual(direct);
    });
}
