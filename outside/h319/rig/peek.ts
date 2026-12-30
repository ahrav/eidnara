// Seat h319: one cell's record in short: bun peek.ts <cell> [from step]
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h319.lLnvYC";
const cell = process.argv[2] as string;
const o = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8"));
const cut = (t: unknown, n: number): string => { const s = typeof t === "string" ? t : JSON.stringify(t ?? ""); return s.length > n ? `${s.slice(0, n)}…` : s; };
console.log(`## ${cell} user file: ${JSON.stringify(o.userFile)}`);
for (const [i, s] of (o.steps as any[]).entries()) {
    if (i < Number(process.argv[3] ?? 0)) continue;
    const reqs = (s.modelWasSent ?? []) as any[];
    const own = (s.ownCalls ?? []) as any[];
    const r = reqs.map((q) => `{tools:[${(q.eidnaraTools ?? []).join(",")}] block:${q.blockBytes}b[${q.blockHas}] sum:${q.summaryMarks} has:[${q.requestHas}] reply:${cut(q.reply, 110)}}`).join(" ");
    console.log(`${i} ${s.at ?? ""} ${s.session ?? ""} | ${cut(s.step, 90)}${s.typed ? ` | typed: ${cut(s.typed, 90)}` : ""}${s.answered ? ` | answered: ${cut(s.answered, 260)}` : ""}${s.said ? ` | said: ${cut(s.said, 700)}` : ""}${r ? ` | sent: ${r}` : ""}${own.length ? ` | own: ${own.map((c) => `${c.caller}(${c.bytes}b has:[${c.requestHas}])`).join(",")}` : ""}${s.toldUnasked?.length ? ` | told: ${cut(s.toldUnasked, 500)}` : ""}${s.toldAtOpen?.length ? ` | toldAtOpen: ${cut(s.toldAtOpen, 500)}` : ""}${s.state ? ` | ${s.state} ${s.waitedMs}ms` : ""}`);
}
if (o.fold) console.log(`fold: at long turn ${o.fold.foldedAtLongTurn}; ${cut(o.fold.turns?.map((t: any) => t.requests?.map((q: any) => `${q.bytes}b sum:${q.summaryMarks}`)), 500)}`);
