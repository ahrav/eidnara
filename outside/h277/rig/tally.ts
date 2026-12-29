// Seat h277: per cell, what stood at the cell's end (count of runs), how many runs changed between the read at once and
// the cell's end, and how often the host's server had to be launched again. bun tally.ts
import { readdirSync, readFileSync } from "node:fs";
import { OUT } from "./hands";
const val = (l: string): string => { const m = /^(?:mem_\w+ )?\s*([^:]*): (.*)$/.exec(l.trim()); const v = (/we use (\w+)|to (\w+) next|uses (\w+)/.exec(m?.[2] ?? "") ?? []).slice(1).find(Boolean) ?? "?"; const tag = (m?.[1] ?? "").replace("not in block (written with the memory tool; a search finds it)", "note").replace("no room in block, ", "").replace("block, ", "").replace("not in block, ", ""); return `${tag}=${v}`; };
for (const f of readdirSync(OUT).filter((x) => x.endsWith(".json")).sort()) {
    const r = JSON.parse(readFileSync(`${OUT}/${f}`, "utf8"));
    const ends = new Map<string, number>();
    let flips = 0;
    for (const run of r.runs) {
        const end = (r.listAtCellEnd?.[run.topic] ?? []).map(val).sort().join(" + ") || "(nothing)";
        const once = (run.after.list ?? "").split("\n").filter((l: string) => /^\s+\S/.test(l) && !l.startsWith("- ")).map(val).sort().join(" + ") || "(nothing)";
        ends.set(end, (ends.get(end) ?? 0) + 1);
        if (end !== once) flips += 1;
    }
    console.log(`${r.cell}: ${[...ends.entries()].map(([k, n]) => `${n}x ${k}`).join(" | ")} ; changed between at once and the end: ${flips} ; host relaunches: ${(r.hostRelaunches ?? []).length} ; next-turn told pi ${r.openWindowsNextTurn?.pi.told.length ?? "?"} oc ${r.openWindowsNextTurn?.oc.told.length ?? "?"} ; new told pi ${r.newSession?.pi?.told.length ?? "?"} oc ${r.newSession?.oc?.told.length ?? "?"}`);
}
