import { afterEach, beforeEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const GUARD = join(import.meta.dir, "forbid-python-files.sh");
// The `gates` job and `.githooks/pre-commit` reach the guard through this script.
const ENTRY = join(import.meta.dir, "forbid-comment-markers.sh");
// Split so that the guard does not read a planted spawn in this file as one.
const PY = ["pyth", "on"].join("");

let repo: string;

function git(args: string[], input?: string): string {
    const result = spawnSync("git", args, { cwd: repo, encoding: "utf8", input });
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

function run(script = GUARD, args: string[] = [], cwd = repo): { status: number | null; stderr: string } {
    const result = spawnSync("bash", [script, ...args], { cwd, encoding: "utf8" });
    return { status: result.status, stderr: result.stderr };
}

function expectRefused(named: string): void {
    const { status, stderr } = run();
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
    // A reader that stops after the first line breaks the pipe of a blob larger
    // than a pipe buffer, and under `pipefail` that reads as no match.
    ["a blob larger than a pipe buffer", `#!/usr/bin/env ${PY}3\n${"filler\n".repeat(40_000)}`],
    ["a binary blob", `#!/usr/bin/env ${PY}3\n\0\0archive`],
])("refuses a first line that starts Python with %s", (_form, content) => {
    track("bin/tool", `${content}not a program\n`);
    expectRefused("bin/tool\n");
});

test.each([
    ["src/holder.rs", `    let child = std::process::Command::new("/usr/bin/${PY}3")`],
    ["src/run.ts", `const child = spawnSync("${PY}3", ["-c", "1"]);`],
    ["src/run.mjs", `Bun.spawn(["${PY}", "tool"]);`],
    ["ci/run.sh", `set -e; exec ${PY}3 tool`],
    [".githooks/pre-push", `/usr/bin/${PY}3 tool`],
    [".github/workflows/ci.yml", `      - run: ${PY}3 -m tool`],
    ["packages/x/package.json", `    "gen": "bun x && ${PY} tool"`],
])("refuses a line of %s that starts a Python interpreter", (name, line) => {
    track(name, `first line\n${line}\n`);
    expectRefused(`${name}:2:${line}\n`);
});

test("accepts files that only look close or only mention Python", () => {
    track("happy");
    track("docs/gen.py.md", `Run \`tools/gen.py\`, which starts with:\n\n#!/usr/bin/env ${PY}3\n`);
    track("run.sh", `#!/usr/bin/env bash\n# ${PY}3 is not started here\necho "${PY}3 is absent"\n`);
    track("src/data.rs", `let seen = ["${PY}3", "${PY}3 scripts/migrate"];\nCommand::new("pythonic")\n`);
    track("src/tool.ts", `spawnSync("node", ["${PY}3"]);\nconst match = /x/.exec("${PY}3 tool");\n`);
    track(".github/workflows/ci.yml", `        python-version: "3.12"\n      - name: python tests\n`);
    track("package.json", `{ "keywords": ["python"], "description": "no python here" }\n`);
    track("fixtures/tools.json", `{ "command": "${PY}3 tool" }\n`);
    expect(run()).toEqual({ status: 0, stderr: "" });
});

test("accepts the repository's own tree, where many files mention Python", () => {
    expect(run(GUARD, [], join(import.meta.dir, ".."))).toEqual({ status: 0, stderr: "" });
});

for (const args of [[], ["--staged"]]) {
    test(`the gate and hook entry refuses in the guard's words (${args.join(" ") || "no flag"})`, () => {
        track("tools/gen.py");
        const direct = run();
        expect(direct.status).toBe(1);
        expect(run(ENTRY, args)).toEqual(direct);
    });
}
