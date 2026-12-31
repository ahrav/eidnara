// The outside seat h449's count of stale answers in a lattice: for each arm, the answers that name a value which a
// correction replaced in the arm's project and not the current one, and the arms and answers in which that happens.
//
//   bun outside/h449-fields/stale.ts <directory of the runs> <prefix of 3 bytes> [<prefix> ...]
import { join } from "node:path";
import { cellsOf } from "../h419-system/table";
import { bitsOf, SWITCHES } from "./shapley";

const [root = "", ...prefixes] = process.argv.slice(2);
if (!root || prefixes.length === 0) throw new Error("usage: stale.ts <runs> <prefix> ...");
const free = [1, 2, 3, 4, 5, 6];
const letters = (bits: string) =>
    SWITCHES.filter((_, i) => bits[i] === "1")
        .map(({ letter }) => letter)
        .join("") || "none";
console.log(
    "| lattice | arms with a stale answer | stale answers in all arms | the arms (switches on: stale answers) | the answers |",
);
console.log("|---|---|---|---|---|");
for (const prefix of prefixes) {
    const arms: string[] = [];
    const answers = new Map<string, number>();
    let total = 0;
    for (let mask = 0; mask < 64; mask++) {
        const bits = bitsOf(free, mask);
        const stale = cellsOf(join(root, `${prefix}-${bits}`)).filter(
            (cell) => cell.means === "eidnara" && cell.stale && !cell.right,
        );
        if (stale.length === 0) continue;
        total += stale.length;
        arms.push(`${letters(bits)}: ${stale.length}`);
        for (const { age, task } of stale)
            answers.set(`${age} ${task}`, (answers.get(`${age} ${task}`) ?? 0) + 1);
    }
    console.log(
        `| ${prefix} | ${arms.length} of 64 | ${total} | ${arms.join("; ") || "none"} | ${[...answers].map(([key, count]) => `${key} in ${count} arms`).join("; ") || "none"} |`,
    );
}
