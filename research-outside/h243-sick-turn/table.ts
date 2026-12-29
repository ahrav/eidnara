// Seat h243: reads the cells that rig.ts wrote and prints one row a cell, then each cell's notices by turn.
// usage: bun table.ts <dir> [--full]
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Notice {
    at: number;
    kind: string;
    text: string;
}
interface Turn {
    phase: string;
    n: number;
    ok: boolean;
    error?: string;
    reqMs: number | null;
    ansMs: number;
    sent: number;
    hasBlock: boolean;
    ruleInBlock: boolean;
    notices: Notice[];
    passes: Array<{ decision?: string; served_from?: string; applied?: boolean; daemon_ms?: number }>;
}
interface Cell {
    harness: string;
    state: string;
    turns: Turn[];
    notes: string[];
    modelCalls: Record<string, number>;
    sessionRows?: string[];
}

const dir = process.argv[2] as string;
const full = process.argv.includes("--full");
const sorted = (values: number[]) => [...values].sort((a, b) => a - b);
const quantile = (values: number[], q: number): number => {
    const s = sorted(values);
    if (s.length === 0) return Number.NaN;
    return s[Math.min(s.length - 1, Math.max(0, Math.ceil(q * s.length) - 1))] as number;
};
const median = (values: number[]) => quantile(values, 0.5);
const fmt = (value: number) => (Number.isNaN(value) ? "-" : String(Math.round(value)));

const cells: Cell[] = readdirSync(dir)
    .filter((name) => name.endsWith(".json"))
    .map((name) => JSON.parse(readFileSync(join(dir, name), "utf8")) as Cell)
    .sort((a, b) => (a.state + a.harness).localeCompare(b.state + b.harness));

console.log(
    [
        "state",
        "harness",
        "healthy req med/p90/max",
        "healthy ans med/max",
        "fault turns",
        "failed",
        "fault req med/p90/max",
        "fault ans med/p90/max",
        "added req med/max",
        "tail med/max",
        "no request",
        "rule in block",
        "block, no rule",
        "no block",
        "served from",
        "recovered at",
        "recovery turns",
    ].join(" | "),
);
for (const cell of cells) {
    const of = (phase: string) => cell.turns.filter((turn) => turn.phase === phase);
    const healthy = of("healthy");
    const fault = of("fault");
    const recovery = of("recovery");
    const req = (turns: Turn[]) => turns.flatMap((turn) => (turn.reqMs === null ? [] : [turn.reqMs]));
    const ans = (turns: Turn[]) => turns.map((turn) => turn.ansMs);
    const base = median(req(healthy));
    const added = req(fault).map((value) => value - base);
    const tail = fault.flatMap((turn) => (turn.reqMs === null ? [] : [turn.ansMs - turn.reqMs]));
    const served = new Map<string, number>();
    for (const turn of fault) {
        const last = turn.passes.at(-1);
        const key = last ? `${last.served_from}${last.applied ? "" : "!"}` : "no-pass";
        served.set(key, (served.get(key) ?? 0) + 1);
    }
    const recovered = recovery.find((turn) => turn.ok && turn.ruleInBlock && turn.passes.some((pass) => pass.applied));
    console.log(
        [
            cell.state,
            cell.harness,
            `${fmt(median(req(healthy)))}/${fmt(quantile(req(healthy), 0.9))}/${fmt(Math.max(...req(healthy)))}`,
            `${fmt(median(ans(healthy)))}/${fmt(Math.max(...ans(healthy)))}`,
            fault.length,
            fault.filter((turn) => !turn.ok).length,
            `${fmt(median(req(fault)))}/${fmt(quantile(req(fault), 0.9))}/${fmt(Math.max(...req(fault)))}`,
            `${fmt(median(ans(fault)))}/${fmt(quantile(ans(fault), 0.9))}/${fmt(Math.max(...ans(fault)))}`,
            `${fmt(median(added))}/${fmt(Math.max(...added))}`,
            `${fmt(median(tail))}/${fmt(Math.max(...tail))}`,
            fault.filter((turn) => turn.reqMs === null).length,
            fault.filter((turn) => turn.ruleInBlock).length,
            fault.filter((turn) => turn.hasBlock && !turn.ruleInBlock).length,
            fault.filter((turn) => turn.reqMs !== null && !turn.hasBlock).length,
            [...served].map(([key, count]) => `${key} ${count}`).join(", "),
            recovered ? recovered.n : "never",
            recovery.length,
        ].join(" | "),
    );
}

for (const cell of cells) {
    console.log(`\n== ${cell.state} / ${cell.harness}`);
    for (const line of cell.notes) console.log(`  note ${line.slice(0, full ? 3000 : 400)}`);
    for (const turn of cell.turns) {
        const told = turn.notices.filter((notice) => full || notice.kind !== "footer" || true);
        const interesting = turn.phase === "fault" || turn.phase === "recovery" || full;
        if (!interesting && told.length === 0) continue;
        const head = `  ${turn.phase} ${turn.n}: req ${turn.reqMs ?? "none"} ans ${turn.ansMs} sent ${turn.sent} ${turn.ok ? "" : "FAILED "}${turn.ruleInBlock ? "rule" : turn.hasBlock ? "block-without-rule" : turn.reqMs === null ? "" : "no-block"} passes ${turn.passes.map((pass) => `${pass.decision}/${pass.served_from}/${pass.applied ? "applied" : "not"}`).join(",")}`;
        if (full || told.length > 0 || !turn.ok || turn.n <= 3) {
            console.log(head + (turn.error ? ` error: ${turn.error.slice(0, 300).replace(/\n/g, " ")}` : ""));
            for (const notice of told) {
                console.log(`      [+${notice.at - (turn as unknown as { at: number }).at} ms] ${notice.kind}: ${notice.text.slice(0, 500)}`);
            }
        }
    }
    if (cell.sessionRows && cell.sessionRows.length > 0) {
        console.log("  session rows beside the turns:");
        for (const row of cell.sessionRows.slice(0, 12)) console.log(`      ${row.slice(0, 300)}`);
    }
    console.log(`  model calls: ${JSON.stringify(cell.modelCalls)}`);
}
