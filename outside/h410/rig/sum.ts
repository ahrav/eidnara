// The fingerprint of each cell of seat h410: bun sum.ts [cells...] ; prints one JSON object a cell and writes out/fingerprints.json
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h410.rwXr";
const names = process.argv.slice(2).length > 0 ? process.argv.slice(2) : readdirSync(`${S}/out`).filter((f) => f.endsWith(".json") && !f.startsWith("fingerprints") && !f.startsWith("mx-") && !f.startsWith("ed-")).map((f) => f.slice(0, -5)).sort();
type Step = Record<string, unknown> & { step?: string; turn?: number; session?: string; modelWasSent?: Array<Record<string, unknown>>; ownCalls?: Array<{ caller: string }>; answered?: string; answerHas?: string; said?: string; toldAtOpen?: string[]; toldUnasked?: string[] };
const all: Record<string, unknown> = {};
for (const name of names) {
    const file = `${S}/out/${name}.json`;
    if (!existsSync(file)) continue;
    const c = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown> & { steps: Step[] };
    const turn = (re: RegExp): Step | undefined => c.steps.find((s) => s.turn !== undefined && re.test(s.step ?? ""));
    const first = (s?: Step): Record<string, unknown> | undefined => s?.modelWasSent?.[0];
    const calls: Record<string, number> = {};
    // The hour's own count over the scripted model's whole log of the cell where the hour reached its end; else the turns' own.
    const whole = c.callsByCaller as Record<string, number> | undefined;
    if (whole) Object.assign(calls, whole);
    else for (const s of c.steps) if (s.turn !== undefined) for (const o of s.ownCalls ?? []) calls[o.caller] = (calls[o.caller] ?? 0) + 1;
    const fold = c.fold as { foldedAtLongTurn: number; turns: Array<{ long: number; answerHead: string; requests: Array<Record<string, unknown>>; ownCalls: Array<{ caller: string; bytes: number }>; toldUnasked: string[] }> } | undefined;
    if (!whole) for (const t of fold?.turns ?? []) for (const o of t.ownCalls) calls[o.caller] = (calls[o.caller] ?? 0) + 1;
    const longReq = (fold?.turns ?? []).flatMap((t) => t.requests.map((r) => ({ long: t.long, bytes: Number(r.bytes), tr: Number(r.toolResultBytes), s: Number(r.summaryMarks), block: Number(r.blockBytes), blockHas: String(r.blockHas), has: String(r.requestHas) })));
    const harnessCompaction = (fold?.turns ?? []).find((t) => t.ownCalls.some((o) => /_compaction/.test(o.caller)));
    const refused = (fold?.turns ?? []).filter((t) => t.ownCalls.some((o) => o.caller === "refused-too-long"));
    const afterFirstCut = longReq.find((r, i) => i > 0 && r.bytes < (longReq[i - 1] as { bytes: number }).bytes);
    const status = (re: RegExp): string => String(c.steps.find((s) => re.test(s.step ?? "") && typeof s.said === "string")?.said ?? "");
    const pick = (text: string, re: RegExp): string => text.split("\n").filter((l) => re.test(l)).map((l) => l.trim()).join(" | ");
    const s2 = first(turn(/later session, first message/));
    const s4 = first(turn(/last session, first message/));
    const searches = c.steps.filter((s) => s.turn !== undefined && /^retrieval/.test(s.step ?? ""));
    const writes = c.steps.filter((s) => s.turn !== undefined && /^explicit memory/.test(s.step ?? ""));
    const opened = c.steps.filter((s) => Array.isArray(s.toldAtOpen)).map((s) => `${s.step}: ${(s.toldAtOpen as string[]).filter((t) => !/^\[setStatus\]/.test(t)).join(" ## ")}`);
    all[name] = {
        what: c.what,
        harness: c.harnessVersion,
        setupAsksToFetch: (c.setup as { asksToFetch?: boolean } | undefined)?.asksToFetch,
        setupExit: (c.setup as { exit?: string } | undefined)?.exit,
        eidnaraToolsOffered: (first(turn(/typed rule R1/))?.eidnaraTools as string[] | undefined)?.join(",") ?? "",
        capture: { extractionRequests: calls.memory_capture ?? 0, s2Block: `${s2?.blockBytes ?? "?"}b[${s2?.blockHas ?? ""}]`, s4Block: `${s4?.blockBytes ?? "?"}b[${s4?.blockHas ?? ""}]`, rows: (c.rows as { captureJobs?: string } | undefined)?.captureJobs?.replaceAll("\t", " ").replaceAll("\n", "; ") },
        selection: { blockInFirstRequestOfS2: Number(s2?.blockBytes ?? 0), afterFirstCutOfS3: afterFirstCut ? `turn ${afterFirstCut.long}: block ${afterFirstCut.block}b[${afterFirstCut.blockHas}] request holds[${afterFirstCut.has}]` : "no cut", sortingRequests: calls.memory_classifier ?? 0 },
        summarization: { summarizerRequests: calls.history_summarizer ?? 0, firstSummaryAtLongTurn: fold?.foldedAtLongTurn, harnessCompactionAtLongTurn: harnessCompaction?.long ?? null, harnessCompactionRequests: (calls.pi_compaction ?? 0) + (calls.oc_compaction ?? 0), refusedTooLong: refused.length, largestRequest: Math.max(0, ...longReq.map((r) => r.bytes)), longTurns: fold?.turns.length },
        edit: { ...(c.mark as Record<string, unknown> | undefined), requestsBehindTheMarkThatStillHoldTheOutput: longReq.filter((r) => r.tr > 20000).length, outputLeftAtLongTurn: longReq.find((r) => r.tr < 20000)?.long ?? null },
        retrieval: searches.map((s) => `${(s.step ?? "").slice(0, 11)}: ${s.answerHas || (s.answered ?? "").slice(0, 60)}`),
        explicit: writes.map((s) => /"outcome":"(\w+)"/.exec(s.answered ?? "")?.[1] ?? (s.answered ?? "").slice(0, 60)),
        toldAtOpen: opened,
        toldAtWall: refused[0]?.toldUnasked ?? [],
        wall: c.wall,
        statusS1: pick(status(/^S1 \/eidnara-status/), /HistorySummarizer|Fold|Eidnara makes|\*\*Memory|Daemon applied|no copy|copy/),
        statusS3: pick(status(/^S3 \/eidnara-status/), /Usage|HistorySegments|HistorySummarizer|Eidnara makes|\*\*Memory|Daemon applied|Pending|Last summary/),
        doctorAfterSetup: c.doctorAfterSetup,
        doctorAtEnd: pick(String(c.doctor ?? ""), /WARN|FAIL|Summary/),
        callsByCaller: calls,
    };
}
writeFileSync(`${S}/out/fingerprints.json`, JSON.stringify(all, null, 1));
console.log(JSON.stringify(all, null, 1));
