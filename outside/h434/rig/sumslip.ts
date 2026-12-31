// Seat h434: one row a cell from out/<cell>.json: bun sumslip.ts [cells...] writes out/rows.json and prints a short line a cell.
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { S } from "./lib";

type Step = Record<string, unknown>;
const names = process.argv.slice(2).length > 0 ? process.argv.slice(2) : readdirSync(`${S}/out`).filter((f) => /^(pi|oc)-.*\.json$/.test(f)).map((f) => f.replace(/\.json$/, "")).sort();
const rows: Record<string, unknown>[] = [];
const uniq = (list: string[]): string[] => [...new Set(list)];
const cut = (t: string, n: number): string => (t.length > n ? `${t.slice(0, n)}…` : t);
for (const name of names) {
    const file = `${S}/out/${name}.json`;
    if (!existsSync(file)) continue;
    const o = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
    const steps = (o.steps ?? []) as Step[];
    const sentOf = (session: string): Array<Record<string, unknown>> => steps.filter((s) => s.session === session && Array.isArray(s.modelWasSent)).flatMap((s) => s.modelWasSent as Array<Record<string, unknown>>);
    const first = (session: string): Record<string, unknown> | undefined => sentOf(session)[0];
    const tools = (session: string): string => {
        const all = uniq(sentOf(session).flatMap((r) => (r.eidnaraTools as string[]) ?? []).filter((t) => t.startsWith("eidnara_")).map((t) => t.replace("eidnara_", ""))).sort();
        return all.join(",") || "none";
    };
    const calls = (o.callsByCaller ?? {}) as Record<string, number>;
    const fold = o.fold as { foldedAtLongTurn?: number; turns?: Array<{ requests?: Array<{ eidnaraTools?: string[]; bytes?: number }>; answerHead?: string }> } | undefined;
    const longTurns = fold?.turns ?? [];
    const lastLong = longTurns.at(-1)?.requests?.at(-1);
    const told = uniq(steps.filter((s) => Array.isArray(s.toldAtOpen)).flatMap((s) => (s.toldAtOpen as string[]).filter((t) => !/^\[setStatus\]/.test(t))));
    const toldUnasked = uniq(steps.flatMap((s) => ((s.toldUnasked as string[]) ?? [])).concat(longTurns.flatMap((t) => ((t as { toldUnasked?: string[] }).toldUnasked ?? []))));
    const footer = uniq(steps.filter((s) => Array.isArray(s.lines)).flatMap((s) => (s.lines as string[]).map((l) => l.replace(/eidnara: [\d.]+[KM]? \(\d+%\)/, "eidnara: N (P%)"))));
    const statuses = steps.filter((s) => typeof s.typed === "string" && /eidnara-status/.test(s.typed as string)).map((s) => ({ session: s.session, said: String(s.said ?? "") }));
    const statusLines = (said: string): string[] => said.split("\n").filter((l) => /\*\*Memory:\*\*|Fold [Aa]uthority|On disk|Plugin startup|Daemon applied|config|Config|eidnara\.jsonc|warning|Warning|not read|invalid|summar|Summar|capture|Capture|block|hint|compaction|Compaction|NO ANSWER|error|Error|unknown command|not found/.test(l)).map((l) => cut(l.trim(), 420));
    const s2 = first("s2");
    const s4 = first("s4");
    const rowsOf = (o.rows ?? {}) as Record<string, string>;
    rows.push({
        cell: name,
        slip: o.slip,
        harness: o.harness,
        wants: o.wants,
        wrote: o.wrote,
        ended: Boolean(o.ended),
        toolsS1: tools("s1"),
        toolsS3: uniq(longTurns.flatMap((t) => (t.requests ?? []).flatMap((r) => r.eidnaraTools ?? [])).filter((t) => t.startsWith("eidnara_")).map((t) => t.replace("eidnara_", ""))).sort().join(",") || tools("s3"),
        capture: calls.memory_capture ?? 0,
        change: calls.statement_change ?? 0,
        order: calls.block_order ?? 0,
        summarizer: calls.history_summarizer ?? 0,
        harnessCompaction: (calls.pi_compaction ?? 0) + (calls.oc_compaction ?? 0),
        refusedTooLong: calls["refused-too-long"] ?? 0,
        foldedAt: fold?.foldedAtLongTurn ?? null,
        longTurns: longTurns.length,
        lastLongBytes: lastLong?.bytes ?? null,
        blockS2: s2 ? `${s2.blockBytes}${s2.blockHas ? ` [${s2.blockHas}]` : ""}` : "no request",
        blockS4: s4 ? `${s4.blockBytes}${s4.blockHas ? ` [${s4.blockHas}]` : ""}` : "no request",
        hintBytes: Math.max(0, ...["s1", "s2", "s3", "s4"].flatMap((x) => sentOf(x).map((r) => Number(r.hintBytes ?? 0)))),
        reduce: o.mark ? `${(o.mark as { toolOffered?: boolean }).toolOffered ? "offered" : "not offered"}/${(o.mark as { called?: boolean }).called ? "called" : "not called"}` : "no mark step",
        captureJobs: (rowsOf.captureJobs ?? "").replaceAll("\t", " ").replaceAll("\n", " | "),
        segments: (rowsOf.historySegments ?? "").split("\n").filter(Boolean).map((l) => l.split("\t")[1]).join("+") || "0",
        search: steps.filter((s) => typeof s.step === "string" && /^retrieval/.test(s.step as string)).map((s) => (/Found (\d+) result/.exec(String(s.answered ?? ""))?.[1] ?? (/NO SUCH TOOL/.test(String(s.answered ?? "")) ? "no tool" : "0"))).join(","),
        memoryTool: steps.filter((s) => typeof s.step === "string" && /^explicit memory/.test(s.step as string)).map((s) => (/"outcome":"(\w+)"/.exec(String(s.answered ?? ""))?.[1] ?? (/NO SUCH TOOL/.test(String(s.answered ?? "")) ? "no tool" : cut(String(s.answered ?? ""), 60)))).join(","),
        toldAtOpen: told.map((t) => cut(t, 900)),
        toldUnasked: toldUnasked.map((t) => cut(t, 600)).slice(0, 8),
        footer,
        status: statuses.map((s) => ({ session: s.session, lines: statusLines(s.said) })),
        doctorBehindSlip: String(o.doctorBehindSlip ?? ""),
        doctorAtEnd: String(o.doctor ?? "").split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).map((l) => cut(l.trim(), 700)),
        setupAgain: o.setupAgain ?? null,
        fileChangedBySetupAgain: o.userFileBehindSetupAgain !== undefined && o.userFileBehindSetupAgain !== o.userFileBehindSlip,
        fileAtEndChanged: o.userFileAtEnd !== undefined && o.userFileAtEnd !== (o.userFileBehindSetupAgain ?? o.userFileBehindSlip),
        daemonLog: o.daemonLogConfigLines ?? [],
        pluginLog: o.pluginLogConfigLines ?? [],
        seconds: o.ended ? Math.round((Date.parse(o.ended as string) - Date.parse(o.began as string)) / 1000) : null,
    });
}
writeFileSync(`${S}/out/rows.json`, JSON.stringify(rows, null, 1));
for (const r of rows) console.log(`${String(r.cell).padEnd(18)} ${r.wants} tools[${r.toolsS1}] cap=${r.capture} ord=${r.order} sum=${r.summarizer} fold@${r.foldedAt} blk2=${r.blockS2} blk4=${r.blockS4} red=${r.reduce} srch=${r.search} mem=${r.memoryTool} told=${(r.toldAtOpen as string[]).length} ${r.ended ? "" : "NOT ENDED"}`);
