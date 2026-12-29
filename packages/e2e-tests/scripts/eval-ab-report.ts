import { writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { estimatedUsd, loadRun, PRICE_NOTE, readJsonl } from "../src/ab-eval/results";

interface TurnRow {
    arm: string;
    session: number;
    turn: number;
    kind: string;
    ms: number;
    error: string | null;
    scriptMismatch: number;
    forwardedMainCalls: number;
    harnessRss: number | null;
    harnessCpuMs: number | null;
    hostRss: number | null;
    hostCpuMs: number | null;
    factId?: string;
    factKind?: string;
    scope?: string;
    expected?: string;
    answer?: string;
    grade?: string;
}

interface Call {
    arm: string;
    role: string;
    caller: string;
    turn: string | null;
    status: number;
    ms: number;
    firstByteMs: number | null;
    inputTokens: number;
    outputTokens: number;
    cacheReadTokens: number;
    cacheWriteTokens: number;
    estimatedInputTokens: number;
    retries?: number;
    delivered?: { answer: boolean; stale: boolean; inLastUser: boolean };
    toolsUsed?: string[];
}

function pct(values: number[], p: number): number {
    if (values.length === 0) return 0;
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.min(sorted.length - 1, Math.ceil((p / 100) * sorted.length) - 1)] as number;
}

function binomTwoSided(k: number, n: number): number {
    if (n === 0) return 1;
    const lo = Math.min(k, n - k);
    let tail = 0;
    let c = 1;
    for (let i = 0; i <= n; i++) {
        if (i > 0) c = (c * (n - i + 1)) / i;
        if (i <= lo) tail += c;
    }
    return Math.min(1, (2 * tail) / 2 ** n);
}

function main(): void {
    const out = resolve(process.argv[2] ?? join(tmpdir(), "ab-eval/runs/latest"));
    const lines: string[] = [`# A/B report: ${out}`, ""];
    const { model, arms, turnsByArm, callsByArm } = loadRun<TurnRow, Call>(out);
    lines.push(`Model: ${model ?? "unrecorded"}. ${PRICE_NOTE}`, "");

    lines.push(
        "## Accuracy by fact kind (correct/total; s=stale a=abstained w=wrong f=failed)",
        "",
    );
    const kinds = [
        ...new Set(
            [...turnsByArm.values()]
                .flat()
                .filter((r) => r.kind === "probe")
                .map((r) => `${r.factKind}/${r.scope}`),
        ),
    ].sort();
    lines.push(
        `| kind/scope | ${arms.join(" | ")} |`,
        `| --- | ${arms.map(() => "---").join(" | ")} |`,
    );
    for (const k of [...kinds, "ALL"]) {
        const cells = arms.map((arm) => {
            const rows = (turnsByArm.get(arm) ?? []).filter(
                (r) => r.kind === "probe" && (k === "ALL" || `${r.factKind}/${r.scope}` === k),
            );
            const c = (g: string) => rows.filter((r) => r.grade === g).length;
            return `${c("correct")}/${rows.length} (s${c("stale")} a${c("abstained")} w${c("wrong")} f${c("failed")})`;
        });
        lines.push(`| ${k} | ${cells.join(" | ")} |`);
    }
    // A probe asks for the value alone, and the grade asks only whether the value stands in the answer: an answer that
    // lists every value it was shown is graded as one that names the right one, so the count of such answers is printed.
    const VALUE = /\b(?:INC-|E-)?\d{5}\b|\b[a-z]+-[a-z]+-\d{2}\b/gi;
    for (const arm of arms) {
        const probes = (turnsByArm.get(arm) ?? []).filter((r) => r.kind === "probe");
        const listing = probes.filter(
            (r) => new Set((r.answer ?? "").match(VALUE) ?? []).size > 1,
        ).length;
        if (listing > 0) {
            lines.push(
                `- ${arm}: ${listing} of ${probes.length} answers name more than one value of an answer's shape`,
            );
        }
    }
    lines.push("");

    lines.push("## Paired on/off (same probe, same world)", "");
    // An arm of the keyed tools is held against the harness alone as an arm of Eidnara is.
    for (const onArm of arms.filter((arm) => /-(on(raw)?|keyed)$/.test(arm))) {
        const harness = onArm.split("-")[0] as string;
        const on = turnsByArm.get(onArm);
        const off = turnsByArm.get(`${harness}-off`);
        if (!on || !off) continue;
        const offBy = new Map(off.filter((r) => r.kind === "probe").map((r) => [r.factId, r]));
        let both = 0;
        let onlyOn = 0;
        let onlyOff = 0;
        let neither = 0;
        const regressions: string[] = [];
        for (const r of on.filter((x) => x.kind === "probe")) {
            const o = offBy.get(r.factId);
            if (!o) continue;
            const a = r.grade === "correct";
            const b = o.grade === "correct";
            if (a && b) both++;
            else if (a) onlyOn++;
            else if (b) {
                onlyOff++;
                regressions.push(
                    `${r.factId} (${r.factKind}/${r.scope}) on=${r.grade} "${(r.answer ?? "").slice(0, 80).replace(/\n/g, " ")}"`,
                );
            } else neither++;
        }
        lines.push(
            `- ${onArm} vs ${harness}-off: both=${both} on-only=${onlyOn} off-only=${onlyOff} neither=${neither}; exact McNemar p=${binomTwoSided(onlyOn, onlyOn + onlyOff).toFixed(4)}`,
        );
        for (const reg of regressions) lines.push(`  - regression: ${reg}`);
        // The test can print no p below 2 x 0.5^d for d discordant probes, so a small run has a floor that a reader
        // would else take for a weak effect.
        const discordant = onlyOn + onlyOff;
        lines.push(
            `  - ${discordant} discordant of ${both + discordant + neither} probes; the least p that ${discordant} discordant probes can give is ${Math.min(1, 2 * 0.5 ** discordant).toFixed(4)}`,
        );
    }
    // Two arms of one harness and one memory are the same arm twice, so their disagreement is what the run's own noise
    // makes of a comparison: `pi-on` and `pi-onraw` are such a pair since the daemon asks for no temperature.
    const twins: [string, string][] = [
        ["pi-on", "pi-onraw"],
        ["pi-on", "pi-on2"],
        ["pi-off", "pi-off2"],
        ["oc-on", "oc-on2"],
        ["oc-off", "oc-off2"],
    ];
    for (const [first, second] of twins) {
        const a = turnsByArm.get(first);
        const b = turnsByArm.get(second);
        if (!a || !b) continue;
        const byFact = new Map(b.filter((r) => r.kind === "probe").map((r) => [r.factId, r]));
        const counts = { both: 0, first: 0, second: 0, neither: 0 };
        for (const r of a.filter((x) => x.kind === "probe")) {
            const o = byFact.get(r.factId);
            if (!o) continue;
            const [x, y] = [r.grade === "correct", o.grade === "correct"];
            counts[x && y ? "both" : x ? "first" : y ? "second" : "neither"]++;
        }
        lines.push(
            `- ${first} vs ${second} (the same arm twice): both=${counts.both} ${first}-only=${counts.first} ${second}-only=${counts.second} neither=${counts.neither}`,
        );
    }
    lines.push("");

    lines.push("## Delivery diagnosis for eidnara-on misses", "");
    for (const arm of arms.filter((a) => /-on(raw)?$/.test(a))) {
        const calls = callsByArm.get(arm) ?? [];
        for (const r of (turnsByArm.get(arm) ?? []).filter(
            (x) => x.kind === "probe" && x.grade !== "correct" && x.factKind !== "abstain",
        )) {
            const key = `${r.session}:${r.turn}`;
            const probeCalls = calls.filter((c) => c.turn === key && c.caller === "main");
            const first = probeCalls[0]?.delivered;
            const any = probeCalls.some((c) => c.delivered?.answer);
            const tools = [...new Set(probeCalls.flatMap((c) => c.toolsUsed ?? []))];
            lines.push(
                `- ${arm} ${r.factId} ${r.factKind}/${r.scope} grade=${r.grade} initialContext=${first?.answer ?? "?"} afterTools=${any} stale=${probeCalls.some((c) => c.delivered?.stale)} tools=[${tools.join(",")}]`,
            );
        }
    }
    lines.push("");

    // The diagnosis above lists the misses of the arms with memory. This table holds every probe of every arm, so a
    // value that was delivered and answered right, a replaced value beside it, and an arm without memory all stand in it.
    lines.push("## Delivery at the first request of each probe (every arm)", "");
    lines.push(
        "| arm | probes with a value | value in the request | replaced value in the request | right with a replaced value in view |",
        "| --- | --- | --- | --- | --- |",
    );
    for (const arm of arms) {
        const calls = callsByArm.get(arm) ?? [];
        const firsts = (turnsByArm.get(arm) ?? [])
            .filter((r) => r.kind === "probe" && r.factKind !== "abstain")
            .map((r) => ({
                row: r,
                first: calls.find((c) => c.turn === `${r.session}:${r.turn}` && c.caller === "main")
                    ?.delivered,
            }));
        const count = (keep: (x: (typeof firsts)[number]) => boolean) => firsts.filter(keep).length;
        lines.push(
            `| ${arm} | ${firsts.length} | ${count((x) => x.first?.answer === true)} | ${count((x) => x.first?.stale === true)} | ${count((x) => x.first?.stale === true && x.row.grade === "correct")} |`,
        );
    }
    lines.push("");

    lines.push("## Latency (ms)", "");
    lines.push(
        "| arm | work p50 | p95 | p99 | max | >1s | >5s | probe p50 | probe p95 | errors | mismatches |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    );
    for (const arm of arms) {
        const rows = turnsByArm.get(arm) ?? [];
        const work = rows.filter((r) => r.kind !== "probe").map((r) => r.ms);
        const probes = rows.filter((r) => r.kind === "probe").map((r) => r.ms);
        lines.push(
            `| ${arm} | ${pct(work, 50)} | ${pct(work, 95)} | ${pct(work, 99)} | ${Math.max(0, ...work)} | ${work.filter((m) => m > 1000).length} | ${work.filter((m) => m > 5000).length} | ${pct(probes, 50)} | ${pct(probes, 95)} | ${rows.filter((r) => r.error).length} | ${rows.reduce((s, r) => s + r.scriptMismatch, 0)} |`,
        );
    }
    // A percentile of few turns is one turn: the rank says which, so that a reader does not take it for a tail.
    const rank = (n: number, p: number) => Math.max(1, n - Math.ceil((p / 100) * n) + 1);
    for (const arm of arms.slice(0, 1)) {
        const rows = turnsByArm.get(arm) ?? [];
        const work = rows.filter((r) => r.kind !== "probe").length;
        const probes = rows.length - work;
        lines.push(
            "",
            `Each arm has ${work} work turns and ${probes} probes: p95 is the turn of rank ${rank(work, 95)} from the slowest and p99 that of rank ${rank(work, 99)}; probe p95 is the probe of rank ${rank(probes, 95)} from the slowest.`,
        );
    }
    lines.push("");

    lines.push("## Work-turn stalls (turns that waited on a model call)", "");
    for (const arm of arms) {
        const calls = callsByArm.get(arm) ?? [];
        const rows = (turnsByArm.get(arm) ?? []).filter(
            (r) => r.kind !== "probe" && r.forwardedMainCalls > 0,
        );
        const byCaller = new Map<string, number>();
        let ownMs = 0;
        for (const r of rows) {
            const key = `${r.session}:${r.turn}`;
            for (const c of calls.filter(
                (x) => x.turn === key && x.role === "main" && x.caller !== "main_scripted",
            )) {
                byCaller.set(c.caller, (byCaller.get(c.caller) ?? 0) + 1);
                ownMs += c.ms;
            }
        }
        // The turns' whole time is no wait where a call ran beside the turn, as the product's capture does: the
        // calls' own time bounds what any turn can have waited.
        lines.push(
            `- ${arm}: ${rows.length} work turns waited; total wait ${Math.round(rows.reduce((s, r) => s + r.ms, 0) / 1000)}s; max ${Math.max(0, ...rows.map((r) => r.ms))}ms; callers ${JSON.stringify(Object.fromEntries(byCaller))}; the calls' own time ${Math.round(ownMs)}ms`,
        );
    }
    lines.push("");

    lines.push("## Model calls and tokens", "");
    lines.push(
        "| arm | caller | calls | input | output | cacheRead | cacheWrite | est $ | p50 ms | retries | errors |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    );
    for (const arm of arms) {
        const calls = (callsByArm.get(arm) ?? []).filter((c) => c.caller !== "main_scripted");
        const callers = [...new Set(calls.map((c) => `${c.role}/${c.caller}`))].sort();
        let armCost = 0;
        for (const caller of callers) {
            const cs = calls.filter((c) => `${c.role}/${c.caller}` === caller);
            const sum = (f: (c: Call) => number) => cs.reduce((s, c) => s + f(c), 0);
            const cost = estimatedUsd(cs);
            armCost += cost;
            lines.push(
                `| ${arm} | ${caller} | ${cs.length} | ${sum((c) => c.inputTokens)} | ${sum((c) => c.outputTokens)} | ${sum((c) => c.cacheReadTokens)} | ${sum((c) => c.cacheWriteTokens)} | ${cost.toFixed(2)} | ${Math.round(
                    pct(
                        cs.map((c) => c.ms),
                        50,
                    ),
                )} | ${sum((c) => c.retries ?? 0)} | ${cs.filter((c) => c.status !== 200).length} |`,
            );
        }
        lines.push(`| ${arm} | TOTAL | | | | | | ${armCost.toFixed(2)} | | | |`);
    }
    // Two kinds of request are in no row above: those of the work turns, which the gateway answers itself and records
    // without tokens, and those that ended before their usage arrived. Their size is known as the gateway's estimate.
    lines.push("");
    for (const arm of arms) {
        const all = callsByArm.get(arm) ?? [];
        const scripted = all.filter((c) => c.caller === "main_scripted");
        const cut = all.filter((c) => c.caller !== "main_scripted" && c.status !== 200);
        const estimated = (cs: Call[]) => cs.reduce((s, c) => s + (c.estimatedInputTokens ?? 0), 0);
        lines.push(
            `- ${arm}: ${scripted.length} requests of work turns answered by the script, estimated input ${estimated(scripted)} tokens, not billed and in no row above; ${cut.length} calls ended without usage, estimated input ${estimated(cut)} tokens, in no row above`,
        );
    }
    lines.push("");

    lines.push("## Context the model saw at probe time (tokens on the first probe request)", "");
    for (const arm of arms) {
        const calls = callsByArm.get(arm) ?? [];
        const firsts = (turnsByArm.get(arm) ?? [])
            .filter((r) => r.kind === "probe")
            .map((r) =>
                calls.find((c) => c.turn === `${r.session}:${r.turn}` && c.caller === "main"),
            )
            .filter((c): c is Call => c !== undefined)
            .map((c) => c.inputTokens + c.cacheReadTokens + c.cacheWriteTokens);
        lines.push(`- ${arm}: p50=${pct(firsts, 50)} max=${Math.max(0, ...firsts)}`);
    }
    lines.push("");

    lines.push("## Resources", "");
    lines.push(
        "| arm | harness RSS max MB | harness RSS last MB | host RSS max MB | host CPU s | harness disk MB | eidnara disk MB | closures disk MB |",
        "| --- | --- | --- | --- | --- | --- | --- | --- |",
    );
    for (const arm of arms) {
        const rows = turnsByArm.get(arm) ?? [];
        const sessions = readJsonl<{
            disk: { harness: number; eidnara: number; closures: number };
        }>(join(out, "results", arm, "sessions.jsonl"));
        const last = sessions[sessions.length - 1]?.disk;
        const mb = (b: number) => (b / 1e6).toFixed(0);
        lines.push(
            `| ${arm} | ${mb(Math.max(0, ...rows.map((r) => r.harnessRss ?? 0)))} | ${mb(rows[rows.length - 1]?.harnessRss ?? 0)} | ${mb(Math.max(0, ...rows.map((r) => r.hostRss ?? 0)))} | ${(Math.max(0, ...rows.map((r) => r.hostCpuMs ?? 0)) / 1000).toFixed(0)} | ${mb(last?.harness ?? 0)} | ${mb(last?.eidnara ?? 0)} | ${mb(last?.closures ?? 0)} |`,
        );
    }
    lines.push("");
    const report = lines.join("\n");
    writeFileSync(join(out, "report.md"), report);
    console.log(report);
}

main();
