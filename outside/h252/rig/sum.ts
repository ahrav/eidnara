// Reads one day's record in short: bun sum.ts <cell>...   (seat h252)
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
type Step = Record<string, any>;
const one = (t: unknown, n = 300): string => String(t ?? "").replace(/\s*\n\s*/g, " / ").slice(0, n);
for (const cell of process.argv.slice(2)) {
    let o: Record<string, any>;
    try {
        o = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8"));
    } catch {
        console.log(`== ${cell}: no record`);
        continue;
    }
    const steps: Step[] = o.steps;
    const by = (re: RegExp): Step | undefined => steps.find((s) => re.test(String(s.step)));
    const lastBy = (re: RegExp): Step | undefined => [...steps].reverse().find((s) => re.test(String(s.step)));
    console.log(`\n== ${cell}: turns ${o.turns}; ended ${o.ended ? "yes" : "NO"}; user file ${JSON.stringify({ memory: o.userFile.memory, compaction: o.userFile.compaction })}; harness switch: ${o.harnessSwitch}`);
    console.log(`calls by caller: ${JSON.stringify(o.callsByCaller)}`);
    const hello = by(/^hello/);
    const first = hello?.modelWasSent?.[0];
    console.log(`S1 first request: ${first?.bytes} bytes; tools [${(first?.eidnaraTools ?? []).join(",")}]; system names [${(first?.systemNames ?? []).join(",")}]; block ${first?.block ? "yes" : "no"}; told at open ${JSON.stringify(by(/^S1 opened/)?.toldAtOpen ?? []).slice(0, 500)}; told ${JSON.stringify(hello?.toldUnasked ?? []).slice(0, 400)}`);
    for (const s of steps.filter((x) => x.turn !== undefined)) {
        const cap = (s.ownCalls ?? []).filter((c: Step) => c.caller === "memory_capture");
        const other = (s.ownCalls ?? []).filter((c: Step) => c.caller !== "memory_capture" && c.caller !== "refused-host" && c.caller !== "title");
        const last = s.modelWasSent?.at(-1);
        console.log(` t${s.turn} ${s.step}: answered "${one(s.answered, 260)}" | capture calls ${cap.length}${cap.length ? ` (named a memory: ${cap.filter((c: Step) => /"memories":\[\{/.test(c.reply)).length}; replaces: ${cap.filter((c: Step) => /replaces/.test(c.reply)).length})` : ""}${other.length ? ` | other own calls: ${other.map((c: Step) => c.caller).join(",")}` : ""} | request: tools [${(last?.eidnaraTools ?? []).join(",")}], block has [${last?.blockHas ?? ""}], summary ${last?.summaryInRequest}, hint ${last?.hint}${s.toldUnasked?.length ? ` | told: ${one(JSON.stringify(s.toldUnasked), 500)}` : ""}`);
    }
    for (const s of steps.filter((x) => /wait:/.test(String(x.step)))) {
        const calls: Step[] = s.ownCalls ?? [];
        const n: Record<string, number> = {};
        for (const c of calls) n[c.caller] = (n[c.caller] ?? 0) + 1;
        console.log(` ${s.step}: waited ${s.waitedMs} ms; own calls ${JSON.stringify(n)}; summarizer requests held [${[...new Set(calls.filter((c) => c.caller === "history_summarizer").flatMap((c) => String(c.requestHas).split(",")))].join(",")}] memories in them: ${calls.filter((c) => c.caller === "history_summarizer").map((c) => c.holdsMemories).join(",")}; summarizer answers held [${[...new Set(calls.filter((c) => c.caller === "history_summarizer").flatMap((c) => String(c.replyHas).split(",")))].join(",")}]`);
    }
    console.log(` fold: at long turn ${o.fold?.foldedAtLongTurn}; long turns ${o.fold?.turns?.length}; request bytes ${(o.fold?.turns ?? []).map((t: Step) => t.requests?.at(-1)?.bytes).join(",")}; answers ${(o.fold?.turns ?? []).map((t: Step) => (String(t.answerHead).startsWith("NO ANSWER") ? "NONE" : t.answerChars)).join(",")}; told ${one(JSON.stringify((o.fold?.turns ?? []).flatMap((t: Step) => t.toldUnasked)), 700)}`);
    const noAnswer = (o.fold?.turns ?? []).find((t: Step) => String(t.answerHead).startsWith("NO ANSWER") || t.answerChars < 1000);
    if (noAnswer) console.log(` a long turn without its answer: long ${noAnswer.long}: ${one(noAnswer.answerHead, 300)}`);
    for (const re of [/^S1 \/eidnara-memory-mark list/, /^S1 \/eidnara-status/, /^S1 closed/, /^S3 \/eidnara-status/, /^S2 \/eidnara-memory-mark list/, /^S2 \/eidnara-status/, /^S2 closed/]) {
        const s = lastBy(re);
        if (!s) continue;
        const said = String(s.said ?? "");
        const lines = said.split("\n").map((l) => l.trim()).filter((l) => /memor|capture|Capture|folds|Fold|ompaction|summar|Summar|wait|disabled|off\b|enabled|^- mem_|block:|not in block|search/i.test(l) && !/^(Find one|Take one|Next page|\/eidnara)/.test(l));
        console.log(` ${s.step} [holds: ${s.saidHas ?? ""}]: ${one(lines.join(" / "), /list/.test(String(s.step)) ? 1500 : 1300)}`);
    }
    const store = o.store?.byWord ?? {};
    const group = (f: string): string => (/store\.db/.test(f) ? "store.db" : /kernel\.sqlite/.test(f) ? "kernel.sqlite" : /artifacts/.test(f) ? "kernel artifacts" : f.replace(/^eidnara\//, ""));
    console.log(` store (${o.store?.filesRead} files): ${Object.entries(store).map(([w, files]) => { const g: Record<string, number> = {}; for (const [f, n] of Object.entries(files as Record<string, number>)) g[group(f)] = (g[group(f)] ?? 0) + n; return `${w}: ${Object.entries(g).map(([k, v]) => `${k} ${v}`).join(", ")}`; }).join(" | ")}`);
    console.log(` doctor: ${one(String(o.doctor ?? "").split("\n").filter((l: string) => /WARN|FAIL|disabled|capture|memory\.|compaction|fold/i.test(l)).join(" / "), 1200)}`);
}
