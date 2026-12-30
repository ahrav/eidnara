// Seat h331: the fingerprint of each cell's hour, from out/<cell>.json: bun sum.ts <replicate> > out/fingerprints-r<replicate>.json
import { existsSync, readFileSync } from "node:fs";
import { S } from "./lib";

const rep = process.argv[2] ?? "1";
const COMBOS = ["1111", "1110", "1101", "1100", "1011", "1010", "1001", "1000", "0111", "0110", "0101", "0100", "0011", "0010", "0001", "0000"];
type Step = Record<string, any>;
const all: Record<string, unknown> = {};
for (const h of ["pi", "oc"])
    for (const combo of COMBOS) {
        const cell = `${h}-${combo}-r${rep}`;
        const file = `${S}/out/${cell}.json`;
        if (!existsSync(file)) {
            all[cell] = { missing: true };
            continue;
        }
        const o = JSON.parse(readFileSync(file, "utf8")) as Record<string, any>;
        const steps = o.steps as Step[];
        const by = (name: string): Step | undefined => steps.find((s) => s.step === name);
        const starts = (prefix: string): Step | undefined => steps.find((s) => typeof s.step === "string" && s.step.startsWith(prefix));
        const status = (n: string): string => String(by(`${n} /eidnara-status`)?.said ?? "");
        const line = (text: string, re: RegExp): string => text.split("\n").find((l) => re.test(l))?.trim() ?? "";
        const firstBlock = (s: Step | undefined): string => {
            const r = (s?.modelWasSent ?? [])[0] as Step | undefined;
            return r ? `${r.blockBytes}:${r.blockHas}` : "no request";
        };
        const tools = (s: Step | undefined): string => (((s?.modelWasSent ?? [])[0] as Step | undefined)?.eidnaraTools ?? []).join(",");
        const found = (s: Step | undefined): string => {
            const a = String(s?.answered ?? "");
            const n = /Found (\d+) result/.exec(a)?.[1];
            return `${a.startsWith("NO SUCH TOOL") ? "no tool" : n ? `found ${n}` : /No results/.test(a) ? "found 0" : a.slice(0, 40)} [${s?.answerHas ?? ""}]`;
        };
        const outcome = (s: Step | undefined): string => {
            const a = String(s?.answered ?? "");
            return a.startsWith("NO SUCH TOOL") ? "no tool" : `${/"outcome":"(\w+)"/.exec(a)?.[1] ?? a.slice(0, 60)}${/"served":"(\w+)"/.exec(a) ? ` (${/"served":"(\w+)"/.exec(a)?.[1]})` : ""}`;
        };
        const list = String(by("S4 /eidnara-memory-mark list")?.said ?? "");
        const st = { s1: status("S1"), s2: status("S2"), s3: status("S3"), s4: status("S4") };
        const turns = (o.fold?.turns ?? []) as Step[];
        const lastWith = turns.filter((t) => (t.requests as Step[]).some((r) => String(r.toolHas).includes("saltmarsh"))).at(-1)?.long ?? 0;
        const told = [...new Set(steps.flatMap((s) => [...(s.toldAtOpen ?? []), ...(s.toldUnasked ?? [])] as string[]).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 700)))];
        const footers = [...new Set(steps.filter((s) => Array.isArray(s.lines)).flatMap((s) => s.lines as string[]).map((l) => l.replace(/eidnara: [\d.,K-]+ \([\d-]+%?\)/, "eidnara: N (P%)")))];
        const doctor = String(o.doctor ?? "");
        all[cell] = {
            combo,
            harness: h,
            turns: o.turns,
            setupAgain: o.setupAgain ? String(o.setupAgain).split("\n").filter((l: string) => /HistorySummarizer:|Compaction:|exit/.test(l)).join(" | ").replace(/\s+/g, " ") : "",
            openCodeCompaction: o.openCodeFile ? (/"compaction":\s*\{[^}]*\}/.exec(String(o.openCodeFile))?.[0] ?? "") : "",
            statusCompaction: { s1: line(st.s1, /^\*\*Compaction/), s3: line(st.s3, /^\*\*Compaction/), s4: line(st.s4, /^\*\*Compaction/) },
            statusMemory: { s1: line(st.s1, /^\*\*Memory/).slice(0, 900), s3: line(st.s3, /^\*\*Memory/).slice(0, 900), s4: line(st.s4, /^\*\*Memory/).slice(0, 900) },
            statusMemories: { s1: line(st.s1, /^- Memories:/), s4: line(st.s4, /^- Memories:/) },
            statusFold: [line(st.s4, /^- On disk:/), line(st.s4, /^- Plugin startup:/), line(st.s4, /^- Daemon applied/)].filter(Boolean),
            statusPending: { s3: line(st.s3, /^- Pending:/), s4: line(st.s4, /^- Pending:/) },
            statusTail: line(st.s3, /Reclaimable/),
            statusSearch: line(st.s4, /Search admission/),
            statusCalls: st.s4.split("\n").filter((l) => /calls?,|Not counted|Model calls of/.test(l)).join(" | ").slice(0, 700),
            statusNames: { inject: /auto_inject|project-memory|block/i.test(st.s4), hint: /auto_search|hint/i.test(st.s4), reduce: /reduce|drop/i.test(st.s4) },
            statusBytes: { s1: st.s1.length, s4: st.s4.length },
            told,
            footers,
            doctorLines: doctor.split("\n").filter((l) => /WARN|FAIL/.test(l) || /auto_capture|auto_inject|auto_search|compaction|summar|fold|capture|block/i.test(l)).map((l) => l.trim().slice(0, 600)),
            calls: o.callsByCaller,
            captureJobs: o.rows?.captureJobs,
            historySegments: o.rows?.historySegments,
            listHead: line(list, /memor(y|ies) of|No memor/).slice(0, 200),
            listBlockLines: list.split("\n").filter((l) => /^\s+block:/.test(l)).length,
            listOtherLines: list.split("\n").filter((l) => /^\s+(not in block|search)/.test(l)).map((l) => l.trim().slice(0, 160)),
            listSaysInject: line(list, /auto_inject/).slice(0, 300),
            given: { s1first: firstBlock(starts("hello")), s2first: firstBlock(starts("later session, first message")), s3first: firstBlock(starts("typed rule R4")), s4first: firstBlock(starts("last session, first message")) },
            toolsOffered: { s1: tools(starts("hello")), s3: tools(starts("typed rule R4")) },
            memoryCreate: outcome(starts("explicit memory 1")),
            memoryRevise: outcome(starts("explicit memory 2")),
            search: { stagingS1: found(starts("retrieval 1")), deployS1: found(starts("retrieval 2")), askS2: found(starts("the question for R1 (")), askS4: found(starts("the question for R1 again")), stagingS4: found(starts("retrieval 3")), linterS4: found(starts("retrieval 4")) },
            mark: { offered: o.mark?.toolOffered, called: o.mark?.called, answered: String(o.mark?.answered ?? "").slice(0, 160) },
            foldedAt: o.fold?.foldedAtLongTurn,
            longTurns: turns.length,
            outputLastSeenAtLongTurn: lastWith,
            dropMarksMax: Math.max(0, ...turns.flatMap((t) => (t.requests as Step[]).map((r) => Number(r.dropMarks ?? 0)))),
            summaryRequests: turns.flatMap((t) => t.requests as Step[]).filter((r) => Number(r.summaryMarks) > 0).length,
            lastRequestBytes: (turns.at(-1)?.requests as Step[] | undefined)?.at(-1)?.bytes,
            noAnswers: steps.filter((s) => String(s.answered ?? "").startsWith("NO ANSWER")).length + turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length,
            wordsInStore: Object.fromEntries(Object.entries((o.store?.byWord ?? {}) as Record<string, Record<string, number>>).filter(([w]) => ["ostrava", "plovdiv", "zq17", "quillcheck", "saltmarsh", "tamarisk", "wolfsbane"].includes(w)).map(([w, files]) => [w, Object.entries(files).map(([f, n]) => `${f.replace("eidnara/context/", "")}:${n}`).join(" ")])),
        };
    }
console.log(JSON.stringify(all, null, 1));
