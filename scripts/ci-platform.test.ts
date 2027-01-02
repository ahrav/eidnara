import { afterEach, beforeEach, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Glob } from "bun";
import { PLATFORMS } from "./platform-table";

const ROOT = join(import.meta.dir, "..");
const LIST = "scripts/ci-platform-tests.txt";

type Job = {
    if?: string;
    needs?: string | string[];
    "runs-on"?: string;
    env?: Record<string, string>;
    steps: { run?: string }[];
};
const { jobs } = Bun.YAML.parse(readFileSync(join(ROOT, ".github/workflows/ci.yml"), "utf8")) as {
    jobs: Record<string, Job>;
};

const entries = readFileSync(join(ROOT, LIST), "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "" && !line.startsWith("#"))
    .map((line) => line.split(" "));

test("each line of the list names a test that the repository has", () => {
    const manifest = readFileSync(join(ROOT, "packages/e2e-tests/mode-manifest.json"), "utf8");
    const sources = [...new Glob("crates/*/tests/*.rs").scanSync(ROOT)];
    const sourceOf = (name = "") => sources.find((path) => path.endsWith(`/tests/${name}.rs`));
    const ring = readFileSync(join(ROOT, "crates/shm-transport/tests/ring.rs"), "utf8");
    const installed = ["crates/daemon/tests/lifecycle_cli.rs", "crates/host-runtime/tests/harness_closure.rs"]
        .map((path) => readFileSync(join(ROOT, path), "utf8"))
        .join("\n");
    const has: Record<string, (name: string) => boolean> = {
        test: (name) => sourceOf(name) !== undefined,
        crate: (name) => existsSync(join(ROOT, "crates", name, "Cargo.toml")),
        repeated: (name) => ring.includes(`fn ${name}(`),
        installed: (name) => installed.includes(`fn ${name}(`),
        "end-to-end": (name) => manifest.includes(`"${name}"`),
    };
    for (const kind of Object.keys(has)) expect(entries.map(([listed]) => listed)).toContain(kind);
    const only = entries.filter(([kind]) => kind === "only");
    const others = entries.filter(([kind]) => kind !== "only");
    expect(others.filter(([kind = "", name = "", ...rest]) => rest.length > 0 || !has[kind]?.(name))).toEqual([]);
    const listed = others.filter(([kind]) => kind === "test").map(([, name]) => sourceOf(name) ?? "");
    const text = listed.map((path) => readFileSync(join(ROOT, path), "utf8")).join("\n");
    const targets = PLATFORMS.map((row) => row.target);
    for (const [, target = "", name, ...reason] of only) {
        expect(targets).toContain(target);
        expect(text).toContain(`fn ${name}(`);
        expect(reason).not.toEqual([]);
    }
    expect(new Set(entries.map((entry) => entry.join(" "))).size).toBe(entries.length);
});

test("the ARM64 jobs run every part for each change that starts the native addon job, and a landing's verdict counts them", () => {
    const names = Object.keys(jobs).filter((name) => jobs[name]?.["runs-on"] === "ubuntu-24.04-arm");
    for (const name of names) {
        // `gated` takes the tests out of pull requests whose tests ran elsewhere, and on x64 alone.
        expect(jobs[name]?.if, name).toBe(jobs["native-addon"]?.if);
        expect(jobs[name]?.if, name).not.toContain("gated");
        expect(jobs[name]?.steps.map((step) => step.run), name).toContain("scripts/ci-platform.sh $PARTS");
        expect(jobs["landing-verdict"]?.needs).toContain(name);
    }
    const parts = readFileSync(join(ROOT, "scripts/ci-platform.sh"), "utf8").match(/^PARTS=\((.+)\)$/m)?.[1];
    expect(names.map((name) => jobs[name]?.env?.PARTS).join(" ")).toBe(parts ?? "");
});

let dir: string;

beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "eidnara-ci-platform-"));
    mkdirSync(join(dir, "scripts"));
    mkdirSync(join(dir, "bin"));
    cpSync(join(ROOT, "release"), join(dir, "release"), { recursive: true });
    for (const script of ["ci-platform.sh", "platform-table.ts"]) cpSync(join(ROOT, "scripts", script), join(dir, "scripts", script));
    writeFileSync(join(dir, LIST), "test one\ntest two\n");
});

afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** Runs the script in a tree of its own, where each of `commands` takes the place of a program. */
function run(commands: Record<string, string>, ...parts: string[]) {
    for (const [name, body] of Object.entries(commands)) {
        writeFileSync(join(dir, "bin", name), `#!/usr/bin/env bash\n${body}\n`);
        chmodSync(join(dir, "bin", name), 0o755);
    }
    const summary = join(dir, "summary.md");
    const result = spawnSync(join(dir, "scripts/ci-platform.sh"), parts, {
        encoding: "utf8",
        env: { ...process.env, PATH: `${join(dir, "bin")}:${process.env.PATH}`, GITHUB_STEP_SUMMARY: summary },
    });
    return { ...result, summary: existsSync(summary) ? readFileSync(summary, "utf8") : "" };
}

/** A `cargo` whose targets `one` and `two` hold so many tests each, and whose run of them ends with `status`. */
const cargo = (one: number, two: number, status = 0) => {
    const match = { "filter-match": { status: "matches" } };
    const cases = (count: number) => Object.fromEntries(Array.from({ length: count }, (_, index) => [`t${index}`, match]));
    const suites = {
        "a::one": { "binary-id": "a::one", testcases: cases(one) },
        "a::two": { "binary-id": "a::two", testcases: cases(two) },
    };
    return `case "$1 $2" in
"nextest list") echo '${JSON.stringify({ "rust-suites": suites })}' ;;
"nextest run") echo "ran $*"; exit ${status} ;;
esac`;
};

test("a listed target that is compiled to no test on this platform fails its part", () => {
    expect(run({ cargo: cargo(3, 1) }, "tests").status).toBe(0);
    const { status, stderr, summary } = run({ cargo: cargo(3, 0) }, "tests");
    expect(status).toBe(1);
    expect(stderr).toContain("no test on this platform: a::two");
    expect(summary).toContain("| tests | failed |");
});

test("a failed test fails its part", () => {
    expect(run({ cargo: cargo(1, 1, 100) }, "tests").status).toBe(1);
});

test("one failed run of a repeated test fails its part, though nextest ends with the status of the last run", () => {
    writeFileSync(join(dir, LIST), "repeated t0\n");
    const nextest = `case " $* " in *" --stress-count "*" --fail-fast "*) exit 100 ;; esac`;
    expect(run({ cargo: nextest }, "repeated").status).toBe(1);
    expect(run({ cargo: "" }, "repeated").status).toBe(0);
});

test("a test that the list keeps to another platform is left out, and the summary names it with the reason", () => {
    const here = PLATFORMS.find((row) => row.cpu === process.arch)?.target;
    writeFileSync(join(dir, LIST), `test one\nonly ${here} t1 a reason\nonly linux-z80-gnu t2 it is so\n`);
    const { status, stdout, summary } = run({ cargo: cargo(3, 1) }, "tests");
    expect(status).toBe(0);
    expect(stdout).toContain("--test one -E all() and not test(=t2)\n");
    expect(summary).toContain(`- not run on ${here}: t2: it is so\n`);
    expect(summary).not.toContain("t1");
});

test("a listed test of an installed harness that is not compiled here fails its part", () => {
    const list = (...names: string[]) => writeFileSync(join(dir, LIST), names.map((name) => `installed ${name}\n`).join(""));
    list("t0", "t1");
    expect(run({ cargo: cargo(2, 0) }, "installed").status).toBe(0);
    list("t0", "t1", "t2");
    expect(run({ cargo: cargo(2, 0) }, "installed").status).toBe(1);
});

test("an end-to-end file whose every test skips itself fails its part", () => {
    writeFileSync(join(dir, LIST), "end-to-end tests/a.test.ts\n");
    mkdirSync(join(dir, "packages/e2e-tests"), { recursive: true });
    const bun = (pass: number) => `case "$1" in
test) echo " ${pass} pass"; echo " 3 skip" ;;
run) ;;
*) exec ${process.execPath} "$@" ;;
esac`;
    expect(run({ bun: bun(1), cargo: "" }, "end-to-end").status).toBe(0);
    const { status, stderr } = run({ bun: bun(0), cargo: "" }, "end-to-end");
    expect(status).toBe(1);
    expect(stderr).toContain("no test passed in tests/a.test.ts");
});

test("a failed command fails its part, and the parts behind it run", () => {
    // The first command of the part `tools` fails, and those behind it would pass.
    const bun = `if [ "$1" = install ]; then exit 3; fi\nexec ${process.execPath} "$@"`;
    const { status, stderr, summary } = run({ bun, npm: "", cargo: cargo(1, 1) }, "tools", "tests");
    expect(status).toBe(1);
    expect(stderr).toContain("failed: tools");
    expect(summary).toContain("| tools | failed |");
    expect(summary).toContain("| tests | passed |");
});

test("a machine that the table of platforms does not hold runs no part", () => {
    const table = join(dir, "release/host-release.json");
    const contract = JSON.parse(readFileSync(table, "utf8"));
    for (const row of contract.platforms.supported) row.cpu = "another";
    writeFileSync(table, JSON.stringify(contract));
    const { status, stderr, summary } = run({ cargo: cargo(1, 1) }, "tests");
    expect(status).not.toBe(0);
    expect(stderr).toContain("is no supported platform of Eidnara");
    expect(summary).toBe("");
});
