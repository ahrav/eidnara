/**
 * Lays the scores of several runs of one comparison side by side: for each figure of each arm the least, the median and
 * the greatest, how many runs differ from the first, and how many values there are. Seat h334 (explore, system).
 *
 * Run: bun outside-h334/spread-table.ts [--tsv] <run dir> [<run dir> ...]
 * A run's directory holds `scores.json` as `eval_runner compare-score` wrote it.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";

export type Figures = Record<string, number | string>;

const isFigures = (arm: Figures | undefined): arm is Figures => arm !== undefined;

/** The figures of one arm's entry of the scores, each by a name. */
export function figuresOf(entry: any): Figures {
    const share = ({ numerator, denominator }: any) => `${numerator}/${denominator}`;
    const stages = (counts: any) =>
        Object.entries(counts)
            .filter(([, count]) => count !== 0)
            .map(([stage, count]) => `${stage} ${count}`)
            .join(", ") || "none";
    const percentile = (p: number) => entry.latency.percentiles.find((of: any) => of.p === p)?.value;
    const figures: Figures = {
        correctness: share(entry.correctness),
        missed_evidence: share(entry.missed_evidence),
        unseen_inputs: entry.unseen_inputs,
        stale_answers: share(entry.stale_answers),
        duplicate_actions: entry.duplicate_actions,
        lost: stages(entry.lost),
        replaced_entered: stages(entry.replaced_entered),
        "latency.p50": percentile(50),
        "latency.p95": percentile(95),
        "latency.censored": entry.latency.censored,
        "calls.model_calls": entry.calls.model_calls,
        "calls.tool_calls": entry.calls.tool_calls,
        "tokens.tokens_in": entry.tokens.tokens_in,
        "tokens.tokens_out": entry.tokens.tokens_out,
        "tokens.lower_bound": String(entry.tokens.lower_bound),
    };
    if (entry.upkeep_tokens) {
        figures["upkeep_tokens.tokens_in"] = entry.upkeep_tokens.tokens_in;
        figures["upkeep_tokens.tokens_out"] = entry.upkeep_tokens.tokens_out;
    }
    const upkeep = entry.index_upkeep;
    if (upkeep === "none") figures.index_upkeep = "none";
    else if (upkeep.log) figures["index_upkeep.log.bytes"] = upkeep.log.bytes;
    else {
        const { store, processor_ms, product_calls } = upkeep.index;
        figures["index_upkeep.store.file"] = store.file;
        figures["index_upkeep.store.wal"] = store.wal;
        figures["index_upkeep.store.shm"] = store.shm;
        figures["index_upkeep.store (the bound's figure)"] = store.file + store.wal + store.shm;
        figures["index_upkeep.processor_ms"] = processor_ms;
        figures["index_upkeep.product_calls"] = product_calls;
    }
    return figures;
}

export const AGES = ["fresh", "aged"];
export const MEANS = ["none", "keyed", "eidnara", "eidnara_off"];

/** For each arm of a run, by `age/means`, its figures. */
export function runFigures(dir: string): Map<string, Figures> {
    const { scores } = JSON.parse(readFileSync(join(dir, "scores.json"), "utf8"));
    return new Map(scores.map((entry: any) => [`${entry.age}/${entry.means}`, figuresOf(entry)]));
}

export function median(values: number[]): number {
    const sorted = [...values].sort((a, b) => a - b);
    const mid = sorted.length >> 1;
    return sorted.length % 2 ? (sorted[mid] as number) : ((sorted[mid - 1] as number) + (sorted[mid] as number)) / 2;
}

export interface Row {
    age: string;
    means: string;
    figure: string;
    n: number;
    least: string;
    median: string;
    greatest: string;
    /** How many runs behind the first state another value than the first. */
    differ: number;
    distinct: number;
    /** The greatest less the least over the median, in percent, for a number whose median is not 0. */
    range: string;
}

export function rowsOf(runs: Map<string, Figures>[]): Row[] {
    const rows: Row[] = [];
    for (const age of AGES)
        for (const means of MEANS) {
            const arms = runs.map((run) => run.get(`${age}/${means}`)).filter(isFigures);
            if (arms.length === 0) continue;
            for (const figure of Object.keys(arms[0] as Figures)) {
                const values = arms.map((arm) => arm[figure] as number | string);
                const differ = values.filter((value) => value !== values[0]).length;
                const distinct = new Set(values).size;
                const base = { age, means, figure, n: values.length, differ, distinct };
                if (values.every((value) => typeof value === "number")) {
                    const numbers = values as number[];
                    const [least, greatest] = [Math.min(...numbers), Math.max(...numbers)];
                    const mid = median(numbers);
                    const range = mid === 0 ? "" : (((greatest - least) / mid) * 100).toFixed(1);
                    rows.push({ ...base, least: String(least), median: String(mid), greatest: String(greatest), range });
                } else {
                    const sorted = values.map(String).sort();
                    rows.push({
                        ...base,
                        least: sorted[0] as string,
                        median: sorted[(sorted.length - 1) >> 1] as string,
                        greatest: sorted.at(-1) as string,
                        range: "",
                    });
                }
            }
        }
    return rows;
}

if (import.meta.main) {
    const args = process.argv.slice(2);
    const tsv = args[0] === "--tsv";
    const dirs = tsv ? args.slice(1) : args;
    if (dirs.length === 0) throw new Error("spread-table.ts [--tsv] <run dir> [<run dir> ...]");
    const rows = rowsOf(dirs.map(runFigures));
    const heads = ["age", "means", "figure", "runs", "least", "median", "greatest", "differ from the first", "values", "range, % of median"];
    const cells = (row: Row) => [row.age, row.means, row.figure, row.n, row.least, row.median, row.greatest, row.differ, row.distinct, row.range];
    if (tsv) {
        console.log(heads.join("\t"));
        for (const row of rows) console.log(cells(row).join("\t"));
    } else {
        console.log(`| ${heads.join(" | ")} |`);
        console.log(`| ${heads.map(() => "---").join(" | ")} |`);
        for (const row of rows) console.log(`| ${cells(row).join(" | ")} |`);
    }
}
