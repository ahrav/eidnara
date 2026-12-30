// Seat h307: one row a run of the day on the train, from its records (the meter's ledger, the driver's log, the
// turns, the marks, the notices and the three readings). After seat h297's table.ts.
// Run: bun outside-h307/table.ts <runs-dir> <run> [<run> ...]      prints one JSON line a run.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [runsDir, ...runs] = process.argv.slice(2);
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
const ms = (value: unknown) => Date.parse(String(value));

/** The memory block of a dumped request of a fresh session, read strictly: its rule numbers (`c` for a corrected wording), facts and lines. */
function blockOf(path: string) {
    const body = JSON.parse(readFileSync(path, "utf8")) as { system?: Array<{ text?: string }>; messages?: Array<{ content?: Array<{ text?: string }> }> };
    const all = [...(body.system ?? []).map((b) => b.text ?? ""), ...(body.messages ?? []).flatMap((m) => (m.content ?? []).map((b) => b.text ?? ""))].join("\n");
    let memory = "";
    let blocks = 0;
    for (const m of all.matchAll(/(?:^|\n)<project-memory>\n([\s\S]*?)<\/project-memory>/g)) {
        memory += m[1];
        blocks += 1;
    }
    const seen: Record<string, number> = {};
    for (const m of memory.matchAll(/Standing rule (\d+): [^.]*\./g)) {
        const key = `${m[1]}${m[0].includes("without exception") ? "c" : ""}`;
        seen[key] = (seen[key] ?? 0) + 1;
    }
    const keys = Object.keys(seen).sort((a, b) => Number.parseInt(a, 10) - Number.parseInt(b, 10) || a.length - b.length);
    return {
        blocks,
        bytes: memory.length,
        lines: memory.split("\n").filter((line) => /^mem_[0-9a-f]{32}: /.test(line)).length,
        rules: keys.join(","),
        plain: keys.filter((k) => !k.endsWith("c")).length,
        corrected: keys.filter((k) => k.endsWith("c")).length,
        twice: Object.entries(seen).filter(([, n]) => n > 1).map(([k]) => k).join(","),
        facts: [...new Set([...memory.matchAll(/Explicit fact (\d+)/g)].map((m) => Number(m[1])))].sort((a, b) => a - b).join(","),
        portal: all.includes("h307-portal-marker") || all.includes("Standing rule 998") || all.includes("Standing rule 999"),
        alsoInMemory: /<ALSO_IN_MEMORY/.test(memory),
    };
}

function summarize(run: string) {
    const dir = join(runsDir, run);
    const meter = lines(join(dir, "meter.jsonl")).filter((r) => Number(r.seq) > 0 && r.outcome !== "arrived");
    const marks = lines(join(dir, "marks.jsonl"));
    const markAt = (name: string) => {
        const mark = marks.find((m) => m.mark === name);
        return mark ? ms(mark.at) : undefined;
    };
    const on = markAt("state-on") ?? markAt("outage-begins");
    const off = markAt("state-off") ?? markAt("network-back");
    const phaseOf = (at: number) => (on === undefined || at < on ? "home" : off === undefined || at < off ? "outage" : "back");
    const own = meter.filter((r) => OWN.includes(String(r.purpose)));
    // Calls of the product by phase, purpose and outcome, with the bytes sent and the longest time a call stood.
    const calls: Record<string, Record<string, Record<string, number>>> = { home: {}, outage: {}, back: {} };
    const bytes: Record<string, number> = { home: 0, outage: 0, back: 0 };
    const longest: Record<string, Record<string, number>> = { home: {}, outage: {}, back: {} };
    for (const r of own) {
        const phase = phaseOf(ms(r.start));
        const purpose = String(r.purpose);
        calls[phase][purpose] ??= {};
        calls[phase][purpose].total = (calls[phase][purpose].total ?? 0) + 1;
        const outcome = String(r.outcome);
        calls[phase][purpose][outcome] = (calls[phase][purpose][outcome] ?? 0) + 1;
        bytes[phase] += Number(r.requestBytes ?? 0);
        longest[phase][purpose] = Math.max(longest[phase][purpose] ?? 0, Number(r.ms ?? 0));
    }
    const total = (phase: string) => Object.values(calls[phase]).reduce((s, p) => s + (p.total ?? 0), 0);
    // The same request body sent again (the meter keys a body by its hash).
    const resent = own.filter((r) => r.resendOfSeq !== null).length;
    const turns = (json(join(dir, "turns.json")) as unknown as Rec[] | undefined) ?? [];
    const turnPhase = (t: Rec) => phaseOf(ms(t.at));
    const held = (phase: string) => {
        const of = turns.filter((t) => turnPhase(t) === phase);
        const sorted = of.map((t) => Number(t.ms)).sort((a, b) => a - b);
        const worst = of.reduce<Rec | undefined>((w, t) => (w === undefined || Number(t.ms) > Number(w.ms) ? t : w), undefined);
        return { turns: of.length, errors: of.filter((t) => t.error !== undefined).length, maxMs: sorted.at(-1) ?? null, medianMs: sorted[Math.floor(sorted.length / 2)] ?? null, over1s: sorted.filter((v) => v > 1000).length, slowest: worst ? String(worst.text).slice(0, 50) : null };
    };
    // What the harness turns' requests and tool results show.
    const harness = meter.filter((r) => r.purpose === "harness_turn");
    const tool = (phase: string, name: string, good: RegExp) => {
        const asked = harness.filter((r) => phaseOf(ms(r.start)) === phase && r.toolName === name).length;
        // The result of a call stands in the next request of the same turn.
        const results = harness.filter((r) => phaseOf(ms(r.start)) === phase && typeof r.toolResult0 === "string" && resultOf(String(r.toolResult0)) === name);
        return { asked, answered: results.length, good: results.filter((r) => good.test(String(r.toolResult0))).length, sample: results.find((r) => !good.test(String(r.toolResult0)))?.toolResult0 ?? null };
    };
    const resultOf = (text: string) =>
        text.includes('"action":"create"') || /eidnara_memory|memory action/i.test(text.slice(0, 200))
            ? "eidnara_memory"
            : /Found \d+ results|No results|Memory:|search/i.test(text.slice(0, 400))
              ? "eidnara_search"
              : /Queued|drop/i.test(text.slice(0, 120))
                ? "eidnara_reduce"
                : "bash";
    // A fresh session's first request: by its typed words, or (where the block stands ahead of them) the first request behind the session's opening.
    const driverLines = existsSync(join(dir, "driver.log")) ? readFileSync(join(dir, "driver.log"), "utf8").split("\n") : [];
    const openedAt = ["A2", "A3"].map((name) => {
        const line = driverLines.find((l) => l.includes(` open ${name} = `));
        const m = line ? /\] (\S+Z) /.exec(line) : null;
        return m ? Date.parse(m[1]) : undefined;
    });
    const firstBehind = openedAt.map((at) => (at === undefined ? undefined : harness.find((r) => ms(r.start) >= at)));
    const fresh = (harness.some((r) => /fresh session/.test(String(r.lastUser0))) ? harness.filter((r) => /fresh session/.test(String(r.lastUser0))) : firstBehind.filter((r): r is Rec => r !== undefined)).map((r) => ({ at: phaseOf(ms(r.start)), memBytes: r.memBytes, memRules: r.memRules, twice: r.memRulesTwice, memFacts: r.memFacts }));
    const dumpDir = join(dir, "dump");
    const freshBlocks = existsSync(dumpDir)
        ? readdirSync(dumpDir)
              .filter((name) => /^fresh-\d+\.json$/.test(name))
              .sort((a, b) => Number(a.slice(6, -5)) - Number(b.slice(6, -5)))
              .map((name) => ({ seq: Number(name.slice(6, -5)), ...blockOf(join(dumpDir, name)) }))
        : [];
    const lastSearch = harness.filter((r) => typeof r.toolResult0 === "string" && /zqdb3/.test(String(r.lastUser0 ?? "")) === false && phaseOf(ms(r.start)) === "back" && resultOf(String(r.toolResult0)) === "eidnara_search").at(-1);
    const wholeAtEnd = harness.filter((r) => phaseOf(ms(r.start)) === "outage").at(-2);
    const notices = lines(join(dir, "notices.jsonl"));
    const told: Record<string, number> = {};
    const footers: Record<string, number> = {};
    for (const n of notices) {
        const event = (n.event ?? {}) as Rec;
        const phase = phaseOf(ms(n.at));
        if (event.method === "notify") {
            const text = String(event.message).replace(/\s+/g, " ");
            if (text.startsWith("## Eidnara Status")) continue;
            const key = `${phase} [${String(event.notifyType ?? "info")}] ${text.slice(0, 300)}`;
            told[key] = (told[key] ?? 0) + 1;
        } else if (event.method === "setStatus" && typeof event.statusText === "string" && event.statusKey !== "eidnara") {
            const key = `${phase} ${String(event.statusKey)}: ${String(event.statusText).slice(0, 200)}`;
            footers[key] = (footers[key] ?? 0) + 1;
        } else if (event.type === "tui.toast.show") {
            const p = (event.properties ?? {}) as Rec;
            const text = `${String(p.title ?? "")}: ${String(p.message ?? "")}`.replace(/\s+/g, " ");
            if (text.includes("/eidnara-status was answered")) continue;
            const key = `${phase} [toast ${String(p.variant)}] ${text.slice(0, 300)}`;
            told[key] = (told[key] ?? 0) + 1;
        } else if (event.type === "session.error") {
            const key = `${phase} [session.error] ${JSON.stringify(event.properties).slice(0, 200)}`;
            told[key] = (told[key] ?? 0) + 1;
        }
    }
    const reading = (label: string) => {
        const ledger = json(join(dir, `ledger-${label}.json`));
        if (!ledger) return undefined;
        const sessions = ledger.sessions as Record<string, Rec>;
        const a1 = (sessions.A1 ?? {}) as Rec;
        const status = (a1.sessionStatus ?? {}) as Rec;
        const summarizer = (status.history_summarizer ?? {}) as Rec;
        let rules: string[] = [];
        let rows = 0;
        const perTable: Record<string, unknown> = {};
        const stores = (ledger.stores ?? {}) as Record<string, Record<string, Rec>>;
        for (const [file, tables] of Object.entries(stores))
            for (const [table, value] of Object.entries(tables)) {
                if (file.endsWith("kernel.sqlite") && table === "decisions") {
                    rows = Number(value.rows ?? 0);
                    rules = Object.keys((value.rules ?? {}) as Rec);
                }
                if (value.rules) perTable[`${file.split("/").at(-1)}:${table}`] = Object.keys(value.rules as Rec).length;
            }
        const typed = (list: string[]) => list.filter((k) => !k.endsWith("c")).length;
        return {
            capture: a1.captureStatus,
            segments: status.history_segment_count ?? null,
            summarizerCounters: summarizer.counters ?? null,
            publishFailures: summarizer.consecutive_publish_failures ?? null,
            modelFailures: status.model_failures ?? null,
            usage: status.model_usage ? { session: (status.model_usage as Rec).session, project: (status.model_usage as Rec).project } : null,
            statusLines: a1.statusLines ?? null,
            decisionRows: rows,
            rulesStored: rules.length,
            rulesStoredPlain: typed(rules),
            rulesStoredCorrected: rules.length - typed(rules),
            tablesWithRules: perTable,
            piChildStarts: ledger.piChildStarts ?? null,
            portalMarkerFiles: ledger.portalMarkerFiles ?? null,
        };
    };
    const backOwn = own.filter((r) => phaseOf(ms(r.start)) === "back");
    const order = backOwn.slice(0, 12).map((r) => `${String(r.purpose).replace("history_summarizer_fold", "fold").replace("capture_extraction", "extract").replace("judging_run_sorting", "sort").replace("session_review", "review")}@${off === undefined ? "?" : Math.round((ms(r.start) - off) / 100) / 10}s`);
    const driverLog = existsSync(join(dir, "driver.log")) ? readFileSync(join(dir, "driver.log"), "utf8").split("\n") : [];
    return {
        run,
        outageSeconds: on !== undefined && off !== undefined ? Math.round((off - on) / 1000) : null,
        calls,
        ownCalls: { home: total("home"), outage: total("outage"), back: total("back") },
        ownBytes: bytes,
        longestCallMs: longest,
        resentBodies: resent,
        portalMarkerInRequests: meter.filter((r) => r.portalMarkerInRequest === true).length,
        turns: { home: held("home"), outage: held("outage"), back: held("back") },
        memoryCreate: { outage: tool("outage", "eidnara_memory", /"outcome":"applied"/), back: tool("back", "eidnara_memory", /"outcome":"applied"/) },
        search: { outage: tool("outage", "eidnara_search", /Found [1-9]\d* results/), back: tool("back", "eidnara_search", /Found [1-9]\d* results/) },
        reduce: { outage: tool("outage", "eidnara_reduce", /Queued/) },
        toolResultsWholeNearDayEnd: wholeAtEnd ? `${String(wholeAtEnd.toolResultsWhole)}/${String(wholeAtEnd.toolResults)}` : null,
        fresh,
        freshBlocks,
        lastSearchBack: lastSearch ? String(lastSearch.toolResult0).slice(0, 200) : null,
        told,
        footers,
        waits: driverLog.filter((l) => /waitFold|waitCapture|waitSortingIdle|reviewDrain|restarted|NOT REACHED|PLAN FAILED/.test(l)).map((l) => l.replace(/^\[[^\]]*\] \S+ /, "").slice(0, 140)),
        home: reading("home"),
        outageEnd: reading("outage-end"),
        recovered: reading("recovered"),
        backOrder: order,
        exit: existsSync(join(dir, "driver.out")) ? (/EXIT (\d+)/.exec(readFileSync(join(dir, "driver.out"), "utf8"))?.[1] ?? "running") : "absent",
    };
}

for (const run of runs) console.log(JSON.stringify(summarize(run)));
