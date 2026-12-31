import { expect, test } from "bun:test";
import { bunFault, cargoFault, type Row, rowsOf, stepsOf } from "./fault-case-run";

// The commands below are the ones the seat typed by hand for these rows on 31 December 2026, each of which ran one
// test; the outputs are lines that `cargo test` 1.98.1 and `bun test` 1.3.14 printed for them on that host.
const row = (evidence: string, runs = "gates", gap = "-"): Row => ({
    number: 1,
    word: "replay",
    evidence,
    runs,
    gap,
    closes: "-",
});
const steps = (evidence: string, runs?: string, gap?: string) =>
    stepsOf(row(evidence, runs, gap), (dir) => (dir === "daemon-dir" ? "daemon" : dir), "/records");
const SCRIPTED = "every_case_file_passes_on_the_scripted_provider_and_none_goes_unserved";
const BUILD = "every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve";

test("a registry's rows are numbered from 1 behind its comments", () => {
    const text = "# a head\ncrashes\ta.rs::b\tgates\tDoes it.\tA gap.\t#1\n\nreplay\t-\tnone\t-\tNo test.\t#2\n";
    expect(rowsOf(text)).toEqual([
        { number: 1, word: "crashes", evidence: "a.rs::b", runs: "gates", gap: "A gap.", closes: "#1" },
        { number: 2, word: "replay", evidence: "-", runs: "none", gap: "No test.", closes: "#2" },
    ]);
});

test("a Rust row runs its function in the target of its file, under the package of its directory", () => {
    const cargo = (...rest: string[]) => ["cargo", "test", "--locked", "-p", ...rest];
    expect(steps("crates/daemon-dir/tests/kernel_read_lifetime.rs::a_page_read")).toEqual([
        { cwd: ".", env: {}, command: cargo("daemon", "--test", "kernel_read_lifetime", "a_page_read"), passes: { cargo: "a_page_read" } },
    ]);
    // A file in a directory of `tests/` is a module of the target that the directory is named for.
    expect(steps("crates/daemon-dir/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.13")).toEqual([
        {
            cwd: ".",
            env: { PORTABLE_ISOLATION_RECORD: "/records" },
            command: cargo("daemon", "--test", "portable_isolation", "case5_a_revoked_membership"),
            passes: { cargo: "case5_a_revoked_membership" },
            record: { probe: "5.13" },
        },
    ]);
    expect(steps("crates/portable-contract/src/client.rs::an_answer_decoded")).toEqual([
        { cwd: ".", env: {}, command: cargo("portable-contract", "--lib", "an_answer_decoded"), passes: { cargo: "an_answer_decoded" } },
    ]);
    expect(steps("crates/daemon-dir/tests/eval_fault.rs::a_lost_reply", "budget")).toEqual([
        {
            cwd: ".",
            env: { EIDNARA_EVAL_S0_BUDGET_MS: "1800000" },
            command: cargo("daemon", "--test", "eval_fault", "a_lost_reply", "--", "--ignored"),
            passes: { cargo: "a_lost_reply" },
        },
    ]);
});

test("a fixture row runs the scripted provider, and the real build where its row names the build", () => {
    const fixture = "crates/portable-conformance/fixtures/denied.json";
    const scripted = {
        cwd: ".",
        env: {},
        command: ["cargo", "test", "--locked", "-p", "portable-conformance", "--test", "scripted", SCRIPTED],
        passes: { cargo: SCRIPTED },
    };
    const build = {
        cwd: ".",
        env: {},
        command: ["cargo", "test", "--locked", "-p", "daemon", "--test", "portable_build", BUILD],
        passes: { cargo: BUILD },
        record: { fixture },
    };
    expect(steps(fixture, "scripted")).toEqual([scripted]);
    expect(steps(fixture, "scripted+build")).toEqual([scripted, build]);
});

test("a TypeScript row runs its title as a literal, in its package, under the switch that fails a skip", () => {
    expect(steps("packages/e2e-tests/tests/a.test.ts::holds (once), and stops.")).toEqual([
        {
            cwd: "packages/e2e-tests",
            env: { EIDNARA_E2E_REQUIRE_PI: "1" },
            command: ["bun", "test", "--timeout", "600000", "tests/a.test.ts", "-t", "holds \\(once\\), and stops\\."],
            passes: { bun: "holds (once), and stops." },
        },
    ]);
    expect(steps("scripts/a.test.ts::a title")).toMatchObject([{ cwd: ".", passes: { bun: "a title" } }]);
});

test("a row with no evidence, or of an unknown kind, has no command and says why", () => {
    expect(steps("-", "none", "No test replays a turn.")).toBe("the row names no evidence: No test replays a turn.");
    expect(steps("docs/evaluator.md")).toBe("the prototype knows no command for this kind of evidence");
});

test("a Rust test ran where its own line reads ok, and not where it was ignored, filtered away or failed", () => {
    const name = "an_answer_behind_a_cancel_is_dropped";
    const result = (counts: string) => `\ntest result: ok. ${counts}; 0 measured; 36 filtered out; finished in 0.00s\n`;
    expect(cargoFault(`running 1 test\ntest ${name} ... ok\n${result("1 passed; 0 failed; 0 ignored")}`, name)).toBeNull();
    expect(cargoFault(`running 1 test\ntest case5::${name} ... ok\n`, name)).toBeNull();
    const reason = "S0 runs under an explicit budget: set EIDNARA_EVAL_S0_BUDGET_MS and run with --ignored";
    const ignored = `running 1 test\ntest ${name} ... ignored, ${reason}\n${result("0 passed; 0 failed; 1 ignored")}`;
    expect(cargoFault(ignored, name)).toBe(`the test was ignored, ${reason}`);
    expect(cargoFault(`running 0 tests\n${result("0 passed; 0 failed; 0 ignored")}`, name)).toBe("no test of that name ran");
    // Another test whose name ends with this one is not this one.
    expect(cargoFault(`running 1 test\ntest late_${name} ... ok\n`, name)).toBe("no test of that name ran");
    expect(cargoFault(`running 1 test\ntest ${name} ... FAILED\n`, name)).toBe("the test did not pass");
});

test("a TypeScript test ran where its own line reads pass, and not where it was skipped at status 0", () => {
    const title = "gives the next session the last statement where the daemon ran throughout";
    const suite = "a Pi session whose daemon ends and comes back";
    const skipped = `tests/daemon-restart-pi.test.ts:\n(skip) ${suite} > ${title}\n\n 0 pass\n 5 skip\n 0 fail\n`;
    expect(bunFault(skipped, title)).toBe("the test was skipped");
    expect(bunFault(`(pass) ${suite} > ${title} [4224.88ms]\n\n 1 pass\n`, title)).toBeNull();
    expect(bunFault(`(pass) ${title}\n`, title)).toBeNull();
    expect(bunFault(`(pass) ${suite} > ${title}, twice [3.10ms]\n 1 pass\n`, title)).toBe("no test of that title passed");
    expect(bunFault(" 0 pass\n 0 fail\n", title)).toBe("no test of that title passed");
});
