// Seat h243: one markdown row a cell, for the request that holds the table. usage: bun report.ts <dir>...
import { readdirSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

interface Notice {
    at: number;
    kind: string;
    text: string;
}
interface Turn {
    phase: string;
    n: number;
    at: number;
    ok: boolean;
    reqMs: number | null;
    ansMs: number;
    hasBlock: boolean;
    ruleInBlock: boolean;
    notices: Notice[];
    passes: Array<{ served_from?: string; applied?: boolean }>;
}
interface Cell {
    harness: string;
    state: string;
    turns: Turn[];
    modelCalls: Record<string, number>;
}

const sorted = (values: number[]) => [...values].sort((a, b) => a - b);
const quantile = (values: number[], q: number): number => {
    const s = sorted(values);
    return s.length === 0 ? Number.NaN : (s[Math.min(s.length - 1, Math.max(0, Math.ceil(q * s.length) - 1))] as number);
};
const ms = (value: number) => (Number.isNaN(value) ? "-" : String(Math.round(value)));
const ORDER = [
    "healthy",
    "stopped",
    "killed",
    "frozen",
    "slow",
    "full",
    "rofs",
    "readonly",
    "socketgone",
    "otherbinary",
    "otherdaemon",
    "summarizer-refuses",
    "summarizer-times-out",
    "summarizer-nonsense",
    "memoryoff",
];

for (const dir of process.argv.slice(2)) {
    const cells: Cell[] = readdirSync(dir)
        .filter((name) => name.endsWith(".json"))
        .map((name) => JSON.parse(readFileSync(join(dir, name), "utf8")) as Cell)
        .sort((a, b) => ORDER.indexOf(a.state) - ORDER.indexOf(b.state) || a.harness.localeCompare(b.harness));
    console.log(`\n### ${basename(dir)}\n`);
    console.log(
        "| state | harness | healthy: to request, median (max) | unwell: to request, median / 90th / max | added wait to request, median / max | added wait to turn's end, median / max | turns failed | went out with | told (turn: words) | recovered at turn |",
    );
    console.log("|---|---|---|---|---|---|---|---|---|---|");
    for (const cell of cells) {
        const of = (phase: string) => cell.turns.filter((turn) => turn.phase === phase);
        const healthy = of("healthy");
        const fault = of("fault");
        const recovery = of("recovery");
        const req = (turns: Turn[]) => turns.flatMap((turn) => (turn.reqMs === null ? [] : [turn.reqMs]));
        // The scripted model held the answer of the turn in which the daemon was killed for 1,500 ms, so that the
        // kill fell inside the turn. The hold is the rig's and is taken off.
        const held = (turn: Turn) => (cell.state === "killed" && turn.phase === "fault" && turn.n === 1 ? 1_500 : 0);
        const ans = (turns: Turn[]) => turns.map((turn) => turn.ansMs - held(turn));
        const baseReq = quantile(req(healthy), 0.5);
        const baseAns = quantile(ans(healthy), 0.5);
        const addedReq = req(fault).map((value) => value - baseReq);
        const addedAns = ans(fault).map((value) => value - baseAns);
        const withRule = fault.filter((turn) => turn.ruleInBlock && turn.passes.some((pass) => pass.applied)).length;
        const lastForm = fault.filter((turn) => turn.ruleInBlock && !turn.passes.some((pass) => pass.applied)).length;
        const none = fault.filter((turn) => turn.reqMs !== null && !turn.ruleInBlock).length;
        const went = [
            withRule ? `memory ${withRule}` : "",
            lastForm ? `last form ${lastForm}` : "",
            none ? `no memory ${none}` : "",
        ]
            .filter(Boolean)
            .join(", ");
        // The words shown from the laying of the fault on: the last healthy turn's window holds what came between.
        const windows = [healthy.at(-1), ...fault].filter((turn): turn is Turn => turn !== undefined);
        const told: string[] = [];
        for (const turn of windows) {
            for (const notice of turn.notices) {
                if (turn.phase === "healthy" && notice.at < (fault[0]?.at ?? 0) - 3_600_000) continue;
                if (/^eidnara: N \(P%\)( · on)?$/.test(notice.text)) continue;
                const where = turn.phase === "healthy" ? "ahead of 1" : String(turn.n);
                told.push(`${where}: ${notice.kind === "footer" ? "(footer) " : ""}${notice.text.replace(/\|/g, "/").replace(/\/data\/tsw\/tmp\/\S+/g, "<path>")}`);
            }
        }
        const recovered = recovery.find((turn) => turn.ok && turn.ruleInBlock && turn.passes.some((pass) => pass.applied));
        console.log(
            `| ${cell.state} | ${cell.harness} | ${ms(baseReq)} (${ms(Math.max(...req(healthy)))}) | ${ms(quantile(req(fault), 0.5))} / ${ms(quantile(req(fault), 0.9))} / ${ms(Math.max(...req(fault)))} | ${ms(quantile(addedReq, 0.5))} / ${ms(Math.max(...addedReq))} | ${ms(quantile(addedAns, 0.5))} / ${ms(Math.max(...addedAns))} | ${fault.filter((turn) => !turn.ok).length} of ${fault.length} | ${went} | ${told.length === 0 ? "nothing" : told.join(" ;; ")} | ${recovered ? recovered.n : `none in ${recovery.length}`} |`,
        );
    }
}
