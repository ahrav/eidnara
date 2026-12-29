// Seat h277: over all cells, how often each answer was given to a hand, by surface. bun counts.ts -> out/counts.txt
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { OUT, S } from "./hands";
const surface = (act: string): string => (act.startsWith("typed") ? "typed sentence" : act.startsWith("eidnara_memory") ? `eidnara_memory ${/"action":"(\w+)"/.exec(act)?.[1]}` : act.startsWith("/eidnara-memory-mark") ? `/eidnara-memory-mark ${act.split(" ")[1]}` : act.includes("erase-record") ? "erase-record" : act.includes("--seed") ? `seed ${act.split("--seed ")[1]?.split(" ")[0]}` : act.slice(0, 30));
const kind = (a: string): string => {
    if (/"outcome":"applied"/.test(a)) return "applied";
    if (/Error: memory not found or not visible/.test(a)) return "Error: memory not found or not visible from this project: <id>";
    if (/Error: The object was superseded/.test(a)) return "Error: The object was superseded; read again and target its replacement. Re-read <id> with eidnara_memory get, then retry.";
    if (/Error: The object was retracted/.test(a)) return "Error: The object was retracted; read again and choose a live object. Re-read <id> with eidnara_memory get, then retry.";
    if (/rests on the user's own statement/.test(a)) return "Error: This memory rests on the user's own statement or on an approval [...]";
    if (/^Noted\.$/.test(a.trim())) return "Noted.";
    const mark = /Eidnara Memory: ([A-Za-z ]+)/.exec(a);
    if (mark) return `Eidnara Memory: ${mark[1]?.trim()}${/Commit Refused/.test(a) ? " / The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)" : /Not Applied/.test(a) ? " / <id> is an earlier version of <id> [...] To mark the newest version, run: [...]" : /Disposition (\w+ -> \w+)/.test(a) ? ` / Disposition ${/Disposition (\w+ -> \w+)/.exec(a)?.[1]}` : ""}`;
    const pending = /"cause":"(\w+)".*"state":"pending"/.exec(a);
    if (pending) return `exit 1, {"cause":"${pending[1]}","state":"pending"}`;
    if (/"state":"done"/.test(a)) return `exit 0, "state":"done"`;
    if (/^exit 0 \| stdout: \{"object_id"/.test(a)) return "exit 0, object_id and revision";
    const no = /seeding (\w+) \(([^)]*)\)/.exec(a);
    if (no) return `seeding ${no[1]} (${no[2]}); nothing was written`;
    return a.replace(/mem_[0-9a-f]{32}/g, "<id>").replace(/\s+/g, " ").slice(0, 120);
};
// `bun counts.ts` counts the 37 cell runs of the first filing (out/counts.txt); `bun counts.ts all` the later cells too (out/counts-all.txt).
const ALL = process.argv[2] === "all";
const LATE = ["contest-mark-settle-v2", "corr-erase-correct", "corr-correct-reject", "finding-revise-archive", "plan-erase-change"];
const tally = new Map<string, number>();
const byCell = new Map<string, Map<string, number>>();
for (const f of readdirSync(OUT).filter((x) => x.endsWith(".json") && !x.includes(".new-") && !x.includes("-proto") && (ALL || !LATE.some((name) => x.startsWith(name))))) {
    const record = JSON.parse(readFileSync(`${OUT}/${f}`, "utf8")) as { cell: string; runs: Array<{ a: { act: string; answer: string }; b: { act: string; answer: string } }> };
    for (const run of record.runs ?? [])
        for (const side of [run.a, run.b]) {
            const key = `${surface(side.act)} => ${kind(side.answer)}`;
            tally.set(key, (tally.get(key) ?? 0) + 1);
            const cell = byCell.get(key) ?? new Map<string, number>();
            cell.set(record.cell, (cell.get(record.cell) ?? 0) + 1);
            byCell.set(key, cell);
        }
}
const lines = [...tally.entries()].sort().map(([k, n]) => `${String(n).padStart(4)}  ${k}\n        cells: ${[...(byCell.get(k) ?? new Map()).entries()].map(([c, m]) => `${c} ${m}`).join(", ")}`);
writeFileSync(`${S}/out/${ALL ? "counts-all" : "counts"}.txt`, `${lines.join("\n")}\n`);
console.log(lines.join("\n"));
