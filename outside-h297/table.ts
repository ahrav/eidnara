// Seat h297: one row a run from its records (the meter's ledger, the driver's log, the turns, the notices and the
// two readings). Run: bun outside-h297/table.ts <runs-dir> <baseline-run>[,<baseline-run>] <run> [<run> ...]
// Prints a JSON line a run and, with --md, a Markdown table.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const args = process.argv.slice(2).filter((a) => !a.startsWith("--"));
const md = process.argv.includes("--md");
const [runsDir, baselineArg, ...runs] = args;
const OWN = [
    "capture_extraction",
    "capture_statement_reading",
    "capture_change_reading",
    "history_summarizer_fold",
    "judging_run_sorting",
    "session_review",
    "memory_classifier",
    "context_researcher",
];
type Rec = Record<string, unknown>;
const lines = (path: string): Rec[] =>
    existsSync(path)
        ? readFileSync(path, "utf8")
              .split("\n")
              .filter((l) => l.startsWith("{"))
              .map((l) => JSON.parse(l) as Rec)
        : [];
const json = (path: string): Rec | undefined => (existsSync(path) ? (JSON.parse(readFileSync(path, "utf8")) as Rec) : undefined);

function summarize(run: string) {
    const dir = join(runsDir, run);
    const meter = lines(join(dir, "meter.jsonl")).filter((r) => Number(r.seq) > 0 && r.outcome !== "arrived");
    const log = existsSync(join(dir, "driver.log")) ? readFileSync(join(dir, "driver.log"), "utf8").split("\n") : [];
    const at = (needle: string): number | undefined => {
        const line = log.find((l) => l.includes(needle));
        const m = line ? /\] (\S+Z) /.exec(line) : null;
        return m ? Date.parse(m[1]) : undefined;
    };
    const refuseLine = log.find((l) => l.includes(" refuse {"));
    const refuse = refuseLine ? (JSON.parse(refuseLine.slice(refuseLine.indexOf("{"))) as Rec) : undefined;
    const liftAt = typeof refuse?.until === "number" ? (refuse.until as number) : at(" lift:");
    const start = Date.parse(String(meter[0]?.start ?? ""));
    const last = Date.parse(String(meter.at(-1)?.start ?? ""));
    const count = (rows: Rec[]) => {
        const by: Record<string, Record<string, number>> = {};
        for (const r of rows) {
            const p = String(r.purpose);
            by[p] ??= {};
            by[p].total = (by[p].total ?? 0) + 1;
            const o = String(r.outcome);
            by[p][o] = (by[p][o] ?? 0) + 1;
        }
        return by;
    };
    const before = meter.filter((r) => liftAt === undefined || Date.parse(String(r.start)) < liftAt);
    const after = meter.filter((r) => liftAt !== undefined && Date.parse(String(r.start)) >= liftAt);
    const own = (by: Record<string, Record<string, number>>) => OWN.reduce((s, p) => s + (by[p]?.total ?? 0), 0);
    const turns = (json(join(dir, "turns.json")) as unknown as Rec[] | undefined) ?? [];
    const turnMs = turns.map((t) => Number(t.ms)).sort((a, b) => a - b);
    const slowest = turns.reduce<Rec | undefined>((worst, t) => (worst === undefined || Number(t.ms) > Number(worst.ms) ? t : worst), undefined);
    const notices = lines(join(dir, "notices.jsonl"));
    const told: Record<string, number> = {};
    const footers: Record<string, number> = {};
    for (const n of notices) {
        const event = (n.event ?? {}) as Rec;
        if (event.method === "notify") {
            const text = String(event.message).replace(/\s+/g, " ");
            if (text.startsWith("## Eidnara Status")) continue;
            const key = `[${String(event.notifyType ?? "info")}] ${text.slice(0, 260)}`;
            told[key] = (told[key] ?? 0) + 1;
        } else if (event.method === "setStatus" && typeof event.statusText === "string" && event.statusKey !== "eidnara") {
            const key = `${String(event.statusKey)}: ${String(event.statusText).slice(0, 200)}`;
            footers[key] = (footers[key] ?? 0) + 1;
        } else if (event.type === "tui.toast.show") {
            const p = (event.properties ?? {}) as Rec;
            const text = `${String(p.title ?? "")}: ${String(p.message ?? "")}`.replace(/\s+/g, " ");
            if (text.includes("/eidnara-status was answered")) continue;
            const key = `[toast ${String(p.variant)}] ${text.slice(0, 260)}`;
            told[key] = (told[key] ?? 0) + 1;
        } else if (event.type === "session.error") {
            const key = `[session.error] ${JSON.stringify(event.properties).slice(0, 200)}`;
            told[key] = (told[key] ?? 0) + 1;
        }
    }
    const reading = (label: string) => {
        const ledger = json(join(dir, `ledger-${label}.json`));
        if (!ledger) return undefined;
        const sessions = ledger.sessions as Record<string, Rec>;
        const capture: Record<string, unknown> = {};
        const segments: Record<string, unknown> = {};
        const failures: Record<string, unknown> = {};
        for (const [name, s] of Object.entries(sessions)) {
            capture[name] = s.captureStatus;
            const status = (s.sessionStatus ?? {}) as Rec;
            segments[name] = status.history_segment_count ?? null;
            if (status.model_failures !== undefined) failures[name] = status.model_failures;
        }
        let rules = 0;
        let rows = 0;
        const stores = (ledger.stores ?? {}) as Record<string, Record<string, Rec>>;
        for (const [file, tables] of Object.entries(stores))
            if (file.endsWith("kernel.sqlite") && tables.decisions) {
                rows = Number(tables.decisions.rows ?? 0);
                rules = Object.keys((tables.decisions.rules ?? {}) as Rec).length;
            }
        return { capture, segments, failures, decisionRows: rows, rulesStored: rules };
    };
    return {
        run,
        refuse: refuse ? { kind: refuse.kind, scope: refuse.scope ?? (refuse.only ? `only ${String(refuse.only)}` : "all"), forMs: typeof refuse.until === "number" ? (refuse.until as number) - Number(refuse.from) : null, ms: refuse.ms ?? null } : null,
        seconds: Math.round((last - start) / 1000),
        refusedSeconds: liftAt !== undefined ? Math.round((liftAt - start) / 1000) : null,
        before: count(before),
        after: count(after),
        ownBefore: own(count(before)),
        ownAfter: own(count(after)),
        turns: turns.length,
        turnErrors: turns.filter((t) => t.error !== undefined).length,
        turnMaxMs: turnMs.at(-1) ?? null,
        turnMedianMs: turnMs[Math.floor(turnMs.length / 2)] ?? null,
        slowestTurn: slowest ? String(slowest.text) : null,
        told,
        footers,
        end: reading("end"),
        recovered: reading("recovered"),
        exit: existsSync(join(dir, "driver.out")) ? (/EXIT (\d+)/.exec(readFileSync(join(dir, "driver.out"), "utf8"))?.[1] ?? "running") : "absent",
    };
}

const baselines = baselineArg.split(",").map(summarize);
const baseOwn = baselines.reduce((s, b) => s + b.ownBefore + b.ownAfter, 0) / baselines.length;
const basePurpose = (p: string) => baselines.reduce((s, b) => s + (b.before[p]?.total ?? 0) + (b.after[p]?.total ?? 0), 0) / baselines.length;
const rows = [...baselines, ...runs.map(summarize)];
for (const row of rows) {
    const total = row.ownBefore + row.ownAfter;
    const perPurpose: Record<string, string> = {};
    for (const p of [...OWN, "harness_turn", "harness_title"]) {
        const b = row.before[p]?.total ?? 0;
        const a = row.after[p]?.total ?? 0;
        if (b + a + basePurpose(p) === 0) continue;
        perPurpose[p] = `${b}+${a} (clean ${basePurpose(p)})`;
    }
    const out = { ...row, ownTotal: total, cleanOwn: baseOwn, factor: baseOwn > 0 ? Number((total / baseOwn).toFixed(2)) : null, perPurpose };
    if (!md) console.log(JSON.stringify(out));
    else {
        const f = (p: string) => `${row.before[p]?.total ?? 0}/${row.after[p]?.total ?? 0}`;
        console.log(
            `| ${row.run} | ${row.refuse ? `${String(row.refuse.kind)} ${String(row.refuse.scope)}${row.refuse.forMs ? ` ${Math.round(Number(row.refuse.forMs) / 1000)} s` : ""}${row.refuse.ms ? ` ${String(row.refuse.ms)} ms` : ""}` : "none"} | ${f("capture_extraction")} | ${f("history_summarizer_fold")} | ${f("judging_run_sorting")} | ${f("session_review")} | ${f("context_researcher")} | ${total} | ${out.factor} | ${row.turnMaxMs} | ${row.turnErrors} | ${Object.keys(row.told).length} | ${row.end?.rulesStored ?? "-"} / ${row.recovered?.rulesStored ?? "-"} | ${row.exit} |`,
        );
    }
}
