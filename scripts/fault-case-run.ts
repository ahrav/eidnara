// A prototype of the outside seat h483: the command of one row of the fault registry, and a run of it that says
// whether the row's evidence ran. `bun scripts/fault-case-run.ts` lists each row with its commands and starts
// nothing; `bun scripts/fault-case-run.ts <row number or case word>...` runs those rows and ends at 1 where one of
// them failed or did not run: a test that was skipped, ignored or filtered away is no run.
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const REGISTRY = "crates/eval-core/fault-cases.tsv";
// The budget that the step `S0 campaigns` of the job `eval campaign (S0, budgeted)` sets.
const BUDGET_MS = "1800000";
const SCRIPTED = ["portable-conformance", "scripted", "every_case_file_passes_on_the_scripted_provider_and_none_goes_unserved"];
const BUILD = ["daemon", "portable_build", "every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve"];
const BUILD_REPORT = "target/tmp/portable-build-report.json";

export type Row = { number: number; word: string; evidence: string; runs: string; gap: string; closes: string };

/** One command of a row, and what its output has to show for the row to have run. */
export type Step = {
    cwd: string;
    env: Record<string, string>;
    command: string[];
    /** The Rust test function or the TypeScript title that the output has to report as passed. */
    passes: { cargo: string } | { bun: string };
    /** The probe that the isolation target's record has to report, or the case file that the build's report has to pass. */
    record?: { probe: string } | { fixture: string };
};

export function rowsOf(text: string): Row[] {
    const lines = text.split("\n").filter((line) => line !== "" && !line.startsWith("#"));
    return lines.map((line, index) => {
        const [word = "", evidence = "", runs = "", , gap = "", closes = ""] = line.split("\t");
        return { number: index + 1, word, evidence, runs, gap, closes };
    });
}

function cargoTest(pkg: string, target: string[], name: string, more: string[] = []): string[] {
    return ["cargo", "test", "--locked", "-p", pkg, ...target, name, ...more];
}

/**
 * The steps of a row, in order, or the reason for which it has none. `packageOf` names the package of a directory
 * under `crates/`, and `recordDir` is a directory of the caller's for the isolation target's records.
 */
export function stepsOf(row: Row, packageOf: (dir: string) => string, recordDir: string): Step[] | string {
    const { evidence, runs } = row;
    if (evidence === "-") return `the row names no evidence: ${row.gap}`;
    const rust = /^crates\/([^/]+)\/(tests|src)\/([^:]+)\.rs::(\w+)(?:#(.+))?$/.exec(evidence);
    if (rust !== null) {
        const [, dir = "", kind, file = "", name = "", probe] = rust;
        const target = kind === "src" ? ["--lib"] : ["--test", file.split("/")[0] ?? file];
        const budgeted = runs === "budget";
        const env: Record<string, string> = {};
        if (budgeted) env.EIDNARA_EVAL_S0_BUDGET_MS = BUDGET_MS;
        if (probe !== undefined) env.PORTABLE_ISOLATION_RECORD = recordDir;
        const command = cargoTest(packageOf(dir), target, name, budgeted ? ["--", "--ignored"] : []);
        const record = probe === undefined ? {} : { record: { probe } };
        return [{ cwd: ".", env, command, passes: { cargo: name }, ...record }];
    }
    const fixture = /^crates\/portable-conformance\/fixtures\/([^/]+\.json)$/.exec(evidence);
    if (fixture !== null) {
        const step = ([pkg = "", test = "", name = ""]: string[]): Step => ({
            cwd: ".",
            env: {},
            command: cargoTest(pkg, ["--test", test], name),
            passes: { cargo: name },
        });
        if (runs !== "scripted+build") return [step(SCRIPTED)];
        return [step(SCRIPTED), { ...step(BUILD), record: { fixture: evidence } }];
    }
    const title = /^((?:packages\/[^/]+\/)?)([^:]+\.test\.ts)::(.+)$/.exec(evidence);
    if (title !== null) {
        const [, pkg = "", file = "", name = ""] = title;
        const pattern = name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        // Under this switch a file that has the block for it fails where a prerequisite is missing.
        const env = { EIDNARA_E2E_REQUIRE_PI: "1" };
        const command = ["bun", "test", "--timeout", "600000", file, "-t", pattern];
        return [{ cwd: pkg === "" ? "." : pkg.slice(0, -1), env, command, passes: { bun: name } }];
    }
    return "the prototype knows no command for this kind of evidence";
}

/** What kept the named Rust test from passing in `cargo test`'s output, or `null` where it passed. */
export function cargoFault(output: string, name: string): string | null {
    const lines = output.split("\n");
    const line = (end: string) => new RegExp(`^test (?:\\w+::)*${name} \\.\\.\\. ${end}`);
    const ignored = lines.find((text) => line("ignored").test(text));
    if (ignored !== undefined) return `the test was ignored${ignored.split("... ignored")[1] ?? ""}`;
    if (lines.some((text) => line("ok$").test(text))) return null;
    return lines.some((text) => line("").test(text)) ? "the test did not pass" : "no test of that name ran";
}

/** What kept the titled TypeScript test from passing in `bun test`'s output, or `null` where it passed. */
export function bunFault(output: string, title: string): string | null {
    const reported = (mark: string) =>
        output.split("\n").some((text) => {
            if (!text.startsWith(`(${mark}) `)) return false;
            const named = text.slice(mark.length + 3).replace(/ \[[\d.]+ms\]$/, "");
            return named === title || named.endsWith(` > ${title}`);
        });
    if (reported("pass")) return null;
    return reported("skip") ? "the test was skipped" : "no test of that title passed";
}

function read(path: string): string {
    return readFileSync(join(ROOT, path), "utf8");
}

/** What the record behind a step lacks of the row's probe or case file, or `null`; `said` gets what it holds. */
function recordFault(step: Step, recordDir: string, said: (text: string) => void): string | null {
    if (step.record === undefined) return null;
    if ("probe" in step.record) {
        const { probe } = step.record;
        const found = ["fixture", "build"]
            .map((daemon) => join(recordDir, `case-${probe.split(".")[0]}-${daemon}.json`))
            .find((path) => existsSync(path));
        if (found === undefined) return "the isolation target left no record of the probe's case";
        const record = JSON.parse(readFileSync(found, "utf8")) as { daemon: string; probes: Record<string, unknown> };
        const report = record.probes[probe];
        if (report === undefined) return `the case's record names no probe ${probe}`;
        const text = `probe ${probe} reported ${JSON.stringify(report)} on the ${record.daemon} daemon`;
        if (typeof report === "object" && report !== null && "not_run" in report) return text;
        said(text);
        return null;
    }
    const { name } = JSON.parse(read(step.record.fixture)) as { name: string };
    const report = JSON.parse(read(BUILD_REPORT)) as { cases: { name: string; result: unknown }[] };
    const result = report.cases.find((listed) => listed.name === name)?.result;
    const text = `the build's report reads ${JSON.stringify(result ?? null)} for the case of ${step.record.fixture}`;
    if (result !== "pass") return text;
    said(text);
    return null;
}

function packageOf(dir: string): string {
    return /^name = "([^"]+)"/m.exec(read(`crates/${dir}/Cargo.toml`))?.[1] ?? dir;
}

function shown(step: Step): string {
    const word = (text: string) => (/^[\w./:=+-]+$/.test(text) ? text : `'${text.replaceAll("'", "'\\''")}'`);
    const env = Object.entries(step.env).map(([name, value]) => `${name}=${word(value)}`);
    const place = step.cwd === "." ? [] : [`(cd ${step.cwd};`];
    return [...place, ...env, ...step.command.map(word)].join(" ") + (place.length > 0 ? ")" : "");
}

function run(row: Row): boolean {
    const recordDir = mkdtempSync(join(tmpdir(), "fault-case-"));
    try {
        const steps = stepsOf(row, packageOf, recordDir);
        console.log(`row ${row.number} ${row.word} ${row.evidence}`);
        if (typeof steps === "string") {
            console.log(`  not run: ${steps}`);
            return false;
        }
        for (const step of steps) {
            console.log(`  $ ${shown(step)}`);
            const began = performance.now();
            const options = { cwd: join(ROOT, step.cwd), env: { ...process.env, ...step.env } };
            const child = Bun.spawnSync(step.command, { ...options, stdout: "pipe", stderr: "pipe" });
            const output = child.stdout.toString() + child.stderr.toString();
            const seconds = ((performance.now() - began) / 1000).toFixed(1);
            const { passes } = step;
            const fault =
                ("cargo" in passes ? cargoFault(output, passes.cargo) : bunFault(output, passes.bun)) ??
                (child.exitCode === 0 ? null : `the command ended at status ${child.exitCode}`) ??
                recordFault(step, recordDir, (text) => console.log(`  ${text}`));
            if (fault !== null) {
                console.log(`  not run in ${seconds} s: ${fault}\n${output.split("\n").slice(-12).join("\n")}`);
                return false;
            }
            console.log(`  ran in ${seconds} s`);
        }
        return true;
    } finally {
        rmSync(recordDir, { recursive: true, force: true });
    }
}

function main(args: string[]): number {
    const rows = rowsOf(read(REGISTRY));
    if (args.length === 0) {
        for (const row of rows) {
            const steps = stepsOf(row, packageOf, "<a new directory>");
            console.log(`${row.number}\t${row.word}\t${row.runs}\t${row.evidence}`);
            for (const text of typeof steps === "string" ? [`no command: ${steps}`] : steps.map((step) => `$ ${shown(step)}`))
                console.log(`\t${text}`);
        }
        return 0;
    }
    const asked = rows.filter((row) => args.includes(String(row.number)) || args.includes(row.word));
    if (asked.length === 0) {
        console.error(`no row has a number or a case word among: ${args.join(" ")}`);
        return 2;
    }
    const left = asked.filter((row) => !run(row));
    console.log(`${asked.length - left.length} of ${asked.length} rows ran`);
    if (left.length > 0) console.log(`not run: ${left.map((row) => row.number).join(", ")}`);
    return left.length > 0 ? 1 : 0;
}

if (import.meta.main) process.exit(main(Bun.argv.slice(2)));
