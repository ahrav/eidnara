// Seat h244: the two ledgers of one run, side by side. `bun outside-h244/ledger.ts <run dir> [label]` prints
// (1) what the meter counted, by caller and purpose; (2) what the product's status rows and the harness's own
// totals hold at the read named `label` (default `end`); (3) the reconciliation and the shares.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const dir = process.argv[2];
const label = process.argv[3] ?? "end";
if (!dir) throw new Error("a run directory is needed");
type Rec = Record<string, unknown>;
const meter = readFileSync(join(dir, "meter.jsonl"), "utf8")
    .split("\n")
    .filter((line) => line.startsWith("{"))
    .map((line) => JSON.parse(line) as Rec)
    .filter((r) => Number(r.seq) > 0 && r.outcome !== "arrived");
const num = (value: unknown): number => (typeof value === "number" ? value : 0);
interface Row {
    requests: number;
    input: number;
    output: number;
    outcomes: Record<string, number>;
    resends: number;
    models: Set<string>;
}
const rows = new Map<string, Row>();
for (const r of meter) {
    const key = `${String(r.caller)}\t${String(r.purpose)}`;
    const row = rows.get(key) ?? { requests: 0, input: 0, output: 0, outcomes: {}, resends: 0, models: new Set<string>() };
    row.requests += 1;
    row.input += num(r.statedInput);
    row.output += num(r.statedOutput);
    row.outcomes[String(r.outcome)] = (row.outcomes[String(r.outcome)] ?? 0) + 1;
    if (r.resendOfSeq !== null && r.resendOfSeq !== undefined) row.resends += 1;
    if (typeof r.model === "string") row.models.add(r.model);
    rows.set(key, row);
}
console.log(`# ${dir}`);
console.log("## The meter (supplier's ledger): caller, purpose, requests, input tokens, output tokens, outcomes, resends of one body, model");
for (const [key, row] of [...rows].sort()) {
    const outcomes = Object.entries(row.outcomes)
        .map(([name, count]) => `${name}=${count}`)
        .join(",");
    console.log(`${key}\t${row.requests}\t${row.input}\t${row.output}\t${outcomes}\t${row.resends}\t${[...row.models].join(",")}`);
}
const ledgerFile = join(dir, `ledger-${label}.json`);
if (!existsSync(ledgerFile)) {
    console.log(`## no ledger-${label}.json`);
    process.exit(0);
}
const ledger = JSON.parse(readFileSync(ledgerFile, "utf8")) as { sessions: Record<string, Rec> };
console.log(`## The product (ledger-${label}.json): session, kind, scope, calls, unreported, refused, input, output, cache_read, cache_write`);
const shown = { summary: { calls: 0, input: 0, output: 0 }, sorting: { calls: 0, input: 0, output: 0 }, review: { calls: 0, input: 0, output: 0 } } as Record<
    string,
    { calls: number; input: number; output: number }
>;
const projectsSeen = new Set<string>();
let harnessInput = 0;
let harnessOutput = 0;
for (const [name, session] of Object.entries(ledger.sessions)) {
    const usage = (session.model_usage ?? {}) as { session?: Rec[]; project?: Rec[] };
    for (const [scope, list] of [
        ["session", usage.session ?? []],
        ["project", usage.project ?? []],
    ] as Array<[string, Rec[]]>) {
        for (const row of list) {
            console.log(
                `${name}\t${String(row.kind)}\t${scope}\t${num(row.calls)}\t${num(row.unreported)}\t${num(row.refused)}\t${row.input ?? "-"}\t${row.output ?? "-"}\t${row.cache_read ?? "-"}\t${row.cache_write ?? "-"}`,
            );
            // A project's rows stand in the status of each of its sessions: they are added once a project.
            const once = scope === "project" ? `${String(session.workdir)}:${String(row.kind)}` : `${name}:${String(row.kind)}`;
            if (projectsSeen.has(once)) continue;
            projectsSeen.add(once);
            const total = (shown[String(row.kind)] ??= { calls: 0, input: 0, output: 0 });
            total.calls += num(row.calls);
            total.input += num(row.input) + num(row.cache_read) + num(row.cache_write);
            total.output += num(row.output);
        }
    }
    const totals = (session.harnessTotals ?? {}) as Rec;
    const tokens = (totals.tokens ?? totals) as Rec;
    harnessInput += num(tokens.input);
    harnessOutput += num(tokens.output);
    console.log(`${name}\tharness totals\t-\tassistant messages ${String(totals.assistantMessages ?? "-")}\tinput ${num(tokens.input)}\toutput ${num(tokens.output)}\tcost ${String(totals.cost ?? "-")}`);
    for (const line of (session.statusLines ?? []) as string[]) console.log(`${name}\tstatus line\t${line}`);
}
const at = (caller: string, purpose: string) => rows.get(`${caller}\t${purpose}`) ?? { requests: 0, input: 0, output: 0, outcomes: {}, resends: 0, models: new Set<string>() };
const pairs: Array<[string, Row, { calls: number; input: number; output: number } | null, string]> = [
    ["harness turn", at("harness", "harness_turn"), { calls: -1, input: harnessInput, output: harnessOutput }, "the harness's session totals"],
    ["harness title", at("harness", "harness_title"), null, "no surface"],
    // A build that counts the harness's reading gives it a row of the project (this seat's prototype).
    ["extraction", at("harness", "capture_extraction"), shown.extraction ?? null, shown.extraction ? "status row extraction" : "no surface"],
    ["statement reading", at("harness", "capture_statement_reading"), null, "no surface"],
    ["change reading", at("harness", "capture_change_reading"), null, "no surface"],
    ["/eidnara-aug", at("harness", "context_researcher"), null, "no surface"],
    ["summary", at("daemon_child", "history_summarizer_fold"), shown.summary, "status row summary"],
    ["sorting", at("daemon_child", "judging_run_sorting"), shown.sorting, "status row sorting"],
    ["review", at("daemon_child", "session_review"), shown.review, "status row review"],
];
console.log("## Reconciliation: purpose, meter requests, meter input, meter output, shown calls, shown input, shown output, where, unshown tokens");
let all = 0;
let unshown = 0;
let productAll = 0;
let productUnshown = 0;
for (const [name, row, product, where] of pairs) {
    if (row.requests === 0 && !product?.calls) continue;
    const metered = row.input + row.output;
    const seen = product ? product.input + product.output : 0;
    const gap = Math.max(0, metered - seen);
    all += metered;
    unshown += gap;
    if (!name.startsWith("harness")) {
        productAll += metered;
        productUnshown += gap;
    }
    console.log(
        `${name}\t${row.requests}\t${row.input}\t${row.output}\t${product ? (product.calls < 0 ? "-" : product.calls) : "none"}\t${product ? product.input : "none"}\t${product ? product.output : "none"}\t${where}\t${gap}`,
    );
}
const others = [...rows].filter(([key]) => !pairs.some(([, row]) => row === rows.get(key)));
for (const [key, row] of others) console.log(`unpaired\t${key}\t${row.requests}\t${row.input}\t${row.output}`);
const share = (part: number, whole: number) => (whole === 0 ? "n/a" : `${((100 * part) / whole).toFixed(1)}%`);
console.log(`## Shares: all tokens at the meter ${all}; on no surface ${unshown} (${share(unshown, all)}); product-started ${productAll}; of them on no surface ${productUnshown} (${share(productUnshown, productAll)})`);
