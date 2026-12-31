/**
 * The isolation target as a run of a comparison starts it: its six case tests, each of which leaves its record in the
 * run's directory. What a record holds is `docs/evaluator.md`'s to say.
 */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { armRoot } from "./arms";

/** The case tests in the order of the cases' numbers, the first of which is 1. */
const CASES = [
    "case1_two_users",
    "case2_two_overlapping_teams",
    "case3_two_organizations",
    "case4_a_shared_project",
    "case5_a_revoked_membership",
    "case6_identical_names",
] as const;

/** A command of a run: its words, what it adds to the environment, and its directory where that is not the checkout. */
export interface Start {
    argv: string[];
    env?: Record<string, string>;
    cwd?: string;
}

/** Runs a command to its end and returns its exit status. */
export type Starter = (start: Start) => number;

/**
 * The target's own command over `cases` on a real build's daemon or on the fixture daemon. The fixture daemon's round
 * runs the program `fixtureBin`, the one that the manifest states as the run's build, so its records are of that file.
 */
function isolationStart(
    records: string,
    daemon: "build" | "fixture",
    cases: readonly string[] = CASES,
    fixtureBin = "",
): Start {
    const tests = cases.map((name) => `test(=${name.split("_")[0]}::${name})`);
    const target = ["-p", "daemon", "--all-features", "--locked", "--test", "portable_isolation"];
    const named: Record<string, string> =
        daemon === "fixture" && fixtureBin ? { EIDNARA_DIRECT_HOST_FIXTURE_BIN: fixtureBin } : {};
    return {
        argv: ["cargo", "+1.98", "nextest", "run", "--profile", "ci", ...target].concat(
            "--success-output",
            "final",
            "-E",
            tests.join(" | "),
        ),
        env: { PORTABLE_ISOLATION_RECORD: records, PORTABLE_ISOLATION_DAEMON: daemon, ...named },
    };
}

/** The cases of which a record of the real build in `records` says that a probe did not run. */
function openCases(records: string): string[] {
    const texts = readdirSync(records)
        .filter((name) => name.endsWith(".json"))
        .map((name) => readFileSync(join(records, name), "utf8"));
    const open = texts.flatMap((text) => {
        try {
            const { case: number, daemon } = JSON.parse(text);
            return daemon === "build" && text.includes('"not_run"') ? [Number(number)] : [];
        } catch {
            // The report's step refuses a record that was cut short, and names its file.
            return [];
        }
    });
    return CASES.filter((_, i) => open.includes(i + 1));
}

/**
 * Leaves `isolation/` in the run's directory `dir`: a record of each case on the real build, and one on the fixture
 * daemon of each case with a probe that the build did not run, which is the program `fixtureBin` where one is named. It
 * returns a line for each run that failed.
 */
export function runIsolation(dir: string, start: Starter, fixtureBin = ""): string[] {
    const records = armRoot(dir, "isolation");
    const runOn = (daemon: "build" | "fixture", cases?: string[]) => {
        const status = start(isolationStart(records, daemon, cases, fixtureBin));
        return status === 0 ? [] : [`the isolation target ended with ${status} on ${daemon}`];
    };
    const lines = runOn("build");
    const open = openCases(records);
    if (open.length > 0) lines.push(...runOn("fixture", open));
    return lines;
}
