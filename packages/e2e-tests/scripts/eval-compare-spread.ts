/**
 * `eval:compare:spread`: several runs of one comparison beside each other. Each is scored by itself, a bound is met or not
 * met only where every run says so, and a table says how far two runs of one arm differ.
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { isDeepStrictEqual, parseArgs } from "node:util";
import { ORDERS, type RecordHead, type RecordRow } from "../src/ab-eval/compare";
import { readJsonl } from "../src/ab-eval/results";
import { EVAL_RUNNER } from "../src/rust-runner/daemon-examples";
import { buildDaemonExample } from "../src/rust-runner/hermetic-host";

const USAGE =
    "eval:compare:spread --runs DIR,DIR[,DIR] --labels FILE --thresholds FILE --out FILE: the directories are what `eval:compare` left for one workflow, harness files, inputs and build, one of them as written and one with `--order turned`. It scores each run, writes a table of the bounds and one of the arms to FILE, and ends with 1 where two runs are not of one comparison or are one run.";

const SECTIONS = ["quality", "cost"] as const;

interface Tokens {
    tokens_in: number;
    tokens_out: number;
    lower_bound: boolean;
}

interface Arm {
    harness: string;
    age: string;
    means: string;
    correctness: { numerator: number };
    cannot_tell_in_time: number;
    stale_answers: { numerator: number };
    cannot_tell: number;
    missed_evidence: { numerator: number };
    unseen_inputs: number;
    background_inputs: number;
    leftover_inputs: number;
    latency: { percentiles: { p: number; value: number; bound: string }[] };
    calls: { model_calls: number; tool_calls: number };
    duplicate_actions: number;
    repeated_actions: number;
    tokens: Tokens;
    upkeep_tokens: Tokens | null;
    history_upkeep: (Tokens & { estimated: boolean }) | null;
    index_upkeep: "none" | { log?: { bytes: number }; index?: { size?: number } };
}

/** One run: the order in which it was lived and its end, whether all of its checkout was in a commit, its scores, and by the arm's name how each task ended: its answer and what stopped it. */
export interface ScoredRun {
    order: string;
    end: string;
    isClean: boolean;
    scores: { scores: Arm[]; verdicts: Record<(typeof SECTIONS)[number], Record<string, string>> };
    answers: Record<string, Record<string, string>>;
}

const nameOf = ({ harness, age, means }: Pick<Arm, "harness" | "age" | "means">) =>
    `${harness}, ${age}, ${means}`;

const row = (cells: readonly (string | number)[]) => `| ${cells.join(" | ")} |\n`;
const table = (head: readonly string[], rows: readonly (readonly (string | number)[])[]) =>
    row(head) + row(head.map(() => "---")) + rows.map(row).join("");

/** The word that the runs prove together: their own where it is the same in each, and else that the figure is not measured. */
export const together = (words: readonly string[]): string =>
    words.every((word) => word === words[0]) ? (words[0] as string) : "not_measured";

/** The least and the most that a figure can be, as the scorer judges a bound on it: no most where it knows a least alone. */
type Range = readonly [least: number, most: number | undefined];
type Figure = Range | "none" | "no record" | "not stated";

const exact = (value: number | undefined): Figure =>
    value === undefined ? "not stated" : [value, value];

/** The range of a sum. Of `history`, whose tokens are an estimate, the scorer knows none for certain, and no more than two and a half times as many. */
const summed = (tokens: Tokens, history?: Tokens | null): Figure => {
    const sum = tokens.tokens_in + tokens.tokens_out;
    const about = history ? history.tokens_in + history.tokens_out : 0;
    return [sum - about, tokens.lower_bound ? undefined : sum + Math.ceil(1.5 * about)];
};

const shown = (figure: Figure) => {
    if (typeof figure === "string") return figure;
    const [least, most] = figure;
    if (most === undefined) return `at least ${least}`;
    return least === most ? `${least}` : `${least} to ${most}`;
};

/** The figure of an arm in each run, and how far two runs can lie apart: the most of one from the least of another. */
const figures = (values: readonly Figure[]) => {
    const each = values.map(shown).join(", ");
    if (values.every((value) => value === "none")) return "none";
    const ranges = values.filter((value) => typeof value !== "string");
    const most = ranges.map(([, most]) => most).filter((most) => most !== undefined);
    if (most.length < values.length) return `${each} (apart not known)`;
    const apart = Math.max(
        ...most.flatMap((high, i) => ranges.flatMap(([low], j) => (i === j ? [] : [high - low]))),
    );
    const isExact = ranges.every(([least, most]) => least === most);
    return `${each} (apart ${isExact ? "" : "at most "}${apart})`;
};

/** The two tables over `runs`. It repeats no answer and no value of a label. */
export function spreadText(runs: readonly ScoredRun[]): string {
    const [first] = runs as readonly [ScoredRun];
    const lived = runs.map(({ order, end, isClean }, i) => {
        const unclean = isClean ? "" : "; its checkout held changes that no commit tells";
        return `- run ${i + 1}: ${order}; its end: ${end}${unclean}`;
    });
    const bounds = SECTIONS.flatMap((section) =>
        Object.keys(first.scores.verdicts[section]).map((key) => {
            const words = runs.map(({ scores }) => scores.verdicts[section][key] as string);
            return [section, key, ...words, together(words)];
        }),
    );
    // An arm that broke off in one run stands here by its record in another.
    const named = new Set(runs.flatMap(({ scores }) => scores.scores.map(nameOf)));
    const arms = [...named].map((name) => {
        const same = runs.map(({ scores }) => scores.scores.find((at) => nameOf(at) === name));
        const over = (figure: (at: Arm) => Figure) =>
            figures(same.map((at) => (at ? figure(at) : "no record")));
        const answers = runs.map((run) => run.answers[name]).filter((at) => at !== undefined);
        const tasks = Object.keys(answers[0] ?? {});
        const other = tasks.filter((task) => answers.some((at) => at[task] !== answers[0]?.[task]));
        return [
            name,
            over(({ correctness: { numerator }, cannot_tell_in_time: untold }) => [
                numerator,
                numerator + untold,
            ]),
            answers.length < runs.length ? "not known" : `${other.length} of ${tasks.length}`,
            over(({ stale_answers: { numerator }, cannot_tell: untold }) => [
                numerator,
                numerator + untold,
            ]),
            over(({ missed_evidence: { numerator }, ...of }) => [
                numerator - of.unseen_inputs - of.leftover_inputs,
                numerator + of.background_inputs,
            ]),
            over(({ latency }) => {
                const median = latency.percentiles.find(({ p }) => p === 50);
                return median?.bound === "lower" ? [median.value, undefined] : exact(median?.value);
            }),
            over(({ calls }) => exact(calls.model_calls + calls.tool_calls)),
            over(({ duplicate_actions }) => exact(duplicate_actions)),
            over(({ repeated_actions }) => exact(repeated_actions)),
            over(({ tokens }) => summed(tokens)),
            over(({ upkeep_tokens: kept, history_upkeep: history }) =>
                kept ? summed(kept, history?.estimated ? history : null) : "none",
            ),
            over(({ index_upkeep: kept }) =>
                kept === "none" ? kept : exact(kept.log?.bytes ?? kept.index?.size),
            ),
        ];
    });
    const numbered = runs.map((_, i) => `run ${i + 1}`);
    const heads = [
        ...["arm", "right answers", "tasks that ended otherwise", "stale answers"],
        ...["missed evidence", "latency p50, ms", "calls", "calls again in a task"],
        ...["calls again in a later task", "tokens", "upkeep tokens", "bytes kept"],
    ];
    return `# Runs of one comparison beside each other

${runs.length} runs, each with the order in which it lived the means of a cell and the tasks side by side:

${lived.join("\n")}

## Bounds

A bound is \`met\` or \`not_met\` for the runs together only where each of them says so. Where they say two things, it is \`not_measured\`.

${table(["section", "bound", ...numbered, "together"], bounds)}
## How far two runs of one arm differ

The figure of each run in turn, and how far two of them lie apart at most. A difference between two arms that is no larger than that can be one of the runs and not of the arms: it stands only where each run shows it, as a bound on it says above. A figure that a run knows as a range or as a least alone stands so, and the distance is the largest that the ranges allow.

Right answers can cancel: an arm that is right on another task in each run has them apart by 0. So the tasks that ended otherwise, with other words or stopped in one run alone, stand beside them, and up to that many can have changed from right to wrong or back.

${table(heads, arms)}`;
}

/** What has to be one in runs that are laid beside each other, and what tells them apart. A cell's means stand in the order in which they were lived. */
function comparisonOf(run: string) {
    const text = readFileSync(join(run, "records/manifest.json"), "utf8");
    const { build, binaries, checkout, fixed, harnesses, workflows, asked, ...own } =
        JSON.parse(text);
    const { order = "not stated", started_at, starts = [] } = own;
    const cells = asked.map((cell: { means: string[] }) => ({
        ...cell,
        means: [...cell.means].sort(),
    }));
    const end: string = starts.at(-1)?.end ?? "not stated";
    const of = { build, binaries, checkout, fixed, harnesses, workflows, cells };
    const isClean: boolean = checkout.clean === true;
    return { order: String(order), started_at: String(started_at), end, isClean, of };
}

/** How each task of a run ended, by arm and task, from its records. */
function answersOf(run: string): ScoredRun["answers"] {
    const names = readdirSync(join(run, "records")).filter((name) => name.endsWith(".jsonl"));
    return Object.fromEntries(
        names.map((name) => {
            const [head, ...rows] = readJsonl(join(run, "records", name)) as [
                RecordHead,
                ...RecordRow[],
            ];
            return [
                nameOf(head),
                Object.fromEntries(
                    rows.map(({ task, answer, censored }) => [
                        task,
                        JSON.stringify([answer, censored]),
                    ]),
                ),
            ];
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
        const again = stated.find((at, i) =>
            stated.slice(0, i).some(({ started_at }) => started_at === at.started_at),
        );
        if (again) throw new Error(`two of the runs are one, started at ${again.started_at}`);
        const lacking = ORDERS.find((of) => !stated.some(({ order }) => order === of));
        if (lacking) throw new Error(`none of the runs was lived in the order ${lacking}`);
        const [step, scratch] = [resolve(await runner()), mkdtempSync(join(tmpdir(), "spread-"))];
        try {
            const scored = runs.map((run, i) => {
                const to = join(scratch, `${i}.json`);
                const given = ["--labels", labels, "--thresholds", thresholds, "--out", to];
                const words = ["compare-score", "--run", join(run, "records"), ...given];
                const { status, stderr } = spawnSync(step, words, { encoding: "utf8" });
                if (status !== 0) throw new Error(`${run}: ${stderr.trim()}`);
                const scores = JSON.parse(readFileSync(to, "utf8"));
                const { order = "", end = "", isClean = false } = stated[i] ?? {};
                return { order, end, isClean, scores, answers: answersOf(run) };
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
