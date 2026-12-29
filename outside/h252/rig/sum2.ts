// One day's record in a few lines: bun sum2.ts <cell>...   (seat h252)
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
    const lastBy = (re: RegExp): Step | undefined => [...steps].reverse().find((s) => re.test(String(s.step)));
    console.log(`\n== ${cell}: turns ${o.turns}; ended ${o.ended ? "yes" : "NO"}; file ${JSON.stringify({ memory: o.userFile.memory, compaction: o.userFile.compaction })}; switch: ${o.harnessSwitch}; calls ${JSON.stringify(o.callsByCaller)}`);
    const turns = steps.filter((x) => x.turn !== undefined);
    const tools = [...new Set(turns.map((s) => (s.modelWasSent?.at(-1)?.eidnaraTools ?? []).join(",")))];
    console.log(` tools listed (distinct over the day): ${tools.join(" || ")}; system names S1: [${(turns[0]?.modelWasSent?.[0]?.systemNames ?? []).join(",")}]`);
    console.log(` capture calls by turn: ${turns.map((s) => { const cap = (s.ownCalls ?? []).filter((c: Step) => c.caller === "memory_capture"); return `t${s.turn}:${cap.length}${cap.some((c: Step) => /"memories":\[\{/.test(c.reply)) ? "m" : ""}${cap.some((c: Step) => /replaces/.test(c.reply)) ? "r" : ""}`; }).join(" ")}`);
    for (const s of turns.filter((x) => /tool write|correction by the tool|search|next morning/.test(String(x.step)))) {
        const last = s.modelWasSent?.at(-1);
        console.log(` t${s.turn} ${String(s.step).slice(0, 44)}: "${one(s.answered, 330)}" | block [${last?.blockHas ?? ""}] toolHas [${last?.toolHas ?? ""}]`);
    }
    const r5 = turns.find((x) => /R5/.test(String(x.step)));
    console.log(` R5 request: block [${r5?.modelWasSent?.at(-1)?.blockHas}], summary ${r5?.modelWasSent?.at(-1)?.summaryInRequest}, bytes ${r5?.modelWasSent?.at(-1)?.bytes}`);
    for (const s of steps.filter((x) => /wait:/.test(String(x.step)))) {
        const calls: Step[] = s.ownCalls ?? [];
        const n: Record<string, number> = {};
        for (const c of calls) if (c.caller !== "refused-host") n[c.caller] = (n[c.caller] ?? 0) + 1;
        const sum = calls.filter((c) => c.caller === "history_summarizer");
        console.log(` ${String(s.step).slice(0, 8)} own calls ${JSON.stringify(n)}${sum.length ? `; summarizer requests held [${[...new Set(sum.flatMap((c) => String(c.requestHas).split(",")))].join(",")}], memories in them ${sum.map((c) => c.holdsMemories).join(",")}; answers held [${[...new Set(sum.flatMap((c) => String(c.replyHas).split(",")))].join(",")}]` : ""}`);
    }
    const long: Step[] = o.fold?.turns ?? [];
    console.log(` fold: at long turn ${o.fold?.foldedAtLongTurn} of ${long.length}; request bytes ${long.map((t) => t.requests?.at(-1)?.bytes).join(",")}; answers ${long.map((t) => (String(t.answerHead).startsWith("NO ANSWER") ? "NONE" : t.answerChars)).join(",")}${long.some((t) => t.answerChars < 1000) ? `; short answer: ${one(long.find((t) => t.answerChars < 1000)?.answerHead, 200)}` : ""}`);
    const told = [...new Set(steps.flatMap((s) => [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])]).concat(long.flatMap((t) => t.toldUnasked ?? [])).filter((t: string) => !/^\[setStatus\]/.test(t)))];
    console.log(` told unasked (${told.length}): ${one(told.join(" || "), 1400)}`);
    for (const re of [/^S1 \/eidnara-memory-mark list/, /^S1 \/eidnara-status/, /^S3 \/eidnara-status/, /^S2 \/eidnara-memory-mark list/, /^S2 \/eidnara-status/, /^S2 closed/]) {
        const s = lastBy(re);
        if (!s) continue;
        const said = String(s.said ?? "");
        const isList = /list/.test(String(s.step));
        const lines = said.split("\n").map((l) => l.trim()).filter((l) => (isList ? /memories of|^- mem_|block:|not in block|search|disabled|off|No memor|Nothing|Error|error/i.test(l) : /\*\*Memory|Memories:|apture|disabled|is off|turned off|enabled|Fold Authority|On disk|Daemon applied|Summaries of|wait|Error|error|Search admission/.test(l)) && !/^(Find one|Take one|Next page|\/eidnara|"block")/.test(l));
        console.log(` ${String(s.step).slice(0, 28)} [${s.saidHas ?? ""}] (${said.length} chars): ${one(lines.join(" / "), isList ? 900 : 800)}`);
    }
    const store = o.store?.byWord ?? {};
    const group = (f: string): string => (/store\.db/.test(f) ? "S" : /kernel\.sqlite/.test(f) ? "K" : /artifacts/.test(f) ? "A" : f.replace(/^eidnara\//, ""));
    console.log(` store (S store.db, K kernel.sqlite, A kernel artifacts): ${Object.entries(store).map(([w, files]) => { const g: Record<string, number> = {}; for (const [f, n] of Object.entries(files as Record<string, number>)) g[group(f)] = (g[group(f)] ?? 0) + n; return `${w} ${Object.entries(g).map(([k, v]) => `${k}${v}`).join(" ")}`; }).join(" | ")}`);
    console.log(` doctor: ${one(String(o.doctor ?? "").split("\n").filter((l: string) => /WARN|FAIL|disabled|capture is|memory\.|compaction\.|is off/i.test(l)).join(" / "), 900)}`);
}
