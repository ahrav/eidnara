// A prototype of the outside seat h483: the state of each issue that a row of the fault registry names as the closer
// of an open gap. The holder (`fault-cases.test.ts`) reads a closer's form and cannot read its state, so a gap whose
// closer has closed stays in the registry until someone reads the row. `bun scripts/fault-case-closers.ts` asks
// GitHub through `gh` and ends at 1 where a closer is closed, at 2 where `gh` gives no answer. It needs the network
// and a login of `gh`, so it is a step of a landing or of a driver and no test.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { type Row, rowsOf } from "./fault-case-run";

const ROOT = join(import.meta.dir, "..");

/**
 * The issues that rows with a gap name as their closers, each with the numbers of its rows. A closer of units or
 * tickets (`U8,T3`) names no issue of its own: the findings of the isolation target give those, and the holder holds
 * them to their probes.
 */
export function closersOf(rows: Row[]): { issue: number; rows: number[] }[] {
    const byIssue = new Map<number, number[]>();
    for (const row of rows) {
        const issue = /^#([1-9]\d*)(?: |$)/.exec(row.closes)?.[1];
        if (row.gap === "-" || issue === undefined) continue;
        byIssue.set(Number(issue), [...(byIssue.get(Number(issue)) ?? []), row.number]);
    }
    return [...byIssue].map(([issue, numbers]) => ({ issue, rows: numbers }));
}

function main(): number {
    const closers = closersOf(rowsOf(readFileSync(join(ROOT, "crates/eval-core/fault-cases.tsv"), "utf8")));
    let closed = 0;
    for (const { issue, rows } of closers) {
        const command = ["gh", "issue", "view", String(issue), "--json", "state,closedAt"];
        const child = Bun.spawnSync(command, { cwd: ROOT, stdout: "pipe", stderr: "pipe" });
        if (child.exitCode !== 0) {
            console.error(`#${issue}: ${command.join(" ")} ended at ${child.exitCode}: ${child.stderr.toString().trim()}`);
            return 2;
        }
        const { state, closedAt } = JSON.parse(child.stdout.toString()) as { state: string; closedAt: string | null };
        const since = closedAt === null ? "" : ` since ${closedAt}`;
        console.log(`#${issue} ${state}${since}: the closer of row ${rows.join(", ")}`);
        if (state !== "OPEN") closed += 1;
    }
    console.log(`${closers.length} closers of open gaps, ${closed} of them not open`);
    return closed > 0 ? 1 : 0;
}

if (import.meta.main) process.exit(main());
