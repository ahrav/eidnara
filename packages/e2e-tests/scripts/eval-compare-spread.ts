/**
 * `eval:compare:spread`: several runs of one comparison beside each other. Each is scored by itself, a bound is met or not
 * met only where every run says so, and a table says how far two runs of one arm differ.
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { isDeepStrictEqual, parseArgs } from "node:util";
import type { RecordHead, RecordRow } from "../src/ab-eval/compare";
import { readJsonl } from "../src/ab-eval/results";
import { EVAL_RUNNER } from "../src/rust-runner/daemon-examples";
import { buildDaemonExample } from "../src/rust-runner/hermetic-host";

const USAGE =
    "eval:compare:spread --runs DIR,DIR[,DIR] --labels FILE --thresholds FILE --out FILE: the directories are what `eval:compare` left for one workflow, harness files, inputs and build; one of them is to be lived with `--order turned`. It scores each run, writes a table of the bounds and one of the arms to FILE, and ends with 1 where two runs are not of one comparison.";

const SECTIONS = ["quality", "cost"] as const;

interface Arm {
    harness: string;
    age: string;
    means: string;
    correctness: { numerator: number; denominator: number };
    stale_answers: { numerator: number; denominator: number };
    missed_evidence: { numerator: number; denominator: number };
    latency: { percentiles: { p: number; value: number }[] };
    calls: { model_calls: number; tool_calls: number };
    tokens: { tokens_in: number; tokens_out: number };
    index_upkeep: "none" | { log?: { bytes: number }; index?: { size?: number } };
}

/** One run: the order in which it was lived, its scores, and the answer to each task by the arm's name. */
export interface ScoredRun {
    order: string;
    scores: { scores: Arm[]; verdicts: Record<(typeof SECTIONS)[number], Record<string, string>> };
    answers: Record<string, Record<string, string | null>>;
}

const nameOf = ({ harness, age, means }: Pick<Arm, "harness" | "age" | "means">) =>
    `${harness}, ${age}, ${means}`;

const row = (cells: readonly (string | number)[]) => `| ${cells.join(" | ")} |\n`;
const table = (head: readonly string[], rows: readonly (readonly (string | number)[])[]) =>
    row(head) + row(head.map(() => "---")) + rows.map(row).join("");

/** The word that the runs prove together: their own where it is the same in each, and else that the figure is not measured. */
export const together = (words: readonly string[]): string =>
    words.every((word) => word === words[0]) ? (words[0] as string) : "not_measured";

/** The figure of an arm in each run, and how far the greatest lies from the least. */
const figures = (values: readonly (number | undefined)[]) => {
    const known = values.filter((value) => value !== undefined);
    if (known.length < values.length) return "not stated in each run";
    const apart = Math.max(...known) - Math.min(...known);
    return `${known.join(", ")} (apart ${apart})`;
};

/** The two tables over `runs`. It repeats no answer and no value of a label. */
export function spreadText(runs: readonly ScoredRun[]): string {
    const [first] = runs as readonly [ScoredRun];
    const orders = runs.map(({ order }, i) => `run ${i + 1}: ${order}`).join("; ");
    const bounds = SECTIONS.flatMap((section) =>
        Object.keys(first.scores.verdicts[section]).map((key) => {
            const words = runs.map(({ scores }) => scores.verdicts[section][key] as string);
            return [section, key, ...words, together(words)];
        }),
    );
    const arms = first.scores.scores.map((of) => {
        const same = runs.map(({ scores }) =>
            scores.scores.find((at) => nameOf(at) === nameOf(of)),
        );
        const over = (figure: (at: Arm) => number | undefined) =>
            figures(same.map((at) => at && figure(at)));
        const answers = runs.map((run) => run.answers[nameOf(of)] ?? {});
        const tasks = Object.keys(answers[0] ?? {});
        const other = tasks.filter((task) => answers.some((at) => at[task] !== answers[0]?.[task]));
        return [
            nameOf(of),
            over((at) => at.correctness.numerator),
            `${other.length} of ${tasks.length}`,
            over((at) => at.stale_answers.numerator),
            over((at) => at.missed_evidence.numerator),
            over((at) => at.latency.percentiles.find(({ p }) => p === 50)?.value),
            over((at) => at.calls.model_calls + at.calls.tool_calls),
            over((at) => at.tokens.tokens_in + at.tokens.tokens_out),
            over(({ index_upkeep: kept }) =>
                kept === "none" ? 0 : (kept.log?.bytes ?? kept.index?.size),
            ),
        ];
    });
    const numbered = runs.map((_, i) => `run ${i + 1}`);
    const heads = [
        ...["arm", "right answers", "tasks answered in other words", "stale answers"],
        ...["missed evidence", "latency p50, ms", "calls", "tokens", "bytes kept"],
    ];
    return `# Runs of one comparison beside each other

${runs.length} runs, lived in this order of the means and of the tasks side by side: ${orders}.

## Bounds

A bound is \`met\` or \`not_met\` for the runs together only where each of them says so. Where two say two things, the difference between two runs of one arm is as large as what the bound asks for, and it is \`not_measured\`.

${table(["section", "bound", ...numbered, "together"], bounds)}
## How far two runs of one arm differ

The figure of each run in turn, and how far the greatest lies from the least. A difference between two arms that is no larger than that is none that these runs show.

${table(heads, arms)}`;
}

/** What has to be one in runs that are laid beside each other. A cell's means stand in the order in which they were lived. */
function comparisonOf(run: string): { order: string; of: object } {
    const text = readFileSync(join(run, "records/manifest.json"), "utf8");
    const { build, fixed, harnesses, workflows, asked, order = "not stated" } = JSON.parse(text);
    const cells = asked.map((cell: { means: string[] }) => ({
        ...cell,
        means: [...cell.means].sort(),
    }));
    return { order, of: { build, fixed, harnesses, workflows, cells } };
}

/** The answers of a run by arm and task, from its records. */
function answersOf(run: string): ScoredRun["answers"] {
    const names = readdirSync(join(run, "records")).filter((name) => name.endsWith(".jsonl"));
    return Object.fromEntries(
        names.map((name) => {
            const [head, ...rows] = readJsonl(join(run, "records", name)) as [
                RecordHead,
                ...RecordRow[],
            ];
            return [nameOf(head), Object.fromEntries(rows.map((of) => [of.task, of.answer]))];
        }),
    );
}

/** Runs the script for `argv` with the scorer at `runner` and returns its exit status. */
export async function main(
    argv: readonly string[],
    runner: () => Promise<string> = () => buildDaemonExample(EVAL_RUNNER),
): Promise<number> {
    const text = { type: "string" } as const;
    const options = { runs: text, labels: text, thresholds: text, out: text };
    try {
        const { values } = parseArgs({ args: [...argv], options });
        const { labels, thresholds, out } = values;
        const runs = (values.runs ?? "")
            .split(",")
            .filter(Boolean)
            .map((run) => resolve(run));
        if (!labels || !thresholds || !out || runs.length < 2) throw new Error(USAGE);
        if (existsSync(out)) throw new Error(`${out} stands already`);
        const stated = runs.map(comparisonOf);
        const other = stated.findIndex(({ of }) => !isDeepStrictEqual(of, stated[0]?.of));
        if (other > 0) throw new Error(`${runs[other]} is no run of the comparison of ${runs[0]}`);
        const [step, scratch] = [resolve(await runner()), mkdtempSync(join(tmpdir(), "spread-"))];
        try {
            const scored = runs.map((run, i) => {
                const to = join(scratch, `${i}.json`);
                const given = ["--labels", labels, "--thresholds", thresholds, "--out", to];
                const words = ["compare-score", "--run", join(run, "records"), ...given];
                const { status, stderr } = spawnSync(step, words, { encoding: "utf8" });
                if (status !== 0) throw new Error(`${run}: ${stderr.trim()}`);
                const scores = JSON.parse(readFileSync(to, "utf8"));
                return { order: stated[i]?.order ?? "", scores, answers: answersOf(run) };
            });
            writeFileSync(out, spreadText(scored), { flag: "wx" });
        } finally {
            rmSync(scratch, { recursive: true });
        }
        return 0;
    } catch (error) {
        console.error(`eval:compare:spread: ${(error as Error).message}`);
        return 1;
    }
}

if (import.meta.main) process.exit(await main(process.argv.slice(2)));
