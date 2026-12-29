// Seat h293: one probe's record as lines: bun psum.ts <cell> [from turn]
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h293.fyB2Cg";
const cell = process.argv[2] as string;
const fromTurn = Number(process.argv[3] ?? 7);
const out = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8")) as { turns: Array<{ turn: number; typed: string; answered: string; toldUnasked: string[]; requests: Array<Record<string, unknown>> }>; steps: Array<Record<string, unknown>>; store?: unknown };
const line = (r: Record<string, unknown>): string => `     ${String(r.caller).padEnd(16)} ${String(r.tokens).padStart(6)} tok msgs ${String(r.messages).padStart(3)} heavy ${String(r.heavy).padStart(2)} tagged ${String(r.tagged).padStart(2)} cached ${String(r.cachedTokens).padStart(6)} ${r.reduceOffered ? "R" : "-"} outputs[${r.outputs}] | ${String(r.reply).slice(0, 100)}`;
console.log(`== ${cell}`);
for (const t of out.turns) {
    const before = out.steps.filter((s) => s.beforeTurn === t.turn && s.step !== "/eidnara-status" && !String(s.step).startsWith("the product") && s.step !== "eidnara daemon stop");
    for (const s of before) {
        console.log(`  ** ${s.step}: ${JSON.stringify({ said: s.said, state: s.state, told: s.told, stopped: s.stopped, toldAtOpen: s.toldAtOpen, record: s.record }).slice(0, 900)}`);
        for (const r of (s.requests as Array<Record<string, unknown>> | undefined) ?? []) console.log(line(r));
    }
    if (t.turn < fromTurn) continue;
    console.log(`  T${t.turn} ${t.typed} => ${t.answered.slice(0, 110).replaceAll("\n", " ")}`);
    for (const r of t.requests) console.log(line(r));
    for (const told of t.toldUnasked) console.log(`     TOLD ${told.slice(0, 400)}`);
}
for (const s of out.steps.filter((s) => (s.beforeTurn as number) >= out.turns.length)) {
    if (s.step === "/eidnara-status") console.log(`  status: ${String(s.said).split("\n").filter((l) => /Boundary|HistorySegments|Pending|Pass reasons|fold authority|Compaction:|applied|Firings/.test(l)).join(" ## ").slice(0, 1200)}`);
    else {
        console.log(`  ** ${s.step}: ${JSON.stringify({ said: s.said }).slice(0, 300)}`);
        for (const r of (s.requests as Array<Record<string, unknown>> | undefined) ?? []) console.log(line(r));
    }
}
console.log(`  store: ${JSON.stringify(out.store)}`);
