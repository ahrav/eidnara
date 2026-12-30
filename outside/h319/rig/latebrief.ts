// Seat h319: a late cell in brief: bun latebrief.ts <cell>...
import { readFileSync } from "node:fs";
const cut = (t: unknown, n: number): string => { const s = (typeof t === "string" ? t : JSON.stringify(t ?? "")).replace(/\s+/g, " "); return s.length > n ? `${s.slice(0, n)}…[${s.length}]` : s; };
for (const cell of process.argv.slice(2)) {
    const o = JSON.parse(readFileSync(`/data/tsw/tmp/h319.lLnvYC/out/${cell}.json`, "utf8"));
    console.log(`== ${cell} ended ${o.ended ?? "NO"}`);
    for (const s of o.steps as any[]) {
        const conv = (s.conversation ?? []).map((c: any) => `${c.at} block ${c.blockBytes}b[${c.blockHas}]`).join("; ");
        const own = (s.own ?? []).map((c: any) => `${c.at} ${c.caller}(${c.bytes}b has[${c.requestHas}] -> ${cut(c.reply, 140)})`).join("; ");
        console.log(`${s.at} ${s.session ?? ""} | ${cut(s.step, 110)}${s.typed ? ` | typed: ${cut(s.typed, 60)}` : ""}${conv ? ` | sent: ${conv}` : ""}${own ? ` | own: ${own}` : ""}${s.said ? ` | said: ${cut(s.said, 620)}` : ""}${s.captureJobs !== undefined ? ` | capture jobs: ${cut(s.captureJobs, 200)}` : ""}${s.told?.length ? ` | told: ${cut(s.told, 500)}` : ""}`);
    }
}
