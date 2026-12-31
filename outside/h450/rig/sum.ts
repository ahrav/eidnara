// Seat h450: one row a cell from out/<cell>.json into out/rows.json, and the table of door by setting as markdown.
//   bun sum.ts
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { S } from "./lib";

const CELLS = ["all", "cap", "sel", "sum", "edit", "none"].flatMap((s) => [`serve-${s}`, `acp-${s}`]);
type Step = Record<string, unknown> & { step?: string; session?: string; modelWasSent?: Array<Record<string, unknown>>; ownCalls?: Array<{ caller: string; requestHas: string }>; toldUnasked?: string[]; toldAtOpen?: string[]; said?: string; saidBytes?: number; answered?: string };
const rows: Array<Record<string, unknown>> = [];
for (const cell of CELLS) {
    const file = `${S}/out/${cell}.json`;
    if (!existsSync(file)) continue;
    const o = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown> & { steps: Step[]; callsBySessionAndCaller?: Record<string, Record<string, number>>; fold?: { foldedAtLongTurn: number; turns: Array<{ requests: Array<Record<string, unknown>>; ownCalls: Array<{ caller: string }> }> }; mark?: { toolOffered: boolean; called: boolean; answered: string }; rows?: Record<string, string> };
    const steps = o.steps;
    const calls = o.callsBySessionAndCaller ?? {};
    const hour = ["s1", "s2", "s3", "s3b", "s4"];
    const count = (caller: string, sessions = hour): number => sessions.reduce((n, s) => n + (calls[s]?.[caller] ?? 0), 0);
    const first = (session: string): Record<string, unknown> | undefined => steps.find((s) => s.session === session && (s.modelWasSent?.length ?? 0) > 0)?.modelWasSent?.[0];
    const step = (re: RegExp, session?: string): Step | undefined => steps.find((s) => re.test(String(s.step ?? "")) && (session === undefined || s.session === session));
    const s1 = first("s1");
    const s2 = first("s2");
    const s4 = first("s4");
    const again = first("s3b");
    const allSent = steps.flatMap((s) => s.modelWasSent ?? []);
    const told = steps.flatMap((s) => [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])]);
    const status = steps.filter((s) => /\/eidnara-status$/.test(String(s.step ?? "")));
    const list = steps.filter((s) => /\/eidnara-memory-mark list$/.test(String(s.step ?? "")));
    const answerBytes = (s: Step): number => {
        const said = String(s.said ?? "");
        if (said.startsWith("{") && said.includes('"agentText"')) return Buffer.byteLength((JSON.parse(said) as { agentText: string }).agentText);
        return Buffer.byteLength(said);
    };
    const attach = steps.filter((s) => /attached/.test(String(s.step ?? "")));
    const create = step(/explicit memory 1/);
    const revise = step(/explicit memory 2/);
    const r1 = step(/retrieval 1/);
    const r2 = step(/retrieval 2/);
    const r3 = step(/retrieval 3/);
    const r4 = step(/retrieval 4/);
    const q2 = step(/the question for R1 \(/, "s2");
    const q4 = step(/the question for R1 again/, "s4");
    rows.push({
        cell,
        door: o.door,
        setting: o.setting,
        bits: o.bits,
        toolsInFirstRequest: ((s1?.eidnaraTools as string[]) ?? []).join(" "),
        extractionRequests: count("memory_capture"),
        extractionRequestsP0: calls.p0?.memory_capture ?? 0,
        summarizerRequests: count("history_summarizer"),
        otherOwnCallers: [...new Set(hour.flatMap((s) => Object.keys(calls[s] ?? {})))].filter((c) => !["conversation", "refused-host", "memory_capture", "history_summarizer", "title"].includes(c)).join(" "),
        blockS1: `${s1?.blockBytes ?? "?"} [${s1?.blockHas ?? ""}]`,
        blockS2: `${s2?.blockBytes ?? "?"} [${s2?.blockHas ?? ""}]`,
        blockS4: `${s4?.blockBytes ?? "?"} [${s4?.blockHas ?? ""}]`,
        hintBytesMax: Math.max(0, ...allSent.map((r) => Number(r.hintBytes ?? 0))),
        foldedAtLongTurn: o.fold?.foldedAtLongTurn ?? "?",
        longTurns: o.fold?.turns.length ?? 0,
        summaryMarksMax: Math.max(0, ...allSent.map((r) => Number(r.summaryMarks ?? 0)), ...(o.fold?.turns ?? []).flatMap((t) => t.requests.map((r) => Number(r.summaryMarks ?? 0)))),
        lastLongRequestBytes: o.fold?.turns.at(-1)?.requests.at(-1)?.bytes ?? "?",
        reduce: o.mark ? `${o.mark.toolOffered ? "offered" : "not offered"}, ${o.mark.called ? "called" : "not called"}: ${o.mark.answered.replace(/TOOL SAID: ?(§\d+§)? ?/, "").slice(0, 70)}` : "?",
        toolOutputBehindMark: (() => {
            const turns = o.fold?.turns ?? [];
            const t1 = turns[0]?.requests.at(-1);
            return t1 ? `${t1.toolResultBytes} bytes of tool results in long turn 1 [${t1.toolHas}]` : "?";
        })(),
        openedAgain: again ? `${again.bytes} b, block ${again.blockBytes} [${again.blockHas}], summaries ${again.summaryMarks}` : "?",
        memoryCreate: /"outcome":"applied"/.test(String(create?.answered ?? "")) ? "applied" : String(create?.answered ?? "?").slice(0, 60),
        memoryRevise: /"outcome":"applied"/.test(String(revise?.answered ?? "")) ? "applied" : String(revise?.answered ?? "?").slice(0, 60),
        search1FindsTheMemory: /tamarisk/.test(String(r1?.answered ?? "")),
        search2FindsTheTypedRule: /ostrava/.test(String(r2?.answered ?? "")),
        search3FindsTheRevision: /wolfsbane/.test(String(r3?.answered ?? "")),
        search4FindsTheLongSessionsRule: /quillcheck/.test(String(r4?.answered ?? "")),
        questionS2: `${/ostrava/.test(String(q2?.answered ?? "")) ? "ostrava" : "-"}`,
        questionS4: `${["ostrava", "plovdiv"].filter((w) => String(q4?.answered ?? "").includes(w)).join("+") || "-"}`,
        statusAnswerBytes: status.map(answerBytes).join(","),
        listAnswerBytes: list.map(answerBytes).join(","),
        commandErrors: [...new Set([...status, ...list].map((s) => /"message":"([^"]*)"/.exec(String(s.said ?? ""))?.[1]).filter(Boolean))].join(" | "),
        toldUnasked: told.length,
        toldWords: [...new Set(told)].map((t) => t.slice(0, 160)).join(" | "),
        attachmentsAskedOfExtraction: attach.length === 0 ? "(no attachment at this door)" : attach.map((s) => [...new Set((s.ownCalls ?? []).filter((c) => c.caller === "memory_capture").flatMap((c) => c.requestHas.split(",")).filter((w) => ["kestrelbox", "moonrake", "orlaith"].includes(w)))].join("+") || "none").join("; "),
        captureRowsAtEnd: String(o.rows?.captureJobs ?? "?").replaceAll("\t", " ").replaceAll("\n", " / "),
        historySegments: String(o.rows?.historySegments ?? "").split("\t").slice(1, 3).join(" segments, ") || "0",
        projects: String(o.projects ?? "").replace(/^.*repo\s+/, ""),
        doctor: String(o.doctor ?? "").replace(/[│\s]+Summary: /, ""),
        doctorBehindOwnChange: String(o.doctorBehindOwnChange ?? "").split("\n").filter((l) => /WARN|FAIL/.test(l)).map((l) => l.replace(/^[│\s]+/, "").slice(0, 200)).join(" | "),
    });
}
writeFileSync(`${S}/out/rows.json`, JSON.stringify(rows, null, 1));
const head = ["cell", "tools in the first request", "extraction requests (hour)", "summarizer requests", "block bytes S1 / S2 / S4 [words]", "hint bytes", "folded at long turn (of)", "summary marks", "reduce", "opened again", "memory tool create / revise", "searches 1-4 find", "question S2 / S4", "status answer bytes", "list answer bytes", "told unasked", "memories stored"];
const lines = [`| ${head.join(" | ")} |`, `|${head.map(() => "---").join("|")}|`];
for (const r of rows) lines.push(`| ${[`${r.cell} (${r.bits})`, r.toolsInFirstRequest, r.extractionRequests, r.summarizerRequests, `${r.blockS1} / ${r.blockS2} / ${r.blockS4}`, r.hintBytesMax, `${r.foldedAtLongTurn} (${r.longTurns})`, r.summaryMarksMax, r.reduce, r.openedAgain, `${r.memoryCreate} / ${r.memoryRevise}`, [r.search1FindsTheMemory, r.search2FindsTheTypedRule, r.search3FindsTheRevision, r.search4FindsTheLongSessionsRule].map((b) => (b ? "y" : "n")).join(""), `${r.questionS2} / ${r.questionS4}`, r.statusAnswerBytes, r.listAnswerBytes, r.toldUnasked, r.projects].join(" | ")} |`);
writeFileSync(`${S}/out/table-1.md`, `${lines.join("\n")}\n`);
console.log(lines.join("\n"));
