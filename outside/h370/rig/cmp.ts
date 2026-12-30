// Seat h370, after seat h342's cmp.ts: two dumps of dump.ts laid side by side: bun cmp.ts <names.json> <before> <after> [<detail>]
// names.json: { "<label>": { "hex": ["<scope hex>", ...], "mark": "<regex source>" }, ... }. A row is labelled by every
// workspace whose scope hex, mark, or an id (mem_, dec_, and the like) that stands in a row beside that scope hex, it holds.
import { readFileSync, writeFileSync } from "node:fs";
const [namesFile, beforeFile, afterFile, detail] = process.argv.slice(2) as [string, string, string, string | undefined];
const cfg = JSON.parse(readFileSync(namesFile, "utf8")) as Record<string, { hex: string[]; mark: string }>;
const read = (f: string): string[] => readFileSync(f, "utf8").split("\n").filter(Boolean);
const before = read(beforeFile);
const after = read(afterFile);
const all = [...new Set([...before, ...after])];
const ID = /\b(?:mem|dec|stm|anchor|anchorobj|obs|ev)_[0-9a-f]{32}\b/g;
const sets: Record<string, { ids: Set<string>; hex: string[]; mark: RegExp }> = {};
for (const [label, { hex, mark }] of Object.entries(cfg)) {
    const ids = new Set<string>();
    for (const line of all) if (hex.some((h) => line.includes(h))) for (const m of line.matchAll(ID)) ids.add(m[0]);
    sets[label] = { ids, hex, mark: new RegExp(mark) };
}
// an id that two workspaces' rows hold names neither
const count = new Map<string, number>();
for (const s of Object.values(sets)) for (const id of s.ids) count.set(id, (count.get(id) ?? 0) + 1);
for (const s of Object.values(sets)) for (const id of [...s.ids]) if ((count.get(id) ?? 0) > 1) s.ids.delete(id);
const label = (line: string): string => {
    const who: string[] = [];
    for (const [name, s] of Object.entries(sets)) {
        if (s.mark.test(line) || s.hex.some((h) => line.includes(h)) || [...line.matchAll(ID)].some((m) => s.ids.has(m[0]))) who.push(name);
    }
    return who.join("+") || "none";
};
const bs = new Set(before);
const as = new Set(after);
const gone = before.filter((l) => !as.has(l));
const came = after.filter((l) => !bs.has(l));
const tally = (lines: string[]): string => {
    const t: Record<string, number> = {};
    for (const l of lines) {
        const k = `${label(l)}:${(JSON.parse(l) as { t: string }).t}`;
        t[k] = (t[k] ?? 0) + 1;
    }
    return Object.entries(t).sort().map(([k, n]) => `${k}=${n}`).join(" ") || "-";
};
const per: Record<string, string> = {};
for (const name of Object.keys(sets)) {
    const b = before.filter((l) => label(l).split("+").includes(name));
    const a = after.filter((l) => label(l).split("+").includes(name));
    const bset = new Set(b);
    const aset = new Set(a);
    per[name] = `${b.length}->${a.length}${b.length === a.length && b.every((l) => aset.has(l)) && a.every((l) => bset.has(l)) ? " equal" : " DIFFER"}`;
}
console.log(`rows ${before.length}->${after.length} gone=${gone.length} came=${came.length}`);
console.log(`gone: ${tally(gone)}`);
console.log(`came: ${tally(came)}`);
console.log(`by workspace: ${Object.entries(per).map(([k, v]) => `${k} ${v}`).join("; ")}`);
if (detail) writeFileSync(detail, `${gone.map((l) => `- [${label(l)}] ${l}`).join("\n")}\n${came.map((l) => `+ [${label(l)}] ${l}`).join("\n")}\n`);
