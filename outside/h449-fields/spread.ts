// The outside seat h449's check of this host's spread: the same arm of a lattice lived twice under two prefixes, held
// equal or not in every answer, in the harness's calls and searches over the tasks, and in the two token sums.
//
//   bun outside/h449-fields/spread.ts <directory of the runs> <prefix> <second prefix> <six bits> [<six bits> ...]
import { armOf } from "./shapley";

const [root = "", first = "", second = "", ...arms] = process.argv.slice(2);
if (!root || arms.length === 0)
    throw new Error("usage: spread.ts <runs> <prefix> <second prefix> <six bits> ...");
console.log(
    "| arm (bits TWCHBN) | runs | answers that differ | tokens in over the tasks | tokens in over the history turns | harness calls | searches | equal in all of these |",
);
console.log("|---|---|---|---|---|---|---|---|");
let equal = 0;
for (const bits of arms) {
    const a = armOf(root, first, bits);
    const b = armOf(root, second, bits);
    if (!a || !b) {
        console.log(
            `| ${bits} | ${first}, ${second} | no record of ${a ? second : first} | | | | | no |`,
        );
        continue;
    }
    const differ = [...a.right].filter(([key, right]) => b.right.get(key) !== right).length;
    const pair = (x: number, y: number) => (x === y ? String(x) : `${x} against ${y}`);
    const same =
        differ === 0 &&
        a.tokensTasks === b.tokensTasks &&
        a.tokensHistory === b.tokensHistory &&
        a.harnessCalls === b.harnessCalls &&
        a.searches === b.searches;
    if (same) equal += 1;
    console.log(
        `| ${bits} | ${first}, ${second} | ${differ} of ${a.right.size} | ${pair(a.tokensTasks, b.tokensTasks)} | ${pair(a.tokensHistory, b.tokensHistory)} | ${pair(a.harnessCalls, b.harnessCalls)} | ${pair(a.searches, b.searches)} | ${same ? "yes" : "no"} |`,
    );
}
console.log(
    `\n${equal} of ${arms.length} arms are equal in every answer, both token sums, the calls and the searches.`,
);
