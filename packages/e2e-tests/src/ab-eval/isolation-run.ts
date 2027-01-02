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

/** The target's own command over the six cases on a real build's daemon. */
function isolationStart(records: string): Start {
    const tests = CASES.map((name) => `test(=${name.split("_")[0]}::${name})`);
    const target = ["-p", "daemon", "--all-features", "--locked", "--test", "portable_isolation"];
    return {
        argv: ["cargo", "+1.98", "nextest", "run", "--profile", "ci", ...target].concat(
            "--success-output",
            "final",
            "-E",
            tests.join(" | "),
        ),
        env: { PORTABLE_ISOLATION_RECORD: records, PORTABLE_ISOLATION_DAEMON: "build" },
    };
}

/** A line for the cases that left no record in `records`, and one for each record in which a probe did not run, with the reasons. */
function shortCases(records: string): string[] {
    const names = readdirSync(records).sort();
    const own = CASES.map((_, at) => `case-${at + 1}-build.json`);
    const absent = own.filter((name) => !names.includes(name));
    const lines =
        absent.length > 0 ? [`the isolation set is not whole: no ${absent.join(", ")}`] : [];
    const open = names.flatMap((name) => {
        const text = readFileSync(join(records, name), "utf8");
        const open = text.match(/"[^"]+":\{"not_run":"(\\.|[^"\\])*"\}/g);
        return open ? [`the isolation set is not whole, ${name}: ${open.join(", ")}`] : [];
    });
    return [...lines, ...open];
}

/**
 * Leaves the directory `name` in the run's directory `dir` with a record of each case on the real build. It returns a line
 * where the target `failed`, and one for each case that is `short`: no other record stands for a probe that did not run.
 */
export function runIsolation(dir: string, name: string, start: Starter) {
    const records = armRoot(dir, name);
    const status = start(isolationStart(records));
    const failed = status === 0 ? [] : [`the isolation target ended with ${status}`];
    return { failed, short: shortCases(records) };
}
