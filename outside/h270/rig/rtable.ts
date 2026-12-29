// Seat h270: one line a step of a cell's record. bun rtable.ts <cell>...
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h270.MAVagl";
for (const cell of process.argv.slice(2)) {
    const o = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8")) as { steps: Array<Record<string, any>> };
    console.log(`== ${cell}`);
    for (const s of o.steps) {
        const req = (s.requests ?? []).map((r: any) => `${(r.reply ?? "").slice(0, 14).replace(/\n/g, " ")}[b:${r.blockHas} t:${r.lastToolHas}]`).join(" ; ");
        console.log(`${s.at} ${s.step} | ${s.surface ?? ""} | list:${s.listHas ?? ""} gw:${s.has ?? ""} res:${s.resultHas ?? ""} | proj:${s.statusProject ?? ""} | ${req} ${s.error ? `ERROR ${String(s.error).slice(0, 300)}` : ""} ${s.said ? String(s.said).slice(0, 80).replace(/\n/g, " ") : ""} ${s.identity ?? ""}`);
    }
}
