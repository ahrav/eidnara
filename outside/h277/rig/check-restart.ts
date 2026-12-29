// Seat h277: is each cell's restart run answered as a run in which the second hand came well behind the first?
import { readdirSync, readFileSync } from "node:fs";
import { OUT } from "./hands";
const cls = (a: string): string => (/"outcome":"applied"/.test(a) ? "applied" : /Error: ([^.;:]*)/.exec(a)?.[1] ?? /Eidnara Memory: ([A-Za-z ]+)/.exec(a)?.[1]?.trim() ?? /seeding \w+ \(([^)]*)\)/.exec(a)?.[1] ?? (/^exit 0 \| stdout: \{"object_id"/.test(a) ? "seed ok" : /"state":"(\w+)"/.exec(a)?.[1] ?? a.trim().slice(0, 20)));
const val = (l: string): string => (/we use (\w+)|to (\w+) next|uses (\w+)/.exec(l) ?? []).slice(1).find(Boolean) ?? "?";
let same = 0;
let other = 0;
for (const f of readdirSync(OUT).filter((x) => x.endsWith(".json")).sort()) {
    const r = JSON.parse(readFileSync(`${OUT}/${f}`, "utf8"));
    const sig = (run: { topic: string; a: { answer: string }; b: { answer: string } }): string => `${cls(run.a.answer)} | ${cls(run.b.answer)} | ${(r.listAtCellEnd?.[run.topic] ?? []).map(val).sort().join("+") || "-"}`;
    const restart = r.runs.find((x: { restart: boolean }) => x.restart);
    const behind = r.runs.filter((x: { restart: boolean; delta: number }) => !x.restart && x.delta >= 250).map(sig);
    const ok = behind.includes(sig(restart));
    if (ok) same += 1; else other += 1;
    if (!ok) console.log(`${r.cell}: restart [${sig(restart)}] vs behind [${[...new Set(behind)].join(" ; ")}]`);
}
console.log(`restart run equal to a run with the second hand 250 ms or more behind: ${same} cells; not equal: ${other}`);
