// Seat h319: the fingerprint of each cell of the matrix, read from the records under out/.
//   bun sum16.ts <replicate> [more replicates]   -> writes out/fingerprints-r<replicate>.json and prints a table
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { S } from "./lib";

export const COMBOS = ["1111", "0111", "1011", "1101", "1110", "0011", "0101", "0110", "1001", "1010", "1100", "0001", "0010", "0100", "1000", "0000"];
export const CAPS = ["capture", "select", "summarize", "edit"] as const;
type Sent = { bytes: number; messages: number; blockBytes: number; blockHas: string; block: string | null; summaryMarks: number; summaryAt: string; hintBytes: number; hint: string | null; eidnaraTools: string[]; requestHas: string; historyBytes?: number; tags: string; toolHas: string; textBytes: number; systemBytes: number; reply: string };
type Own = { caller: string; bytes: number; requestHas: string; holdsStoredMemories: boolean; replyHas: string; replySegments?: number; replyBytes?: number };
type Step = { turn?: number; session?: string; step: string; said?: string; answered?: string; answerHas?: string; modelWasSent?: Sent[]; ownCalls?: Own[]; toldUnasked?: string[]; toldAtOpen?: string[]; json?: Record<string, unknown>; typed?: string };
export interface Rec { cell: string; harness: string; combo: string; steps: Step[]; fold?: { foldedAtLongTurn: number; turns: Array<{ long: number; requests: Array<Sent>; ownCalls: Own[]; toldUnasked: string[]; answerHead: string }> }; store?: { byWord: Record<string, Record<string, number>>; tables: Record<string, Record<string, number>> }; rows?: Record<string, string>; piSessions?: Array<{ file: string; bytes: number; types: Record<string, number>; has: Record<string, number> }>; callsByCaller?: Record<string, number>; bytesByCaller?: Record<string, number>; doctor?: string; turns?: number }

export function load(harness: "pi" | "oc", combo: string, rep: string): Rec | undefined {
    const file = `${S}/out/${harness}-${combo}-r${rep}.json`;
    return existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as Rec) : undefined;
}
const RULE_WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor"];
const pick = (text: string, words: string[]): string => words.filter((w) => text.toLowerCase().includes(w)).join(",");

export function fingerprint(r: Rec): Record<string, unknown> {
    const turn = (what: RegExp): Step | undefined => r.steps.find((s) => what.test(s.step) && s.turn !== undefined);
    const first = (what: RegExp): Sent | undefined => turn(what)?.modelWasSent?.[0];
    const conv = r.steps.flatMap((s) => s.modelWasSent ?? []).concat((r.fold?.turns ?? []).flatMap((t) => t.requests));
    const own = r.steps.filter((s) => !/wait:/.test(s.step)).flatMap((s) => s.ownCalls ?? []);
    const waits = r.steps.filter((s) => /wait:/.test(s.step)).flatMap((s) => s.ownCalls ?? []);
    // The waits list every own call of their session from its start, so they hold all of them; the turns' lists are parts of the same.
    const ownAll = waits.length > 0 ? waits : own;
    const by = (caller: string): Own[] => ownAll.filter((c) => c.caller === caller);
    const lists = r.steps.filter((s) => /^S4 \/eidnara-memory-mark list/.test(s.step)).map((s) => s.said ?? "").join("\n");
    const listLines = lists.split("\n").map((l) => l.trim()).filter((l) => /^(block|search|stale|.*):.*/.test(l) && !l.startsWith("/") && !l.startsWith("\"")).filter((l) => /User stated|staging host|release manager|nightly/.test(l));
    const count = /(\d+) memor(?:y|ies) of /.exec(lists)?.[1];
    const status = (which: RegExp): string => (r.steps.find((s) => which.test(s.step))?.said ?? "").replace(/\[notify\] /, "");
    const s4status = status(/^S4 \/eidnara-status/);
    const lastDaemon = [...r.steps].reverse().find((s) => /S4 closed; eidnara daemon status/.test(s.step))?.json as { memory_capture?: Record<string, number> } | undefined;
    const store = r.store?.tables?.["eidnara/context/store.db"] ?? {};
    const kernel = r.store?.tables?.["eidnara/context/kernel/kernel.sqlite"] ?? {};
    const jobs = Object.fromEntries((r.rows?.captureJobs ?? "").split("\n").filter(Boolean).map((l) => l.split("\t")).map((p) => [`${p[0]}-${p[1]}`, `${p[2]} rows, ${p[3]} bytes of text`]));
    const longTurns = r.fold?.turns ?? [];
    const lastLong = longTurns.at(-1)?.requests.at(-1);
    const s3b = first(/the long session behind the restart/);
    const pi = r.piSessions ?? [];
    const blockOf = (s: Sent | undefined): string => (s ? `${s.blockBytes}b[${pick(s.block ?? "", RULE_WORDS)}]` : "no request");
    return {
        cell: r.cell,
        combo: r.combo,
        turns: r.turns,
        calls: r.callsByCaller,
        bytes: r.bytesByCaller,
        capture: {
            calls: by("memory_capture").length,
            callBytes: by("memory_capture").reduce((n, c) => n + c.bytes, 0),
            callsThatHoldStoredMemories: by("memory_capture").filter((c) => c.holdsStoredMemories).length,
            statementChangeCalls: by("statement_change").length,
            jobs,
            jobRows: store.memory_capture_jobs ?? 0,
            daemonCounters: lastDaemon?.memory_capture ? `stored ${lastDaemon.memory_capture.stored}, waiting ${lastDaemon.memory_capture.waiting}, given_up ${lastDaemon.memory_capture.given_up}, refused ${lastDaemon.memory_capture.refused}` : "",
            memoriesListed: count ?? "?",
            listed: listLines.map((l) => l.replace(/\s+/g, " ").slice(0, 120)),
            userStated: pick(listLines.filter((l) => /User stated/.test(l)).join("\n"), RULE_WORDS),
            kernelRows: `observations ${kernel.observations ?? 0}, decisions ${kernel.decisions ?? 0}, objects ${kernel.object_registry ?? 0}, commits ${kernel.commit_log ?? 0}`,
        },
        select: {
            requestsWithBlock: conv.filter((c) => c.blockBytes > 0).length,
            requests: conv.length,
            blockBytesSum: conv.reduce((n, c) => n + c.blockBytes, 0),
            s3first: blockOf(first(/typed rule R4/)),
            s3last: blockOf(first(/typed rule R5/)),
            s3b: blockOf(s3b),
            s2first: blockOf(first(/next morning, first message/)),
            s4first: blockOf(first(/last session, first message/)),
            blockAt: [...new Set(conv.filter((c) => c.blockBytes > 0).map((c) => ((c as unknown as { blockAt?: string }).blockAt ?? "").replace(/ of \d+/, "")))].join(" | "),
            hintRequests: conv.filter((c) => c.hintBytes > 0).length,
            hintBytes: conv.reduce((n, c) => n + c.hintBytes, 0),
            hint: conv.find((c) => c.hintBytes > 0)?.hint?.slice(0, 300) ?? null,
        },
        summarize: {
            calls: by("history_summarizer").length,
            callBytes: by("history_summarizer").reduce((n, c) => n + c.bytes, 0),
            segmentsAnswered: by("history_summarizer").reduce((n, c) => n + (c.replySegments ?? 0), 0),
            callsThatHoldStoredMemories: by("history_summarizer").filter((c) => c.holdsStoredMemories).length,
            callsHoldRuleWords: [...new Set(by("history_summarizer").flatMap((c) => c.requestHas.split(",").filter((w) => RULE_WORDS.includes(w) || w === "saltmarsh")))].sort().join(","),
            segmentRows: store.history_segments ?? 0,
            segmentRowsBySession: (r.rows?.historySegments ?? "").split("\n").filter(Boolean).map((l) => l.split("\t").slice(1).join("/")).join(" ; "),
            piCompactionEntries: pi.reduce((n, p) => n + (p.types.compaction ?? 0), 0),
            piFileSummaryMarks: pi.reduce((n, p) => n + (p.has["SUMMARY-H319"] ?? 0), 0),
            piOwnCompactions: (r.callsByCaller?.pi_compaction ?? 0) + (r.callsByCaller?.oc_compaction ?? 0),
        },
        edit: {
            requestsWithSummary: conv.filter((c) => c.summaryMarks > 0).length,
            foldedAtLongTurn: r.fold?.foldedAtLongTurn ?? -1,
            longTurns: longTurns.length,
            longBytes: longTurns.map((t) => t.requests.at(-1)?.bytes ?? 0).join(","),
            lastLong: lastLong ? `${lastLong.bytes}b m${lastLong.messages} marks${lastLong.summaryMarks}` : "",
            r5: (() => { const q = first(/typed rule R5/); return q ? `${q.bytes}b m${q.messages} marks${q.summaryMarks}` : ""; })(),
            s3b: s3b ? `${s3b.bytes}b m${s3b.messages} marks${s3b.summaryMarks} at ${s3b.summaryAt.replace(/ of \d+/, "")}` : "no request",
            reduceTool: conv.filter((c) => c.eidnaraTools.includes("eidnara_reduce")).length,
            tools: [...new Set(conv.flatMap((c) => c.eidnaraTools))].sort().join(","),
            tags: [...new Set(conv.flatMap((c) => c.tags.split(",").filter(Boolean)))].sort().join(","),
            refused: (r.callsByCaller?.["refused-too-long"] ?? 0),
        },
        status: {
            s4: s4status.split("\n").filter((l) => /Memor|Capture|capture|summar|Summar|fold|compaction|HistorySegments|Boundary|wait/i.test(l)).map((l) => l.trim().slice(0, 260)),
        },
        told: [...new Set(r.steps.flatMap((s) => [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])]).concat(longTurns.flatMap((t) => t.toldUnasked)).filter((t) => !/^\[setStatus\]|^\[setWidget\]|^\[setTitle\]/.test(t)).map((t) => t.replace(/\s+/g, " ").slice(0, 300)))],
        store: { tables: store, kernel, byWord: r.store?.byWord },
    };
}

if (import.meta.main) {
    for (const rep of process.argv.slice(2)) {
        const all: Record<string, unknown> = {};
        for (const h of ["pi", "oc"] as const)
            for (const combo of COMBOS) {
                const r = load(h, combo, rep);
                if (r) all[`${h}-${combo}`] = fingerprint(r);
            }
        writeFileSync(`${S}/out/fingerprints-r${rep}.json`, JSON.stringify(all, null, 1));
        console.log(`replicate ${rep}: ${Object.keys(all).length} cells`);
    }
}
