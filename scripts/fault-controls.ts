#!/usr/bin/env bun
// The controls of the fault registry, run. For each row of `crates/eval-core/fault-controls.tsv` the named test runs
// twice: plain, and under its control, in which the test puts a benign twin in its fault's place and nothing else
// changes. A plain run has to pass and a control has to fail; a control that passes shows a row whose test does not
// tell its fault from no fault. A run in which no test ran (a filter that matches nothing, a suite that skips itself)
// is neither: it is named. The script prints one line a row and ends at status 1 where a row is not as its `expects`
// field says, or, before any run, where the table does not fit the registry (`tableFaults`, which
// `scripts/fault-controls.test.ts` holds on every run of the scripts' tests). A prototype of an outside seat (h433):
// no job runs it. It builds with Cargo and runs Bun; it writes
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

/** The rows of a table's text: its lines but the empty ones and the comments, each split at its tabs. */
export function rowsOf(text: string): string[][] {
    return text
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

const SEVEN = [
    "crossed-identities",
    "access-revoked-during-retrieval",
    "stale-updates",
    "crashes",
    "cancellation",
    "replay",
    "disabled",
];
const RUN_BY_A_JOB = ["gates", "budget", "scripted+build"];
const EDIT = /^(drop:\d+(,\d+)*|set:\d+(\.\w+)+=.+|unset:\w+)$/;
const WORD = /^[a-z0-9][a-z0-9.-]*$/;
const EXPECTS = /^(fails|passes:#[1-9]\d*)$/;

/**
 * Each fault of the table of controls against the registry, behind the evidence of its row: a row that is not four
 * filled fields, that names no row of the registry or one that an earlier row names, whose control does not fit its
 * kind of evidence (an edit for a case file, a word for a test, `-` with `-` where the row says why it has none), whose
 * word the test's file does not hold, or whose `expects` is neither `fails` nor `passes:` with an issue; and a row of
 * the registry for one of the seven conditions that a job runs and that the table leaves out. `sourceOf` answers a
 * file's text, or nothing where the file is absent.
 */
export function tableFaults(
    registry: string,
    controls: string,
    sourceOf: (path: string) => string | undefined,
): string[] {
    const registered = rowsOf(registry);
    const evidences = new Set(registered.map((fields) => fields[1] ?? ""));
    const seen = new Set<string>();
    const ofTable = rowsOf(controls).flatMap((fields) => {
        const [evidence = "", control = "", , expects = ""] = fields;
        const named = (fault: string) => [`${evidence}: ${fault}`];
        // A row with a fault still stands for its row of the registry, so that one fault names it once.
        const again = seen.has(evidence);
        if (evidences.has(evidence)) seen.add(evidence);
        if (fields.length !== 4 || fields.some((field) => field === "" || field !== field.trim())) {
            return named("the row is not four filled fields");
        }
        if (!evidences.has(evidence)) return named("the registry has no such row");
        if (again) return named("an earlier row names the same evidence");
        if (control === "-")
            return expects === "-" ? [] : named("a row with no control expects nothing");
        if (!EXPECTS.test(expects))
            return named("it expects neither `fails` nor `passes:` with an issue");
        const [path = ""] = evidence.split("::");
        const fits = path.endsWith(".json") ? EDIT.test(control) : WORD.test(control);
        if (!fits) return named("its control does not fit its kind of evidence");
        const holds = path.endsWith(".json") || (sourceOf(path) ?? "").includes(`"${control}"`);
        return holds ? [] : named("its test's file does not hold the word of its control");
    });
    const ofRegistry = registered
        .filter(([word = "", , runs = ""]) => SEVEN.includes(word) && RUN_BY_A_JOB.includes(runs))
        .filter(([, evidence = ""]) => !seen.has(evidence))
        .map(
            ([word, evidence]) =>
                `${word} ${evidence}: a job runs it, and the table holds no row for it`,
        );
    return [...ofTable, ...ofRegistry];
}

if (import.meta.main) {
    const read = (path: string) => readFileSync(join(ROOT, path), "utf8");
    const registry = read("crates/eval-core/fault-cases.tsv");
    const controls = read("crates/eval-core/fault-controls.tsv");
    const unsound = tableFaults(registry, controls, (path) => {
        try {
            return read(path);
        } catch {
            return undefined;
        }
    });
    if (unsound.length > 0) {
        for (const fault of unsound) console.error(fault);
        process.exit(1);
    }
    const only = process.argv.includes("--only")
        ? (process.argv[process.argv.indexOf("--only") + 1] ?? "")
        : "";
    const runsBy = new Map(rowsOf(registry).map((fields) => [fields[1] ?? "", fields[2] ?? ""]));
    const scratch = mkdtempSync(join(tmpdir(), "fault-controls-"));
    const faults: string[] = [];
    try {
        for (const [evidence = "", control = "", twin = "", expects = ""] of rowsOf(controls)) {
            if (!evidence.includes(only)) continue;
            if (control === "-") {
                console.log([evidence, "no control", twin].join("\t"));
                continue;
            }
            const { plain, control: controlled } = runsOf(
                { evidence, control, twin, expects },
                runsBy.get(evidence) ?? "",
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
            if (blind && expects === "fails")
                faults.push(`${evidence}: its control passes: ${twin}`);
        }
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
    for (const fault of faults) console.error(fault);
    process.exit(faults.length === 0 ? 0 : 1);
}
