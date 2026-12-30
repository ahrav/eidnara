// Seat h319: a hand cell in brief: bun handbrief.ts <cell>...
import { readFileSync } from "node:fs";
const cut = (t: unknown, n: number): string => { const s = (typeof t === "string" ? t : JSON.stringify(t ?? "")).replace(/\s+/g, " "); return s.length > n ? `${s.slice(0, n)}…[${s.length}]` : s; };
for (const cell of process.argv.slice(2)) {
    const o = JSON.parse(readFileSync(`/data/tsw/tmp/h319.lLnvYC/out/${cell}.json`, "utf8"));
    console.log(`== ${cell} (${o.variant}) ended ${o.ended ? "yes" : "NO"} store files by word: ${JSON.stringify(o.storeFilesByWord ?? {})}`);
    for (const s of o.steps as any[]) {
        const conv = (s.conversation ?? []).map((c: any) => `block ${c.blockBytes}b[${c.blockHas}] request[${c.requestHas}]`).join("; ");
        const own = (s.own ?? []).map((c: any) => `${c.caller}[${c.requestHas}]`).join(",");
        console.log(`${s.at ?? ""} ${s.session ?? ""} | ${cut(s.step, 70)}${s.answered ? ` | answered: ${cut(s.answered, Number(process.env.ANS ?? 420))}` : ""}${conv ? ` | sent: ${conv}` : ""}${own ? ` | own: ${own}` : ""}${s.said ? ` | said: ${cut(s.said, Number(process.env.SAID ?? 600))}` : ""}${s.deploy !== undefined ? ` | ${s.deploy} ${s.prefix} ${s.vendor}` : ""}`);
    }
}
