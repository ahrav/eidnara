/**
 * For each two means of one cell and each figure that is a number: how far the two stand apart over several runs of one
 * comparison, how often a single run orders them the other way, and about how many runs it takes to tell them apart.
 * Seat h334 (explore, system).
 *
 * Run: bun outside-h334/spread-pairs.ts [--tsv] <run dir> [<run dir> ...]
 *
 * The difference of a pair is taken inside each run (`d = A - B`, both arms of that run). `wrong in one run` counts the
 * runs whose `d` has another sign than the median of `d`, or is 0. `wrong across runs` counts the ordered pairs of two
 * different runs in which `A` of the one less `B` of the other has another sign than that median. `runs needed` is the
 * count for a paired test at a two-sided 5 percent with a power of 80 percent under a normal approximation,
 * `ceil(7.85 * (sd / mean)^2)` and at least 2; it is 1 where every run states the same difference and that is not 0,
 * and `never` where the mean difference is 0.
 */
import { AGES, MEANS, median, runFigures } from "./spread-table";

const args = process.argv.slice(2);
const tsv = args[0] === "--tsv";
const dirs = tsv ? args.slice(1) : args;
if (dirs.length === 0) throw new Error("spread-pairs.ts [--tsv] <run dir> [<run dir> ...]");
const runs = dirs.map(runFigures);

const heads = [
    "age",
    "figure",
    "A",
    "B",
    "runs",
    "median A",
    "median B",
    "mean of A-B",
    "sd of A-B",
    "least A-B",
    "greatest A-B",
    "wrong in one run",
    "wrong across runs",
    "runs needed",
];
const lines: (string | number)[][] = [];
for (const age of AGES)
    for (const [i, a] of MEANS.entries())
        for (const b of MEANS.slice(i + 1)) {
            const both = runs.flatMap((run) => {
                const [of, against] = [run.get(`${age}/${a}`), run.get(`${age}/${b}`)];
                return of && against ? [[of, against] as const] : [];
            });
            if (both.length === 0) continue;
            const [first] = both[0] as (typeof both)[number];
            for (const figure of Object.keys(first)) {
                const pairs = both.flatMap(([of, against]) => {
                    const [x, y] = [of[figure], against[figure]];
                    return typeof x === "number" && typeof y === "number" ? [[x, y] as const] : [];
                });
                if (pairs.length !== both.length) continue;
                const d = pairs.map(([x, y]) => x - y);
                const n = d.length;
                const mean = d.reduce((sum, value) => sum + value, 0) / n;
                const sd = n > 1 ? Math.sqrt(d.reduce((sum, value) => sum + (value - mean) ** 2, 0) / (n - 1)) : 0;
                const mid = median(d);
                const sign = Math.sign(mid);
                const wrongOne = d.filter((value) => Math.sign(value) !== sign).length;
                let [wrongAcross, across] = [0, 0];
                for (const [k, [x]] of pairs.entries())
                    for (const [l, [, y]] of pairs.entries()) {
                        if (k === l) continue;
                        across++;
                        if (Math.sign(x - y) !== sign) wrongAcross++;
                    }
                let needed: string;
                if (sd === 0) needed = mean === 0 ? "never (equal in every run)" : "1";
                else if (mean === 0) needed = "never";
                else needed = String(Math.max(2, Math.ceil(7.85 * (sd / mean) ** 2)));
                // A pair that is equal in every run on a figure says nothing here.
                if (sd === 0 && mean === 0) continue;
                lines.push([
                    age,
                    figure,
                    a,
                    b,
                    n,
                    median(pairs.map(([x]) => x)),
                    median(pairs.map(([, y]) => y)),
                    mean.toFixed(1),
                    sd.toFixed(1),
                    Math.min(...d),
                    Math.max(...d),
                    `${wrongOne}/${n}`,
                    `${wrongAcross}/${across}`,
                    needed,
                ]);
            }
        }
if (tsv) {
    console.log(heads.join("\t"));
    for (const line of lines) console.log(line.join("\t"));
} else {
    console.log(`| ${heads.join(" | ")} |`);
    console.log(`| ${heads.map(() => "---").join(" | ")} |`);
    for (const line of lines) console.log(`| ${line.join(" | ")} |`);
}
