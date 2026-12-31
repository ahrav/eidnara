#!/usr/bin/env bun
// The controls of the fault registry, run. For each row of `crates/eval-core/fault-controls.tsv` the named test runs
// twice: plain, and under its control, in which the test puts a benign twin in its fault's place and nothing else
// changes. A plain run has to pass and a control has to fail; a control that passes shows a row whose test does not
// tell its fault from no fault. A run in which no test ran (a filter that matches nothing, a suite that skips itself)
// is neither: it is named. The script prints one line a row and ends at status 1 where a row is not as its `expects`
// field says. A prototype of an outside seat (h433): no job runs it. It builds with Cargo and runs Bun; it writes
// the twins of case files into a directory of its own under the temporary directory and removes it.
//
//   bun scripts/fault-controls.ts [--only <part of an evidence>]

import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const E2E = "packages/e2e-tests/";
const SCRIPTED = "the_case_files_of_a_fault_control_pass_on_the_scripted_provider";
const LIBRARY = "conformance::the_case_files_of_a_fault_control_pass_through_the_library";

type Outcome = "passed" | "failed" | "no test ran";
interface Run {
    outcome: Outcome;
    seconds: number;
}
interface Row {
    evidence: string;
    control: string;
    twin: string;
    expects: string;
}

function rowsOf(path: string): string[][] {
    return readFileSync(join(ROOT, path), "utf8")
        .split("\n")
        .filter((line) => line !== "" && !line.startsWith("#"))
        .map((line) => line.split("\t"));
}

/** One command, with `env` beside the caller's environment, judged by `counts` of its output. */
function run(
    command: string[],
    cwd: string,
    env: Record<string, string>,
    counts: (output: string) => { passed: number; failed: number },
): Run {
    const started = performance.now();
    const [program = "", ...args] = command;
    const ended = spawnSync(program, args, {
        cwd: join(ROOT, cwd),
        env: { ...process.env, ...env },
        encoding: "utf8",
        maxBuffer: 64 * 1024 * 1024,
    });
    const seconds = (performance.now() - started) / 1000;
    const output = `${ended.stdout ?? ""}${ended.stderr ?? ""}`;
    const { passed, failed } = counts(output);
    if (ended.status === 0 && passed > 0 && failed === 0) return { outcome: "passed", seconds };
    if (ended.status !== 0 && failed > 0) return { outcome: "failed", seconds };
    if (ended.status === 0 || /matched 0 tests/.test(output))
        return { outcome: "no test ran", seconds };
    throw new Error(
        `${command.join(" ")} ended at ${ended.status} with no failed test:\n${ended.stderr}`,
    );
}

function libtest(output: string) {
    const sums = [...output.matchAll(/^test result: \w+\. (\d+) passed; (\d+) failed/gm)];
    const sum = (index: 1 | 2) => sums.reduce((total, found) => total + Number(found[index]), 0);
    return { passed: sum(1), failed: sum(2) };
}

function bunTest(output: string) {
    const count = (word: string) =>
        Number(new RegExp(`^\\s*(\\d+) ${word}$`, "m").exec(output)?.[1] ?? 0);
    return { passed: count("pass"), failed: count("fail") };
}

/** The Cargo command of a Rust test: its package, its target and its name, from the evidence's path. */
function cargoTest(path: string, name: string, ignored = false): string[] {
    const [, pkg = "", kind = "", ...rest] = path.split("/");
    const target = (rest[0] ?? "").replace(/\.rs$/, "");
    const module = rest.length > 1 ? `${basename(path, ".rs")}::` : "";
    const select =
        kind === "src"
            ? ["--lib", "--", name]
            : ["--test", target, "--", `${module}${name}`, "--exact"];
    return ["cargo", "test", "--locked", "-p", pkg, ...select, ...(ignored ? ["--ignored"] : [])];
}

/** The case file of `path` with the fault taken out by `edit`, as text. */
function twinOf(path: string, edit: string): string {
    const file = JSON.parse(readFileSync(join(ROOT, path), "utf8")) as {
        steps: Record<string, unknown>[];
    };
    const [verb = "", operand = ""] = [
        edit.slice(0, edit.indexOf(":")),
        edit.slice(edit.indexOf(":") + 1),
    ];
    if (verb === "drop") {
        const dropped = new Set(operand.split(",").map(Number));
        file.steps = file.steps.filter((_, index) => !dropped.has(index));
    } else if (verb === "unset") {
        for (const step of file.steps) {
            for (const request of Object.values(step)) {
                if (typeof request === "object" && request !== null)
                    delete (request as Record<string, unknown>)[operand];
            }
        }
    } else if (verb === "set") {
        const members = operand.slice(0, operand.indexOf("=")).split(".");
        const last = members.pop() ?? "";
        let holder: Record<string, unknown> = file.steps as unknown as Record<string, unknown>;
        for (const member of members) holder = holder[member] as Record<string, unknown>;
        holder[last] = JSON.parse(operand.slice(operand.indexOf("=") + 1));
    } else {
        throw new Error(`${path}: no edit ${edit}`);
    }
    return JSON.stringify(file, null, 2);
}

/** The runs of one row, plain and under its control, on each runner that the registry names for it. */
function runsOf(row: Row, registered: string, scratch: string): { plain: Run[]; control: Run[] } {
    const [path = "", ...rest] = row.evidence.split("::");
    const named = rest.join("::");
    if (path.endsWith(".json")) {
        const dirs = ["plain", "control"].map((mode) =>
            join(scratch, basename(path, ".json"), mode),
        );
        for (const dir of dirs) mkdirSync(dir, { recursive: true });
        const [plain = "", control = ""] = dirs;
        writeFileSync(join(plain, basename(path)), readFileSync(join(ROOT, path)));
        writeFileSync(join(control, basename(path)), twinOf(path, row.control));
        const scripted = cargoTest(
            "crates/portable-conformance/tests/fault_controls.rs",
            SCRIPTED,
            true,
        );
        const library = cargoTest("crates/daemon/tests/portable_gateway.rs", LIBRARY, true);
        const commands = registered === "scripted+build" ? [scripted, library] : [scripted];
        const on = (dir: string) =>
            commands.map((command) =>
                run(command, ".", { EIDNARA_FAULT_CONTROL_CASES: dir }, libtest),
            );
        return { plain: on(plain), control: on(control) };
    }
    const under = (control: string) => {
        const env = { EIDNARA_FAULT_CONTROL: control };
        if (path.endsWith(".rs"))
            return [run(cargoTest(path, named.replace(/#.*$/, "")), ".", env, libtest)];
        const title = named.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        const file = path.slice(E2E.length);
        return [
            run(
                ["bun", "test", file, "-t", `(^| )${title}$`, "--timeout", "600000"],
                E2E,
                env,
                bunTest,
            ),
        ];
    };
    return { plain: under(""), control: under(row.control) };
}

const only = process.argv.includes("--only")
    ? (process.argv[process.argv.indexOf("--only") + 1] ?? "")
    : "";
const runsBy = new Map(
    rowsOf("crates/eval-core/fault-cases.tsv").map((fields) => [fields[1] ?? "", fields[2] ?? ""]),
);
const scratch = mkdtempSync(join(tmpdir(), "fault-controls-"));
const faults: string[] = [];
try {
    for (const [evidence = "", control = "", twin = "", expects = ""] of rowsOf(
        "crates/eval-core/fault-controls.tsv",
    )) {
        if (!evidence.includes(only)) continue;
        const registered = runsBy.get(evidence);
        if (registered === undefined) {
            faults.push(`${evidence}: the registry has no such row`);
            continue;
        }
        const { plain, control: controlled } = runsOf(
            { evidence, control, twin, expects },
            registered,
            scratch,
        );
        const words = (runs: Run[]) =>
            runs.map(({ outcome, seconds }) => `${outcome} ${seconds.toFixed(1)}s`).join(", ");
        const tells = controlled.every(({ outcome }) => outcome === "failed");
        const blind = controlled.some(({ outcome }) => outcome === "passed");
        const verdict = tells
            ? "tells its fault"
            : blind
              ? "does not tell its fault from no fault"
              : "no test ran";
        console.log(
            [
                evidence,
                `control ${control}`,
                `plain: ${words(plain)}`,
                `control: ${words(controlled)}`,
                verdict,
            ].join("\t"),
        );
        if (plain.some(({ outcome }) => outcome !== "passed"))
            faults.push(`${evidence}: its plain run did not pass`);
        if (!tells && !blind) faults.push(`${evidence}: no test ran under its control`);
        if (tells && expects !== "fails")
            faults.push(`${evidence}: its control fails, and the row reads ${expects}`);
        if (blind && expects === "fails") faults.push(`${evidence}: its control passes: ${twin}`);
    }
} finally {
    rmSync(scratch, { recursive: true, force: true });
}
for (const fault of faults) console.error(fault);
process.exit(faults.length === 0 ? 0 : 1);
