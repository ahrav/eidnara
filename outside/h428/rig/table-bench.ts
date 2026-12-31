// Seat h428: the table of the cost's cells. bun outside/h428/rig/table-bench.ts <outDir> [<outDir> ...]
// One row for each label: the cells, and the median with the least and the most of the daemon's CPU time (clock ticks of 10 ms,
// user and system), of the time between the provider's first and last request of the workload, and of the daemon's peak resident set.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Bench { steps: number; requests: number; wallMs: number; daemonCpuTicks: number; hwmKb: number; gapMsMedian: number; gapMsP95: number; gapMsSum: number; lastRequestBytes: number }
const sets = new Map<string, Bench[]>();
for (const dir of process.argv.slice(2)) for (const name of readdirSync(dir).sort()) {
    if (!/^mem-pi-.*\.json$/.test(name)) continue;
    const report = JSON.parse(readFileSync(join(dir, name), "utf8")) as { commit: string; daemonEnv?: string; bench?: Bench };
    if (!report.bench) continue;
    const key = `${report.commit}${report.daemonEnv ? ` (${report.daemonEnv})` : ""}`;
    sets.set(key, [...(sets.get(key) ?? []), report.bench]);
}
const stat = (values: number[]) => {
    const sorted = [...values].sort((a, b) => a - b);
    const mid = sorted.length % 2 === 1 ? (sorted[(sorted.length - 1) / 2] as number) : ((sorted[sorted.length / 2 - 1] as number) + (sorted[sorted.length / 2] as number)) / 2;
    return `${mid} (${sorted[0]}..${sorted.at(-1)})`;
};
console.log("| label | cells | steps | last request, bytes | daemon CPU, ticks: median (least..most) | time over the steps, ms | step's median gap, ms | peak resident set, kB |");
console.log("|---|---|---|---|---|---|---|---|");
for (const [key, cells] of sets) console.log(`| ${key} | ${cells.length} | ${cells[0]?.steps} | ${cells[0]?.lastRequestBytes} | ${stat(cells.map((cell) => cell.daemonCpuTicks))} | ${stat(cells.map((cell) => cell.gapMsSum))} | ${stat(cells.map((cell) => cell.gapMsMedian))} | ${stat(cells.map((cell) => cell.hwmKb))} |`);
