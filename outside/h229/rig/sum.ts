// Prints one cell's record in short: bun sum.ts <cell>...
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h229.nEBdg8";
const one = (t: unknown, n = 260): string => String(t ?? "").replace(/\s+/g, " ").slice(0, n);
for (const cell of process.argv.slice(2)) {
    const file = `${S}/out/${cell}.json`;
    if (!existsSync(file)) {
        console.log(`== ${cell}: no record`);
        continue;
    }
    const r = JSON.parse(readFileSync(file, "utf8")) as { steps: Array<Record<string, any>>; fold?: { foldedAtTurn: number; turns: Array<Record<string, any>> }; userFile: unknown; summarizerAnswersProse?: boolean; ended?: string };
    console.log(`\n== ${cell}  user file: ${JSON.stringify(r.userFile).replace(/"\$schema":"[^"]*",?/, "")}${r.summarizerAnswersProse ? "  [the summarizer answers prose]" : ""}${r.ended ? "" : "  [NOT ENDED]"}`);
    for (const s of r.steps) {
        const notices = [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])].filter((t: string) => !/^\[setStatus\]/.test(t));
        const status = [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])].filter((t: string) => /^\[setStatus\]/.test(t)).at(-1);
        let line = `${s.at} ${s.step}`;
        if (s.answered !== undefined) line += `\n     answered[${s.answerHas}]: ${one(s.answered, 330)}`;
        if (s.said !== undefined) line += `\n     said[${s.saidHas ?? ""}]: ${one(String(s.said).replace(/^.*?(\*\*Memory:\*\*|Memory Project|memories of|Eidnara Memory)/s, "$1"), 420)}`;
        if (s.extractorAsked !== undefined) line += `\n     extractor asked ${s.extractorAsked} time(s), named a memory: ${s.extractorNamedAMemory}, waited ${s.waitedMs} ms`;
        if (s.modelWasSent?.length) line += `\n     model was sent: ${s.modelWasSent.map((m: any) => `${m.bytes}b/${m.messages}m block[${m.blockHas}] toolAnswer[${m.toolHas}]${m.summaryInRequest ? " SUMMARY" : ""} -> ${one(m.reply, 70)}`).join(" || ")}`;
        if (s.modelWasSent?.length && /S2 first|S1 hello/.test(s.step)) line += `\n     tools given: ${s.modelWasSent[0].eidnaraTools?.join(",")}\n     block: ${one(s.modelWasSent[0].block, 500)}`;
        if (notices.length) line += `\n     TOLD: ${notices.map((n: string) => one(n, 420)).join(" ## ")}`;
        if (status) line += `\n     footer: ${status}`;
        if (s.calls?.length) line += `\n     other calls: ${s.calls.length}: ${s.calls.slice(0, 4).map((c: string) => one(c, 110)).join(" | ")}`;
        console.log(line);
    }
    if (r.fold) {
        console.log(`   FOLD: summary first in a request at turn ${r.fold.foldedAtTurn}`);
        for (const t of r.fold.turns) console.log(`     turn ${t.turn} ${t.at} answer ${t.answerChars}c ${one(t.answerHead, 60)} | requests ${t.requests.map((q: any) => `${q.bytes}b/${q.messages}m${q.summaryInRequest ? "/S" : ""}`).join(",")} | summarizer ${t.summarizerCalls.length}${t.summarizerCalls.length ? ` (${one(t.summarizerCalls[0], 90)})` : ""} | other ${t.otherCalls.join(",").slice(0, 80)} | ${t.status ?? ""} ${t.toldUnasked?.length ? `TOLD: ${t.toldUnasked.map((n: string) => one(n, 400)).join(" ## ")}` : ""}`);
    }
}
