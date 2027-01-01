// Seat h570: the words of the reports of `host_references` over a set of runs, by run and in sum.
// Run: bun words.ts <run> [<run> ...]
import { readFileSync } from "node:fs";
import { HOME } from "./lib";
const sum: Record<string, number> = {};
let finds = 0;
for (const name of process.argv.slice(2)) {
    const mine: Record<string, number> = {};
    const rows = readFileSync(`${HOME}/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
    for (const row of rows) {
        if (row.road === "read") continue;
        finds += 1;
        const report = (row.cov as string[]).find((one) => one.startsWith("host_references:")) ?? "host_references:(none)";
        const word = report.split(":").slice(1).filter((part) => part !== "").join(", ");
        mine[word] = (mine[word] ?? 0) + 1;
        sum[word] = (sum[word] ?? 0) + 1;
    }
    console.log(`${name}: ${JSON.stringify(mine)}`);
}
console.log(`in sum, ${finds} Finds: ${JSON.stringify(sum)}`);
