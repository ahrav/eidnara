// Seat h293: one cell's day as rows, a request a row: bun sum.ts <cell> [full]
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h293.fyB2Cg";
const cell = process.argv[2] as string;
const full = process.argv[3] === "full";
const out = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8")) as { turns: Array<{ turn: number; typed: string; answered: string; toldUnasked: string[]; requests: Array<Record<string, unknown>> }>; steps: Array<Record<string, unknown>> };
let sumTokens = 0;
let sumCached = 0;
let sumUncached = 0;
let conv = 0;
const own: Record<string, { n: number; tokens: number }> = {};
console.log(`cell ${cell}`);
console.log("turn typed | caller tokens msgs heavy dropped tagged cached uncached | reply / answer");
for (const t of out.turns) {
    for (const r of t.requests) {
        const caller = String(r.caller);
        if (caller === "conversation") {
            conv += 1;
            sumTokens += Number(r.tokens);
            sumCached += Number(r.cachedTokens);
            sumUncached += Number(r.uncachedTokens);
        } else {
            own[caller] ??= { n: 0, tokens: 0 };
            own[caller].n += 1;
            own[caller].tokens += Number(r.tokens);
        }
        if (caller === "memory_capture" && !full) continue;
        console.log(`${String(t.turn).padStart(2)} ${t.typed.padEnd(13)} | ${caller.padEnd(14)} ${String(r.tokens).padStart(6)} ${String(r.messages).padStart(3)} h${r.heavy} d${r.dropped} t${r.tagged} c${String(r.cachedTokens).padStart(6)} u${String(r.uncachedTokens).padStart(6)} ${r.reduceOffered ? "R" : "-"} | ${String(r.reply).slice(0, 110)}${caller === "conversation" && full ? ` | first: ${String(r.first).slice(0, 80).replaceAll("\n", " ")}` : ""}`);
    }
    console.log(`   => ${t.answered.slice(0, 100).replaceAll("\n", " ")}`);
    for (const told of t.toldUnasked) console.log(`   TOLD ${told.slice(0, 220)}`);
}
console.log(`conversation requests ${conv}; tokens sent ${sumTokens}; cached (shared prefix) ${sumCached}; uncached ${sumUncached}`);
console.log(`own calls: ${Object.entries(own).map(([k, v]) => `${k} ${v.n} (${v.tokens} tokens)`).join("; ")}`);
for (const s of out.steps) if (s.step !== "opened") console.log(`step: ${JSON.stringify(s).slice(0, full ? 3000 : 300)}`);
