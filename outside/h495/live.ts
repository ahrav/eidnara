// Seat h495: of the whole remote's answers (the tournament's last answers of a run), how many hold no live record, how
// many hold live records alone, and how many hold both, by limit.
// Run: bun live.ts <run>
import { readFileSync } from "node:fs";
const [name] = process.argv.slice(2);
const lines = readFileSync(`/home/tsw/research/outside/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line));
const tally = new Map<number, { asked: number; none: number; only: number; both: number; empty: number }>();
for (const step of lines) {
    if (step.road !== "tournament" || step.step !== "final") continue;
    const cell = tally.get(step.limit) ?? { asked: 0, none: 0, only: 0, both: 0, empty: 0 };
    const live = step.res.filter((result: string) => result.startsWith("h:")).length;
    cell.asked += 1;
    if (step.res.length === 0) cell.empty += 1;
    else if (live === 0) cell.none += 1;
    else if (live === step.res.length) cell.only += 1;
    else cell.both += 1;
    tally.set(step.limit, cell);
}
console.log(`run ${name}`);
console.log("| limit | answers | no result | memories alone | live records alone | both |");
console.log("| --- | --- | --- | --- | --- | --- |");
for (const [limit, cell] of tally) console.log(`| ${limit} | ${cell.asked} | ${cell.empty} | ${cell.none} | ${cell.only} | ${cell.both} |`);
